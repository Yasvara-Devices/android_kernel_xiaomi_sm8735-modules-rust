// ===========================================================================
// LAYER 1: Module Core Logic — dp_be
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/be/dp_be.c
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
    pub static mut g_tcl_wbm_map_array: [wlan_cfg_tcl_wbm_ring_num_map; 5] = unsafe { { let mut __init: [wlan_cfg_tcl_wbm_ring_num_map; 5] = core::mem::zeroed();
__init[0].tcl_ring_num = (0 as u8);
__init[0].wbm_ring_num = (0 as u8);
__init[0].wbm_rbm_id = (((5 as i32)) as u8);
__init[0].for_ipa = (0 as u8);
__init[1].tcl_ring_num = (((1 as i32)) as u8);
__init[1].wbm_ring_num = (((4 as i32)) as u8);
__init[1].wbm_rbm_id = (((9 as i32)) as u8);
__init[1].for_ipa = (0 as u8);
__init[2].tcl_ring_num = (((2 as i32)) as u8);
__init[2].wbm_ring_num = (((2 as i32)) as u8);
__init[2].wbm_rbm_id = (((7 as i32)) as u8);
__init[2].for_ipa = (0 as u8);
__init[3].tcl_ring_num = (((3 as i32)) as u8);
__init[3].wbm_ring_num = (((5 as i32)) as u8);
__init[3].wbm_rbm_id = (((10 as i32)) as u8);
__init[3].for_ipa = (0 as u8);
__init[4].tcl_ring_num = (((4 as i32)) as u8);
__init[4].wbm_ring_num = (((6 as i32)) as u8);
__init[4].wbm_rbm_id = (((11 as i32)) as u8);
__init[4].for_ipa = (0 as u8);
__init } };
    pub static mut dp_cmn_mlo_ops: cdp_cmn_mlo_ops = unsafe { { let mut __init: cdp_cmn_mlo_ops = core::mem::zeroed();
__init.mlo_dev_ctxt_create = Some(dp_mlo_dev_ctxt_create);
__init.mlo_dev_ctxt_attach = Some(dp_mlo_dev_ctxt_vdev_attach);
__init.mlo_dev_ctxt_detach = Some(dp_mlo_dev_ctxt_vdev_detach);
__init.mlo_dev_ctxt_destroy = Some(dp_mlo_dev_ctxt_destroy);
__init } };
}
use __globals::g_tcl_wbm_map_array;
use __globals::dp_cmn_mlo_ops;

// source line 224
#[inline(always)]
unsafe extern "C" fn dp_vdev_detach_vp_profiles(mut be_soc: *mut dp_soc_be, mut be_vdev: *mut dp_vdev_be) {
}

// source line 230
unsafe extern "C" fn dp_soc_cfg_attach_be(mut soc: *mut dp_soc) {
    let mut soc_cfg_ctx: *mut wlan_cfg_dp_soc_ctxt = (*(soc)).wlan_cfg_ctx;
    dp_soc_cfg_attach(soc);
    wlan_cfg_set_rx_rel_ring_id(soc_cfg_ctx, (((3 as i32)) as u8));
    (*((*(soc)).wlan_cfg_ctx)).tcl_wbm_map_array = (((&raw mut (g_tcl_wbm_map_array))) as *mut wlan_cfg_tcl_wbm_ring_num_map);
    (*(soc)).num_rx_refill_buf_rings = (((1 as i32)) as u8);
    (*(soc)).init_tcl_cmd_cred_ring = ((0 as i32)) != 0;
    (*((*(soc)).wlan_cfg_ctx)).notify_frame_support = (((1 as i32)) as u8);
}

// source line 251
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_get_context_size_be(mut context_type: u32) -> u64 {
    match ((context_type) as i128) {
        0 => '__kf_sw_1: {
            return (20592u64);
        },
        1 => '__kf_sw_1: {
            return (83648u64);
        },
        2 => '__kf_sw_1: {
            return (5400u64);
        },
        3 => '__kf_sw_1: {
            return (504u64);
        },
        _ => '__kf_sw_1: {
            return (0 as u64);
        },
    }
    0 as u64
}

// source line 268
unsafe extern "C" fn dp_get_cmem_chunk(mut soc: *mut dp_soc, mut size: u64, mut client: u32) -> u64 {
    let mut cmem_chunk: u64 = 0 as u64;
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: cmem base 0x%llx, total size 0x%llx avail_size 0x%llx\0".as_ptr()) as *const u8), ((b"dp_get_cmem_chunk\0".as_ptr()) as *const u8), (*(soc)).cmem_base, (*(soc)).cmem_total_size, (*(soc)).cmem_avail_size);
    if (((*(soc)).cmem_avail_size) < (size)) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cmem_size 0x%llx bytes < requested size 0x%llx bytes\0".as_ptr()) as *const u8), ((b"dp_get_cmem_chunk\0".as_ptr()) as *const u8), (*(soc)).cmem_avail_size, size);
        return (0 as u64);
    }
    cmem_chunk = (((*(soc)).cmem_base).wrapping_add((((*(soc)).cmem_total_size).wrapping_sub((*(soc)).cmem_avail_size))));
    { let __lp = ((&raw mut (*(soc)).cmem_avail_size)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_sub(size); *__lp = __nv; __nv };
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Reserved cmem space 0x%llx, size 0x%llx for client %d\0".as_ptr()) as *const u8), ((b"dp_get_cmem_chunk\0".as_ptr()) as *const u8), cmem_chunk, size, client);
    return cmem_chunk;
}

// source line 294
unsafe extern "C" fn dp_get_fst_cmem_base_be(mut soc: *mut dp_soc, mut size: u64) -> u64 {
    return dp_get_cmem_chunk(soc, size, (((1 as i32)) as u32));
}

// source line 299
unsafe extern "C" fn dp_initialize_arch_ops_be_fisa(mut arch_ops: *mut dp_arch_ops) {
    (*(arch_ops)).dp_get_fst_cmem_base = Some(dp_get_fst_cmem_base_be);
}

// source line 335
#[inline(always)]
unsafe extern "C" fn dp_cc_wbm_sw_en_cfg(mut cc_cfg: *mut hal_hw_cc_config) {
    hal_hw_cc_config::__bf_set_wbm2sw6_cc_en(((cc_cfg) as *mut hal_hw_cc_config), (((1 as i32)) as u32));
    hal_hw_cc_config::__bf_set_wbm2sw5_cc_en(((cc_cfg) as *mut hal_hw_cc_config), (((1 as i32)) as u32));
    hal_hw_cc_config::__bf_set_wbm2sw4_cc_en(((cc_cfg) as *mut hal_hw_cc_config), (((1 as i32)) as u32));
    hal_hw_cc_config::__bf_set_wbm2sw3_cc_en(((cc_cfg) as *mut hal_hw_cc_config), (((1 as i32)) as u32));
    hal_hw_cc_config::__bf_set_wbm2sw2_cc_en(((cc_cfg) as *mut hal_hw_cc_config), (((1 as i32)) as u32));
    hal_hw_cc_config::__bf_set_wbm2sw1_cc_en(((cc_cfg) as *mut hal_hw_cc_config), (0 as u32));
    hal_hw_cc_config::__bf_set_wbm2sw0_cc_en(((cc_cfg) as *mut hal_hw_cc_config), (((1 as i32)) as u32));
    hal_hw_cc_config::__bf_set_wbm2fw_cc_en(((cc_cfg) as *mut hal_hw_cc_config), (0 as u32));
}

// source line 372
unsafe extern "C" fn dp_cc_reg_cfg_init(mut soc: *mut dp_soc, mut is_4k_align: bool) {
    let mut cc_cfg: hal_hw_cc_config = { let mut __init: hal_hw_cc_config = core::mem::zeroed();
__init.lut_base_addr_31_0 = (0 as u32);
__init };
    let mut be_soc: *mut dp_soc_be = dp_get_be_soc_from_dp_soc(soc);
    if ((((*(((*(soc)).cdp_soc).ol_ops)).get_con_mode).is_some()) && ((((((*(((*(soc)).cdp_soc).ol_ops)).get_con_mode).unwrap_unchecked())()) == ((((5 as i32)) as u32))))) {
        return;
    }
    if (!((*((*(soc)).wlan_cfg_ctx)).hw_cc_enabled)) {
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: INI skip HW CC register setting\0".as_ptr()) as *const u8), ((b"dp_cc_reg_cfg_init\0".as_ptr()) as *const u8));
        return;
    }
    (cc_cfg).lut_base_addr_31_0 = (*(be_soc)).cc_cmem_base;
    hal_hw_cc_config::__bf_set_cc_global_en((((&raw mut (cc_cfg))) as *mut hal_hw_cc_config), (((1 as i32)) as u32));
    hal_hw_cc_config::__bf_set_page_4k_align((((&raw mut (cc_cfg))) as *mut hal_hw_cc_config), ((is_4k_align) as u32));
    hal_hw_cc_config::__bf_set_cookie_offset_msb((((&raw mut (cc_cfg))) as *mut hal_hw_cc_config), (((8 as i32)) as u32));
    hal_hw_cc_config::__bf_set_cookie_page_msb((((&raw mut (cc_cfg))) as *mut hal_hw_cc_config), (((19 as i32)) as u32));
    hal_hw_cc_config::__bf_set_lut_base_addr_39_32((((&raw mut (cc_cfg))) as *mut hal_hw_cc_config), (((16 as i32)) as u32));
    hal_hw_cc_config::__bf_set_error_path_cookie_conv_en((((&raw mut (cc_cfg))) as *mut hal_hw_cc_config), (((1 as i32)) as u32));
    hal_hw_cc_config::__bf_set_release_path_cookie_conv_en((((&raw mut (cc_cfg))) as *mut hal_hw_cc_config), (((1 as i32)) as u32));
    dp_cc_wbm_sw_en_cfg((((&raw mut (cc_cfg))) as *mut hal_hw_cc_config));
    hal_cookie_conversion_reg_cfg_be((*(soc)).hal_soc, (((&raw mut (cc_cfg))) as *mut hal_hw_cc_config));
}

// source line 410
#[inline(always)]
unsafe extern "C" fn dp_hw_cc_cmem_write(mut hal_soc_hdl: *mut hal_soc_handle, mut offset: u32, mut value: u32) {
    hal_cmem_write(hal_soc_hdl, offset, value);
}

// source line 425
#[inline(always)]
unsafe extern "C" fn dp_hw_cc_cmem_addr_init(mut soc: *mut dp_soc) -> u32 {
    let mut be_soc: *mut dp_soc_be = dp_get_be_soc_from_dp_soc(soc);
    (*(be_soc)).cc_cmem_base = ((dp_get_cmem_chunk(soc, (((4096 as i32)) as u64), (0 as u32))) as u32);
    return (0 as u32);
}

// source line 451
unsafe extern "C" fn dp_get_cmem_allocation(mut soc: *mut dp_soc, mut for_feature: u8) -> u32 {
    let mut status: u32 = (((2 as i32)) as u32);
    match ((((for_feature) as i32)) as i128) {
        0 => '__kf_sw_1: {
            status = dp_hw_cc_cmem_addr_init(soc);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid CMEM request\0".as_ptr()) as *const u8), ((b"dp_get_cmem_allocation\0".as_ptr()) as *const u8));
        },
    }
    return status;
}

// source line 475
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_hw_cookie_conversion_attach(mut be_soc: *mut dp_soc_be, mut cc_ctx: *mut dp_hw_cookie_conversion_t, mut num_descs: u32, mut desc_type: u32, mut desc_pool_id: u8) -> u32 {
    let mut soc: *mut dp_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc);
    let mut num_spt_pages: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut spt_desc: *mut dp_spt_page_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_spt_page_desc);
    let mut dma_page: *mut qdf_mem_dma_page_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mem_dma_page_t);
    let mut chip_id: u8 = 0 as u8;
    '__lbl_fail_0: {
        '__lbl_fail_1: {
            soc = ((be_soc) as *mut dp_soc);
            i = (0 as u32);
            num_spt_pages = ((qdf_do_div(((((num_descs).wrapping_add((((511 as i32)) as u32)))) as u64), (((512 as i32)) as u32))) as u32);
            num_spt_pages = (if ((num_spt_pages) <= ((((1024 as i32)) as u32))) { num_spt_pages } else { (((1024 as i32)) as u32) });
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: num_spt_pages needed %d\0".as_ptr()) as *const u8), ((b"dp_hw_cookie_conversion_attach\0".as_ptr()) as *const u8), num_spt_pages);
            (*(cc_ctx)).desc_type = (((if ((desc_type) == ((0 as u32))) { (10 as i32) } else { (11 as i32) })) as u32);
            dp_desc_multi_pages_mem_alloc(soc, (*(cc_ctx)).desc_type, (((&raw mut (*(cc_ctx)).page_pool)) as *mut qdf_mem_multi_page_t), (4096 as u64), num_spt_pages, (0 as u64), ((0 as i32)) != 0);
            if (!(!(((*(cc_ctx)).page_pool).dma_pages).is_null())) {
                qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: spt ddr pages allocation failed\0".as_ptr()) as *const u8), ((b"dp_hw_cookie_conversion_attach\0".as_ptr()) as *const u8));
                return (((1 as i32)) as u32);
            }
            (*(cc_ctx)).page_desc_base = ((__qdf_mem_malloc(((((num_spt_pages) as u64)).wrapping_mul((24u64))), ((b"dp_hw_cookie_conversion_attach\0".as_ptr()) as *const u8), (((506 as i32)) as u32))) as *mut dp_spt_page_desc);
            if (!(!((*(cc_ctx)).page_desc_base).is_null())) {
                qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: spt page descs allocation failed\0".as_ptr()) as *const u8), ((b"dp_hw_cookie_conversion_attach\0".as_ptr()) as *const u8));
                break '__lbl_fail_0;
            }
            chip_id = dp_mlo_get_chip_id(soc);
            (*(cc_ctx)).cmem_offset = dp_desc_pool_get_cmem_base(chip_id, desc_pool_id, desc_type);
            spt_desc = (*(cc_ctx)).page_desc_base;
            dma_page = ((*(cc_ctx)).page_pool).dma_pages;
            '__kf_loop_1: while ((i) < (num_spt_pages)) {
                if core::hint::unlikely((((((*(dma_page).wrapping_offset((i) as isize))).page_p_addr) & ((((4095 as i32)) as u64)))) != 0) {
                    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: non-4k aligned pages addr %pK\0".as_ptr()) as *const u8), ((b"dp_hw_cookie_conversion_attach\0".as_ptr()) as *const u8), ((((*(dma_page).wrapping_offset((i) as isize))).page_p_addr) as *mut core::ffi::c_void));
                    break '__lbl_fail_1;
                }
                ((*(spt_desc).wrapping_offset((i) as isize))).page_v_addr = ((*(dma_page).wrapping_offset((i) as isize))).page_v_addr_start;
                ((*(spt_desc).wrapping_offset((i) as isize))).page_p_addr = ((*(dma_page).wrapping_offset((i) as isize))).page_p_addr;
                { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
            }
            (*(cc_ctx)).total_page_num = num_spt_pages;
            qdf_spinlock_create((((&raw mut (*(cc_ctx)).cc_lock)) as *mut qdf_spinlock), ((b"dp_hw_cookie_conversion_attach\0".as_ptr()) as *const u8), (535 as i32));
            return (0 as u32);
        } // label: fail_1
        __qdf_mem_free((((*(cc_ctx)).page_desc_base) as *mut core::ffi::c_void));
        (*(cc_ctx)).page_desc_base = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_spt_page_desc);
    } // label: fail_0
    dp_desc_multi_pages_mem_free(soc, (*(cc_ctx)).desc_type, (((&raw mut (*(cc_ctx)).page_pool)) as *mut qdf_mem_multi_page_t), (0 as u64), ((0 as i32)) != 0);
    return (((16 as i32)) as u32);
    0 as u32
}

// source line 549
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_hw_cookie_conversion_detach(mut be_soc: *mut dp_soc_be, mut cc_ctx: *mut dp_hw_cookie_conversion_t) -> u32 {
    let mut soc: *mut dp_soc = ((be_soc) as *mut dp_soc);
    dp_desc_multi_pages_mem_free(soc, (*(cc_ctx)).desc_type, (((&raw mut (*(cc_ctx)).page_pool)) as *mut qdf_mem_multi_page_t), (0 as u64), ((0 as i32)) != 0);
    if !((*(cc_ctx)).page_desc_base).is_null() {
        qdf_spinlock_destroy((((&raw mut (*(cc_ctx)).cc_lock)) as *mut qdf_spinlock));
    }
    __qdf_mem_free((((*(cc_ctx)).page_desc_base) as *mut core::ffi::c_void));
    (*(cc_ctx)).page_desc_base = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_spt_page_desc);
    return (0 as u32);
}

// source line 566
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_hw_cookie_conversion_init(mut be_soc: *mut dp_soc_be, mut cc_ctx: *mut dp_hw_cookie_conversion_t) -> u32 {
    let mut soc: *mut dp_soc = ((be_soc) as *mut dp_soc);
    let mut i: u32 = (0 as u32);
    let mut spt_desc: *mut dp_spt_page_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_spt_page_desc);
    let mut ppt_index: u32 = 0 as u32;
    let mut ppt_id_start: u32 = 0 as u32;
    if (!(((*(cc_ctx)).total_page_num) != 0)) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: total page num is 0\0".as_ptr()) as *const u8), ((b"dp_hw_cookie_conversion_init\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    ppt_id_start = { let __a: u32 = (*(cc_ctx)).cmem_offset; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    spt_desc = (*(cc_ctx)).page_desc_base;
    '__kf_loop_1: while ((i) < ((*(cc_ctx)).total_page_num)) {
        dp_hw_cc_cmem_write((*(soc)).hal_soc, (((((*(cc_ctx)).cmem_offset).wrapping_add((*(be_soc)).cc_cmem_base))).wrapping_add(((i).wrapping_mul((((4 as i32)) as u32))))), ((((((*(spt_desc).wrapping_offset((i) as isize))).page_p_addr) >> (((12 as i32)) as u32))) as u32));
        ppt_index = ((ppt_id_start).wrapping_add(i));
        if ((ppt_index) >= ((((1024 as i32)) as u32))) {
            {
                { {
}
_printk(((b"\x013Assertion failed! %s:%s %s:%d\n\0".as_ptr()) as *const u8), ((b"0\0".as_ptr()) as *mut u8), ((b"dp_hw_cookie_conversion_init\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/be/dp_be.c\0".as_ptr()) as *mut u8), (593 as i32)) };
                dump_stack();
                {
                    {
                    }
                }
            }
        }
        ((*(spt_desc).wrapping_offset((i) as isize))).ppt_index = ppt_index;
        ((*((*(be_soc)).page_desc_base).wrapping_offset((ppt_index) as isize))).page_v_addr = ((*(spt_desc).wrapping_offset((i) as isize))).page_v_addr;
        { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
    }
    return (0 as u32);
}

// source line 606
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_hw_cookie_conversion_deinit(mut be_soc: *mut dp_soc_be, mut cc_ctx: *mut dp_hw_cookie_conversion_t) -> u32 {
    let mut ppt_index: u32 = 0 as u32;
    let mut spt_desc: *mut dp_spt_page_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_spt_page_desc);
    let mut i: i32 = (0 as i32);
    spt_desc = (*(cc_ctx)).page_desc_base;
    '__kf_loop_1: while ((((i) as u32)) < ((*(cc_ctx)).total_page_num)) {
        ppt_index = ((*(spt_desc).wrapping_offset((i) as isize))).ppt_index;
        ((*((*(be_soc)).page_desc_base).wrapping_offset((ppt_index) as isize))).page_v_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
    }
    return (0 as u32);
}

// source line 867
unsafe extern "C" fn dp_ppeds_init_soc_be(mut soc: *mut dp_soc) -> u32 {
    return (0 as u32);
}

// source line 872
unsafe extern "C" fn dp_ppeds_deinit_soc_be(mut soc: *mut dp_soc) -> u32 {
    return (0 as u32);
}

// source line 877
#[inline(always)]
unsafe extern "C" fn dp_soc_ppeds_attach_be(mut soc: *mut dp_soc) -> u32 {
    return (0 as u32);
}

// source line 882
#[inline(always)]
unsafe extern "C" fn dp_soc_ppeds_detach_be(mut soc: *mut dp_soc) -> u32 {
    return (0 as u32);
}

// source line 887
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_peer_setup_ppeds_be(mut soc: *mut dp_soc, mut peer: *mut dp_peer, mut be_vdev: *mut dp_vdev_be, mut args: *mut core::ffi::c_void) -> u32 {
    return (0 as u32);
}

// source line 894
#[inline(always)]
unsafe extern "C" fn dp_ppeds_stop_soc_be(mut soc: *mut dp_soc) {
}

// source line 899
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_reo_shared_qaddr_detach(mut soc: *mut dp_soc) {
    __qdf_mem_free_consistent((*(soc)).osdev, (((*((*(soc)).osdev)).dev) as *mut core::ffi::c_void), (((139400 as i32)) as u64), ((((*(soc)).reo_qref).mlo_reo_qref_table_vaddr) as *mut core::ffi::c_void), ((*(soc)).reo_qref).mlo_reo_qref_table_paddr, (0 as u64));
    __qdf_mem_free_consistent((*(soc)).osdev, (((*((*(soc)).osdev)).dev) as *mut core::ffi::c_void), (((278528 as i32)) as u64), ((((*(soc)).reo_qref).non_mlo_reo_qref_table_vaddr) as *mut core::ffi::c_void), ((*(soc)).reo_qref).non_mlo_reo_qref_table_paddr, (0 as u64));
}

// source line 1044
unsafe extern "C" fn dp_soc_tx_cookie_detach_be(mut soc: *mut dp_soc) {
    let mut be_soc: *mut dp_soc_be = dp_get_be_soc_from_dp_soc(soc);
    let mut i: i32 = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((6 as i32)))) { break '__kf_loop_1; }
            dp_hw_cookie_conversion_detach(be_soc, (((((((&raw mut (*(be_soc)).tx_cc_ctx)) as *mut dp_hw_cookie_conversion_t)).wrapping_offset((i) as isize))) as *mut dp_hw_cookie_conversion_t));
        }
    }
}

// source line 1056
unsafe extern "C" fn dp_soc_tx_cookie_attach_be(mut soc: *mut dp_soc) -> u32 {
    let mut be_soc: *mut dp_soc_be = dp_get_be_soc_from_dp_soc(soc);
    let mut num_entries: u32 = 0 as u32;
    let mut i: i32 = (0 as i32);
    let mut qdf_status: u32 = 0 as u32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((6 as i32)))) { break '__kf_loop_1; }
            num_entries = ((wlan_cfg_get_num_tx_desc((*(soc)).wlan_cfg_ctx, i)) as u32);
            qdf_status = dp_hw_cookie_conversion_attach(be_soc, (((((((&raw mut (*(be_soc)).tx_cc_ctx)) as *mut dp_hw_cookie_conversion_t)).wrapping_offset((i) as isize))) as *mut dp_hw_cookie_conversion_t), num_entries, (0 as u32), ((i) as u8));
            if (!((((0 as u32)) == (qdf_status)))) {
                return (((16 as i32)) as u32);
            }
        }
    }
    return (0 as u32);
}

// source line 1077
unsafe extern "C" fn dp_soc_tx_cookie_deinit_be(mut soc: *mut dp_soc) {
    let mut be_soc: *mut dp_soc_be = dp_get_be_soc_from_dp_soc(soc);
    let mut i: i32 = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((6 as i32)))) { break '__kf_loop_1; }
            dp_hw_cookie_conversion_deinit(be_soc, (((((((&raw mut (*(be_soc)).tx_cc_ctx)) as *mut dp_hw_cookie_conversion_t)).wrapping_offset((i) as isize))) as *mut dp_hw_cookie_conversion_t));
        }
    }
}

// source line 1088
unsafe extern "C" fn dp_soc_tx_cookie_init_be(mut soc: *mut dp_soc) -> u32 {
    let mut be_soc: *mut dp_soc_be = dp_get_be_soc_from_dp_soc(soc);
    let mut i: i32 = (0 as i32);
    let mut qdf_status: u32 = 0 as u32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((6 as i32)))) { break '__kf_loop_1; }
            qdf_status = dp_hw_cookie_conversion_init(be_soc, (((((((&raw mut (*(be_soc)).tx_cc_ctx)) as *mut dp_hw_cookie_conversion_t)).wrapping_offset((i) as isize))) as *mut dp_hw_cookie_conversion_t));
            if (!((((0 as u32)) == (qdf_status)))) {
                return (((16 as i32)) as u32);
            }
        }
    }
    return (0 as u32);
}

// source line 1106
unsafe extern "C" fn dp_soc_detach_be(mut soc: *mut dp_soc) -> u32 {
    let mut be_soc: *mut dp_soc_be = dp_get_be_soc_from_dp_soc(soc);
    let mut mlo_dev_obj: *mut dp_soc_be = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc_be);
    let mut i: i32 = (0 as i32);
    dp_soc_ppeds_detach_be(soc);
    dp_reo_shared_qaddr_detach(soc);
    mlo_dev_obj = dp_get_mlo_dev_list_obj(be_soc);
    dp_mlo_dev_ctxt_list_detach_wrapper(mlo_dev_obj);
    dp_soc_tx_cookie_detach_be(soc);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            dp_hw_cookie_conversion_detach(be_soc, (((((((&raw mut (*(be_soc)).rx_cc_ctx)) as *mut dp_hw_cookie_conversion_t)).wrapping_offset((i) as isize))) as *mut dp_hw_cookie_conversion_t));
        }
    }
    __qdf_mem_free((((*(be_soc)).page_desc_base) as *mut core::ffi::c_void));
    (*(be_soc)).page_desc_base = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_spt_page_desc);
    return (0 as u32);
}

// source line 1171
unsafe extern "C" fn dp_set_rx_fst_be(mut fst: *mut dp_rx_fst) {
}

// source line 1175
unsafe extern "C" fn dp_get_rx_fst_be() -> *mut dp_rx_fst {
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_fst);
}

// source line 1180
unsafe extern "C" fn dp_rx_fst_release_ref_be() -> u32 {
    return (((1 as i32)) as u32);
}

// source line 1185
unsafe extern "C" fn dp_rx_fst_get_ref_be() {
}

// source line 1319
#[inline(always)]
unsafe extern "C" fn dp_mlo_mcast_init(mut soc: *mut dp_soc, mut vdev: *mut dp_vdev) {
}

// source line 1324
#[inline(always)]
unsafe extern "C" fn dp_mlo_mcast_deinit(mut soc: *mut dp_soc, mut vdev: *mut dp_vdev) {
}

// source line 1328
unsafe extern "C" fn dp_get_rx_hash_key_be(mut soc: *mut dp_soc, mut lro_hash: *mut cdp_lro_hash_config) {
    dp_get_rx_hash_key_bytes(lro_hash);
}

// source line 1407
unsafe extern "C" fn dp_soc_attach_be(mut soc: *mut dp_soc, mut params: *mut cdp_soc_attach_params) -> u32 {
    let mut be_soc: *mut dp_soc_be = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc_be);
    let mut qdf_status: u32 = 0 as u32;
    let mut max_tx_rx_desc_num: u32 = 0 as u32;
    let mut num_spt_pages: u32 = 0 as u32;
    let mut num_entries: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    let mut mlo_dev_obj: *mut dp_soc_be = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc_be);
    '__lbl_fail: {
        be_soc = dp_get_be_soc_from_dp_soc(soc);
        qdf_status = (0 as u32);
        i = (0 as i32);
        mlo_dev_obj = dp_get_mlo_dev_list_obj(be_soc);
        max_tx_rx_desc_num = (((458752 as i32)) as u32);
        num_spt_pages = { let __a: u32 = max_tx_rx_desc_num; let __b: u32 = (((512 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        num_spt_pages = (if ((num_spt_pages) <= ((((1024 as i32)) as u32))) { num_spt_pages } else { (((1024 as i32)) as u32) });
        (*(be_soc)).page_desc_base = ((__qdf_mem_malloc((24576 as u64), ((b"dp_soc_attach_be\0".as_ptr()) as *const u8), (((1427 as i32)) as u32))) as *mut dp_spt_page_desc);
        if (!(!((*(be_soc)).page_desc_base).is_null())) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: spt page descs allocation failed\0".as_ptr()) as *const u8), ((b"dp_soc_attach_be\0".as_ptr()) as *const u8));
            return (((2 as i32)) as u32);
        }
        (*(soc)).wbm_sw0_bm_id = hal_tx_get_wbm_sw0_bm_id();
        qdf_status = dp_get_cmem_allocation(soc, (0 as u8));
        if (!((((0 as u32)) == (qdf_status)))) {
            break '__lbl_fail;
        }
        dp_soc_mlo_fill_params(soc, params);
        dp_soc_initialize_cdp_cmn_mlo_ops(soc);
        dp_mlo_dev_ctxt_list_attach_wrapper(mlo_dev_obj);
        qdf_status = dp_soc_ppeds_attach_be(soc);
        if (!((((0 as u32)) == (qdf_status)))) {
            break '__lbl_fail;
        }
        qdf_status = dp_soc_tx_cookie_attach_be(soc);
        if (!((((0 as u32)) == (qdf_status)))) {
            break '__lbl_fail;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
                num_entries = ((wlan_cfg_get_dp_soc_rx_sw_desc_num((*(soc)).wlan_cfg_ctx)) as u32);
                qdf_status = dp_hw_cookie_conversion_attach(be_soc, (((((((&raw mut (*(be_soc)).rx_cc_ctx)) as *mut dp_hw_cookie_conversion_t)).wrapping_offset((i) as isize))) as *mut dp_hw_cookie_conversion_t), num_entries, (((7 as i32)) as u32), ((i) as u8));
                if (!((((0 as u32)) == (qdf_status)))) {
                    break '__lbl_fail;
                }
            }
        }
        return qdf_status;
    } // label: fail
    dp_soc_detach_be(soc);
    return qdf_status;
    0 as u32
}

// source line 1474
unsafe extern "C" fn dp_soc_deinit_be(mut soc: *mut dp_soc) -> u32 {
    let mut be_soc: *mut dp_soc_be = dp_get_be_soc_from_dp_soc(soc);
    let mut i: i32 = (0 as i32);
    qdf_atomic_set((((&raw mut (*(soc)).cmn_init_done)) as *mut atomic_t), (0 as i32));
    dp_ppeds_stop_soc_be(soc);
    dp_tx_deinit_bank_profiles(be_soc);
    dp_soc_tx_cookie_deinit_be(soc);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            dp_hw_cookie_conversion_deinit(be_soc, (((((((&raw mut (*(be_soc)).rx_cc_ctx)) as *mut dp_hw_cookie_conversion_t)).wrapping_offset((i) as isize))) as *mut dp_hw_cookie_conversion_t));
        }
    }
    dp_ppeds_deinit_soc_be(soc);
    return (0 as u32);
}

// source line 1495
unsafe extern "C" fn dp_soc_deinit_be_wrapper(mut soc: *mut dp_soc) -> u32 {
    let mut qdf_status: u32 = dp_soc_deinit_be(soc);
    if (((0 as u32)) != (qdf_status)) {
        return qdf_status;
    }
    dp_soc_deinit(((soc) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 1508
unsafe extern "C" fn dp_soc_init_be(mut soc: *mut dp_soc, mut htc_handle: *mut opaque_htc_handle, mut hif_handle: *mut hif_opaque_softc) -> *mut core::ffi::c_void {
    let mut qdf_status: u32 = 0 as u32;
    let mut be_soc: *mut dp_soc_be = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc_be);
    let mut i: i32 = 0 as i32;
    let mut ret_addr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_fail: {
        qdf_status = (0 as u32);
        be_soc = dp_get_be_soc_from_dp_soc(soc);
        i = (0 as i32);
        wlan_minidump_log(((soc) as *mut core::ffi::c_void), (19656u64), (((*(soc)).ctrl_psoc) as *mut core::ffi::c_void), (((20 as i32)) as u32), ((b"dp_soc\0".as_ptr()) as *const u8));
        (*(soc)).hif_handle = hif_handle;
        (*(soc)).hal_soc = ((hif_get_hal_handle((*(soc)).hif_handle)) as *mut hal_soc_handle);
        if (!(!((*(soc)).hal_soc).is_null())) {
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        }
        dp_ppeds_init_soc_be(soc);
        qdf_status = dp_soc_tx_cookie_init_be(soc);
        if (!((((0 as u32)) == (qdf_status)))) {
            break '__lbl_fail;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
                qdf_status = dp_hw_cookie_conversion_init(be_soc, (((((((&raw mut (*(be_soc)).rx_cc_ctx)) as *mut dp_hw_cookie_conversion_t)).wrapping_offset((i) as isize))) as *mut dp_hw_cookie_conversion_t));
                if (!((((0 as u32)) == (qdf_status)))) {
                    break '__lbl_fail;
                }
            }
        }
        hal_tx_vdev_mismatch_routing_set((*(soc)).hal_soc, (((1 as i32)) as u32));
        qdf_status = dp_tx_init_bank_profiles(be_soc);
        if (!((((0 as u32)) == (qdf_status)))) {
            break '__lbl_fail;
        }
        dp_cc_reg_cfg_init(soc, ((1 as i32)) != 0);
        ret_addr = dp_soc_init(soc, htc_handle, hif_handle);
        if (!(!(ret_addr).is_null())) {
            break '__lbl_fail;
        }
        return ret_addr;
    } // label: fail
    dp_soc_deinit_be(soc);
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)
}

// source line 1560
unsafe extern "C" fn dp_pdev_attach_be(mut pdev: *mut dp_pdev, mut params: *mut cdp_pdev_attach_params) -> u32 {
    dp_pdev_mlo_fill_params(pdev, params);
    return (0 as u32);
}

// source line 1568
unsafe extern "C" fn dp_pdev_detach_be(mut pdev: *mut dp_pdev) -> u32 {
    dp_mlo_update_link_to_pdev_unmap((*(pdev)).soc, pdev);
    return (0 as u32);
}

// source line 1584
unsafe extern "C" fn dp_vdev_set_intra_bss(mut soc: *mut dp_soc, mut vdev_id: u16, mut enable: bool) {
}

// source line 1589
unsafe extern "C" fn dp_vdev_attach_be(mut soc: *mut dp_soc, mut vdev: *mut dp_vdev) -> u32 {
    let mut be_soc: *mut dp_soc_be = dp_get_be_soc_from_dp_soc(soc);
    let mut be_vdev: *mut dp_vdev_be = dp_get_be_vdev_from_dp_vdev(vdev);
    let mut pdev: *mut dp_pdev = (*(vdev)).pdev;
    if (((*(vdev)).opmode) == ((((4 as i32)) as u32))) {
        return (0 as u32);
    }
    (*(be_vdev)).vdev_id_check_en = (0 as u8);
    (*(be_vdev)).bank_id = ((dp_tx_get_bank_profile(be_soc, be_vdev)) as i8);
    (*(vdev)).bank_id = (((*(be_vdev)).bank_id) as u8);
    if (((((*(be_vdev)).bank_id) as i32)) == (((1 as i32)).wrapping_neg())) {
        {
            {
            }
        }
        return (((5 as i32)) as u32);
    }
    if (((*(vdev)).opmode) == ((((3 as i32)) as u32))) {
        if ((*(((*(soc)).cdp_soc).ol_ops)).set_mec_timer).is_some() {
            (((*(((*(soc)).cdp_soc).ol_ops)).set_mec_timer).unwrap_unchecked())((*(soc)).ctrl_psoc, (*(vdev)).vdev_id, (((5000 as i32)) as u16));
        }
        if (*(pdev)).isolation {
            hal_tx_vdev_mcast_ctrl_set((*(soc)).hal_soc, (*(vdev)).vdev_id, (0 as u8));
        } else {
            hal_tx_vdev_mcast_ctrl_set((*(soc)).hal_soc, (*(vdev)).vdev_id, (((2 as i32)) as u8));
        }
    } else {
        if (*(vdev)).ap_bridge_enabled {
            dp_vdev_set_intra_bss(soc, (((*(vdev)).vdev_id) as u16), ((1 as i32)) != 0);
        }
    }
    dp_mlo_mcast_init(soc, vdev);
    return (0 as u32);
}

// source line 1630
unsafe extern "C" fn dp_vdev_detach_be(mut soc: *mut dp_soc, mut vdev: *mut dp_vdev) -> u32 {
    let mut be_soc: *mut dp_soc_be = dp_get_be_soc_from_dp_soc(soc);
    let mut be_vdev: *mut dp_vdev_be = dp_get_be_vdev_from_dp_vdev(vdev);
    if (((*(vdev)).opmode) == ((((4 as i32)) as u32))) {
        return (0 as u32);
    }
    if (((*(vdev)).opmode) == ((((1 as i32)) as u32))) {
        dp_mlo_mcast_deinit(soc, vdev);
    }
    dp_tx_put_bank_profile(be_soc, be_vdev);
    dp_vdev_detach_vp_profiles(be_soc, be_vdev);
    return (0 as u32);
}

// source line 1727
#[inline(always)]
unsafe extern "C" fn dp_soc_txrx_peer_setup_be(mut soc: *mut dp_soc, mut vdev_id: u8, mut peer_mac: *mut u8) {
}

// source line 1733
#[inline(always)]
unsafe extern "C" fn dp_tx_update_vp_profile(mut soc: *mut dp_soc_be, mut vdev: *mut dp_vdev_be) {
}

// source line 1739
unsafe extern "C" fn dp_peer_setup_be(mut soc_hdl: *mut cdp_soc_t, mut vdev_id: u8, mut peer_mac: *mut u8, mut setup_info: *mut cdp_peer_setup_info) -> u32 {
    let mut soc: *mut dp_soc = ((soc_hdl) as *mut dp_soc);
    let mut qdf_status: u32 = (0 as u32);
    qdf_status = dp_peer_setup_wifi3(soc_hdl, vdev_id, peer_mac, setup_info);
    if (!((((0 as u32)) == (qdf_status)))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to dp peer setup\0".as_ptr()) as *const u8), ((b"dp_peer_setup_be\0".as_ptr()) as *const u8));
        return qdf_status;
    }
    dp_soc_txrx_peer_setup_be(soc, vdev_id, peer_mac);
    return (0 as u32);
}

// source line 1758
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_get_soc_context_size_be() -> u64 {
    return (20592u64);
}

// source line 1991
unsafe extern "C" fn dp_rxdma_ring_sel_cfg_be(mut soc: *mut dp_soc) -> u32 {
    let mut i: i32 = 0 as i32;
    let mut mac_id: i32 = 0 as i32;
    let mut htt_tlv_filter: htt_rx_ring_tlv_filter = { let mut __init: htt_rx_ring_tlv_filter = core::mem::zeroed();
htt_rx_ring_tlv_filter::__bf_set_mpdu_start(&raw mut __init, (0 as u32));
__init };
    let mut rx_mac_srng: *mut dp_srng = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_srng);
    let mut status: u32 = (0 as u32);
    let mut buf_size: u16 = ((wlan_cfg_rx_buffer_size((*(soc)).wlan_cfg_ctx)) as u16);
    htt_rx_ring_tlv_filter::__bf_set_msdu_start((((&raw mut (htt_tlv_filter))) as *mut htt_rx_ring_tlv_filter), (0 as u32));
    htt_rx_ring_tlv_filter::__bf_set_mpdu_end((((&raw mut (htt_tlv_filter))) as *mut htt_rx_ring_tlv_filter), (0 as u32));
    htt_rx_ring_tlv_filter::__bf_set_attention((((&raw mut (htt_tlv_filter))) as *mut htt_rx_ring_tlv_filter), (0 as u32));
    htt_rx_ring_tlv_filter::__bf_set_mpdu_start((((&raw mut (htt_tlv_filter))) as *mut htt_rx_ring_tlv_filter), (((1 as i32)) as u32));
    htt_rx_ring_tlv_filter::__bf_set_msdu_end((((&raw mut (htt_tlv_filter))) as *mut htt_rx_ring_tlv_filter), (((1 as i32)) as u32));
    htt_rx_ring_tlv_filter::__bf_set_packet((((&raw mut (htt_tlv_filter))) as *mut htt_rx_ring_tlv_filter), (((1 as i32)) as u32));
    htt_rx_ring_tlv_filter::__bf_set_packet_header((((&raw mut (htt_tlv_filter))) as *mut htt_rx_ring_tlv_filter), (0 as u32));
    htt_rx_ring_tlv_filter::__bf_set_ppdu_start((((&raw mut (htt_tlv_filter))) as *mut htt_rx_ring_tlv_filter), (0 as u32));
    htt_rx_ring_tlv_filter::__bf_set_ppdu_end((((&raw mut (htt_tlv_filter))) as *mut htt_rx_ring_tlv_filter), (0 as u32));
    htt_rx_ring_tlv_filter::__bf_set_ppdu_end_user_stats((((&raw mut (htt_tlv_filter))) as *mut htt_rx_ring_tlv_filter), (0 as u32));
    htt_rx_ring_tlv_filter::__bf_set_ppdu_end_user_stats_ext((((&raw mut (htt_tlv_filter))) as *mut htt_rx_ring_tlv_filter), (0 as u32));
    htt_rx_ring_tlv_filter::__bf_set_ppdu_end_status_done((((&raw mut (htt_tlv_filter))) as *mut htt_rx_ring_tlv_filter), (0 as u32));
    htt_rx_ring_tlv_filter::__bf_set_enable_fp((((&raw mut (htt_tlv_filter))) as *mut htt_rx_ring_tlv_filter), (((1 as i32)) as u32));
    htt_rx_ring_tlv_filter::__bf_set_enable_md((((&raw mut (htt_tlv_filter))) as *mut htt_rx_ring_tlv_filter), (0 as u32));
    htt_rx_ring_tlv_filter::__bf_set_enable_md((((&raw mut (htt_tlv_filter))) as *mut htt_rx_ring_tlv_filter), (0 as u32));
    htt_rx_ring_tlv_filter::__bf_set_enable_mo((((&raw mut (htt_tlv_filter))) as *mut htt_rx_ring_tlv_filter), (0 as u32));
    htt_rx_ring_tlv_filter::__bf_set_fp_mgmt_filter((((&raw mut (htt_tlv_filter))) as *mut htt_rx_ring_tlv_filter), (0 as u32));
    htt_rx_ring_tlv_filter::__bf_set_fp_ctrl_filter((((&raw mut (htt_tlv_filter))) as *mut htt_rx_ring_tlv_filter), (((256 as i32)) as u32));
    htt_rx_ring_tlv_filter::__bf_set_fp_data_filter((((&raw mut (htt_tlv_filter))) as *mut htt_rx_ring_tlv_filter), (((32769 as i32)) as u32));
    { let __bp = (((&raw mut (htt_tlv_filter))) as *mut htt_rx_ring_tlv_filter); let __old = htt_rx_ring_tlv_filter::__bf_get_fp_data_filter(__bp as *const htt_rx_ring_tlv_filter); let __nv = (__old | ((((if (((hal_rx_en_mcast_fp_data_filter((*(soc)).hal_soc)) as i32)) != 0 { (16384 as i32) } else { (0 as i32) })) as u32))); htt_rx_ring_tlv_filter::__bf_set_fp_data_filter(__bp, __nv); __nv };
    htt_rx_ring_tlv_filter::__bf_set_mo_mgmt_filter((((&raw mut (htt_tlv_filter))) as *mut htt_rx_ring_tlv_filter), (0 as u32));
    htt_rx_ring_tlv_filter::__bf_set_mo_ctrl_filter((((&raw mut (htt_tlv_filter))) as *mut htt_rx_ring_tlv_filter), (0 as u32));
    htt_rx_ring_tlv_filter::__bf_set_mo_data_filter((((&raw mut (htt_tlv_filter))) as *mut htt_rx_ring_tlv_filter), (0 as u32));
    (htt_tlv_filter).md_data_filter = (0 as u16);
    htt_rx_ring_tlv_filter::__bf_set_offset_valid((((&raw mut (htt_tlv_filter))) as *mut htt_rx_ring_tlv_filter), (((1 as i32)) as u32));
    (htt_tlv_filter).rx_mpdu_end_offset = (0 as u16);
    (htt_tlv_filter).rx_msdu_start_offset = (0 as u16);
    (htt_tlv_filter).rx_attn_offset = (0 as u16);
    if ((((*(((*(soc)).cdp_soc).ol_ops)).get_con_mode).is_some()) && ((((((*(((*(soc)).cdp_soc).ol_ops)).get_con_mode).unwrap_unchecked())()) == ((((4 as i32)) as u32))))) {
        (htt_tlv_filter).rx_packet_offset = (*(soc)).rx_mon_pkt_tlv_size;
    } else {
        (htt_tlv_filter).rx_packet_offset = (*(soc)).rx_pkt_tlv_size;
    }
    (htt_tlv_filter).rx_header_offset = (0 as u16);
    (htt_tlv_filter).rx_mpdu_start_offset = ((hal_rx_mpdu_start_offset_get((*(soc)).hal_soc)) as u16);
    (htt_tlv_filter).rx_msdu_end_offset = ((hal_rx_msdu_end_offset_get((*(soc)).hal_soc)) as u16);
    dp_htt_rxdma_ring_wmask_cfg(soc, (((&raw mut (htt_tlv_filter))) as *mut htt_rx_ring_tlv_filter));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((1 as i32)))) { break '__kf_loop_1; }
            let mut pdev: *mut dp_pdev = (*((((&raw mut (*(soc)).pdev_list)) as *mut *mut dp_pdev)).wrapping_offset((i) as isize));
            if (!(!(pdev).is_null())) {
                continue '__kf_loop_1;
            }
            {
                mac_id = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = mac_id; let __nv = (__old).wrapping_add(1); mac_id = __nv; __old }; }
                    if !(((mac_id) < ((2 as i32)))) { break '__kf_loop_2; }
                    let mut mac_for_pdev: i32 = dp_get_mac_id_for_pdev(((mac_id) as u32), (((*(pdev)).pdev_id) as u32));
                    let mut lmac_id: i32 = dp_get_lmac_id_for_pdev_id(soc, ((mac_id) as u32), (((*(pdev)).pdev_id) as u32));
                    rx_mac_srng = dp_get_rxdma_ring(pdev, lmac_id);
                    if (!(!((*(rx_mac_srng)).hal_srng).is_null())) {
                        continue '__kf_loop_2;
                    }
                    htt_h2t_rx_ring_cfg((*(soc)).htt_handle, mac_for_pdev, (*(rx_mac_srng)).hal_srng, (14 as i32), ((buf_size) as i32), (((&raw mut (htt_tlv_filter))) as *mut htt_rx_ring_tlv_filter));
                }
            }
        }
    }
    return status;
}

// source line 2339
#[inline(always)]
unsafe extern "C" fn dp_init_near_full_arch_ops_be(mut arch_ops: *mut dp_arch_ops) {
}

// source line 2345
#[inline(always)]
unsafe extern "C" fn dp_srng_init_be(mut soc: *mut dp_soc, mut srng: *mut dp_srng, mut ring_type: i32, mut ring_num: i32, mut mac_id: i32) -> u32 {
    return dp_srng_init_idx(soc, srng, ring_type, ring_num, mac_id, (0 as u32));
}

// source line 2351
unsafe extern "C" fn dp_soc_interrupt_attach_be(mut txrx_soc: *mut cdp_soc_t) -> u32 {
    return dp_soc_interrupt_attach(txrx_soc);
}

// source line 2356
unsafe extern "C" fn dp_soc_attach_poll_be(mut txrx_soc: *mut cdp_soc_t) -> u32 {
    return dp_soc_attach_poll(txrx_soc);
}

// source line 2361
unsafe extern "C" fn dp_soc_interrupt_detach_be(mut txrx_soc: *mut cdp_soc_t) {
    dp_soc_interrupt_detach(txrx_soc);
    return;
}

// source line 2378
#[inline(always)]
unsafe extern "C" fn dp_tx_comp_handler_wrapper(mut int_ctx: *mut dp_intr, mut soc: *mut dp_soc, mut hal_ring_hdl: *mut hal_ring_handle, mut ring_id: u8, mut quota: u32) -> u32 {
    return dp_tx_comp_handler(int_ctx, soc, hal_ring_hdl, ring_id, quota);
}

// source line 2388
unsafe extern "C" fn dp_service_srngs_be(mut dp_ctx: *mut core::ffi::c_void, mut dp_budget: u32, mut cpu: i32) -> u32 {
    let mut int_ctx: *mut dp_intr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_intr);
    let mut intr_stats: *mut dp_intr_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_intr_stats);
    let mut soc: *mut dp_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc);
    let mut ring: i32 = 0 as i32;
    let mut index: i32 = 0 as i32;
    let mut work_done: u32 = 0 as u32;
    let mut budget: i32 = 0 as i32;
    let mut remaining_quota: u32 = 0 as u32;
    let mut tx_mask: u8 = 0 as u8;
    let mut rx_mask: u8 = 0 as u8;
    let mut rx_err_mask: u8 = 0 as u8;
    let mut rx_wbm_rel_mask: u8 = 0 as u8;
    let mut reo_status_mask: u8 = 0 as u8;
    '__lbl_budget_done: {
        int_ctx = ((dp_ctx) as *mut dp_intr);
        intr_stats = (((&raw mut (*(int_ctx)).intr_stats)) as *mut dp_intr_stats);
        soc = (*(int_ctx)).soc;
        ring = (0 as i32);
        work_done = (0 as u32);
        budget = ((dp_budget) as i32);
        remaining_quota = dp_budget;
        tx_mask = (0 as u8);
        rx_mask = (0 as u8);
        rx_err_mask = (0 as u8);
        rx_wbm_rel_mask = (0 as u8);
        reo_status_mask = (0 as u8);
        qdf_atomic_set_bit(cpu, (((((&raw mut (*(soc)).service_rings_running)) as *mut u64)) as *mut u64));
        tx_mask = (*(int_ctx)).tx_ring_mask;
        rx_mask = (*(int_ctx)).rx_ring_mask;
        rx_err_mask = (*(int_ctx)).rx_err_ring_mask;
        rx_wbm_rel_mask = (*(int_ctx)).rx_wbm_rel_ring_mask;
        reo_status_mask = (*(int_ctx)).reo_status_ring_mask;
        __qdf_trace_noop((((69 as i32)) as u32), ((b"tx %x rx %x rx_err %x rx_wbm_rel %x reo_status %x rx_mon_ring %x host2rxdma %x rxdma2host %x\0".as_ptr()) as *const u8), ((tx_mask) as i32), ((rx_mask) as i32), ((rx_err_mask) as i32), ((rx_wbm_rel_mask) as i32), ((reo_status_mask) as i32), (((*(int_ctx)).rx_mon_ring_mask) as i32), (((*(int_ctx)).host2rxdma_ring_mask) as i32), (((*(int_ctx)).rxdma2host_ring_mask) as i32));
        {
            index = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }; }
                if !(((index) < ((((*(soc)).num_tx_comp_rings) as i32)))) { break '__kf_loop_1; }
                if (!(((((((1 as i32)) << ((wlan_cfg_get_wbm_ring_num_for_index((*(soc)).wlan_cfg_ctx, index)) as u32))) & (((tx_mask) as i32)))) != 0)) {
                    continue '__kf_loop_1;
                }
                work_done = dp_tx_comp_handler_wrapper(int_ctx, soc, ((*((((&raw mut (*(soc)).tx_comp_ring)) as *mut dp_srng)).wrapping_offset((index) as isize))).hal_srng, ((index) as u8), remaining_quota);
                if (work_done) != 0 {
                    { let __lp = ((((((&raw mut (*(intr_stats)).num_tx_ring_masks)) as *mut u32)).wrapping_offset((index) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    __qdf_trace_noop((((69 as i32)) as u32), ((b"tx mask 0x%x index %d, budget %d, work_done %d\0".as_ptr()) as *const u8), ((tx_mask) as i32), index, budget, work_done);
                }
                { let __old = budget; let __nv = __old.wrapping_sub(((work_done) as i32)); budget = __nv; __nv };
                if ((budget) <= ((0 as i32))) {
                    break '__lbl_budget_done;
                }
                remaining_quota = ((budget) as u32);
            }
        }
        if (rx_err_mask) != 0 {
            work_done = dp_rx_err_process(int_ctx, soc, ((*(soc)).reo_exception_ring).hal_srng, remaining_quota);
            if (work_done) != 0 {
                { let __lp = ((&raw mut (*(intr_stats)).num_rx_err_ring_masks)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                __qdf_trace_noop((((69 as i32)) as u32), ((b"REO Exception Ring: work_done %d budget %d\0".as_ptr()) as *const u8), work_done, budget);
            }
            { let __old = budget; let __nv = __old.wrapping_sub(((work_done) as i32)); budget = __nv; __nv };
            if ((budget) <= ((0 as i32))) {
                break '__lbl_budget_done;
            }
            remaining_quota = ((budget) as u32);
        }
        if (rx_wbm_rel_mask) != 0 {
            work_done = dp_rx_wbm_err_process(int_ctx, soc, ((*(soc)).rx_rel_ring).hal_srng, remaining_quota);
            if (work_done) != 0 {
                { let __lp = ((&raw mut (*(intr_stats)).num_rx_wbm_rel_ring_masks)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                __qdf_trace_noop((((69 as i32)) as u32), ((b"WBM Release Ring: work_done %d budget %d\0".as_ptr()) as *const u8), work_done, budget);
            }
            { let __old = budget; let __nv = __old.wrapping_sub(((work_done) as i32)); budget = __nv; __nv };
            if ((budget) <= ((0 as i32))) {
                break '__lbl_budget_done;
            }
            remaining_quota = ((budget) as u32);
        }
        if (rx_mask) != 0 {
            {
                ring = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = ring; let __nv = (__old).wrapping_add(1); ring = __nv; __old }; }
                    if !(((ring) < ((((*(soc)).num_reo_dest_rings) as i32)))) { break '__kf_loop_2; }
                    if (!((((((rx_mask) as i32)) & ((((1 as i32)) << ((ring) as u32))))) != 0)) {
                        continue '__kf_loop_2;
                    }
                    work_done = dp_rx_process_be(int_ctx, ((*((((&raw mut (*(soc)).reo_dest_ring)) as *mut dp_srng)).wrapping_offset((ring) as isize))).hal_srng, ((ring) as u8), remaining_quota);
                    if (work_done) != 0 {
                        { let __lp = ((((((&raw mut (*(intr_stats)).num_rx_ring_masks)) as *mut u32)).wrapping_offset((ring) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                        __qdf_trace_noop((((69 as i32)) as u32), ((b"rx mask 0x%x ring %d, work_done %d budget %d\0".as_ptr()) as *const u8), ((rx_mask) as i32), ring, work_done, budget);
                        { let __old = budget; let __nv = __old.wrapping_sub(((work_done) as i32)); budget = __nv; __nv };
                        if ((budget) <= ((0 as i32))) {
                            break '__lbl_budget_done;
                        }
                        remaining_quota = ((budget) as u32);
                    }
                }
            }
        }
        if (reo_status_mask) != 0 {
            if (dp_reo_status_ring_handler(int_ctx, soc)) != 0 {
                { let __lp = ((&raw mut ((*(int_ctx)).intr_stats).num_reo_status_ring_masks)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            }
        }
        if core::hint::unlikely((!(dp_monitor_is_vdev_timer_running(soc)))) {
            work_done = ((dp_process_lmac_rings(int_ctx, ((remaining_quota) as i32))) as u32);
            if (work_done) != 0 {
                { let __old = budget; let __nv = __old.wrapping_sub(((work_done) as i32)); budget = __nv; __nv };
                if ((budget) <= ((0 as i32))) {
                    break '__lbl_budget_done;
                }
                remaining_quota = ((budget) as u32);
            }
        }
        qdf_lro_flush((*(int_ctx)).lro_ctx);
        { let __lp = ((&raw mut (*(intr_stats)).num_masks)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    } // label: budget_done
    qdf_atomic_clear_bit(cpu, (((((&raw mut (*(soc)).service_rings_running)) as *mut u64)) as *mut u64));
    dp_umac_reset_trigger_pre_reset_notify_cb(soc);
    return ((dp_budget).wrapping_sub(((budget) as u32)));
    0 as u32
}

// source line 2681
unsafe extern "C" fn dp_soc_ppeds_srng_deinit(mut soc: *mut dp_soc) {
}

// source line 2685
unsafe extern "C" fn dp_soc_ppeds_srng_free(mut soc: *mut dp_soc) {
}

// source line 2689
unsafe extern "C" fn dp_soc_ppeds_srng_alloc(mut soc: *mut dp_soc) -> u32 {
    return (0 as u32);
}

// source line 2694
unsafe extern "C" fn dp_soc_ppeds_srng_init(mut soc: *mut dp_soc) -> u32 {
    return (0 as u32);
}

// source line 2700
unsafe extern "C" fn dp_soc_srng_deinit_be(mut soc: *mut dp_soc) {
    let mut i: u32 = 0 as u32;
    dp_soc_ppeds_srng_deinit(soc);
    if (dp_soc_features::__bf_get_dmac_cmn_src_rxbuf_ring_enabled((((&raw mut (*(soc)).features)) as *const dp_soc_features))) != 0 {
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((*(soc)).num_rx_refill_buf_rings) as u32)))) { break '__kf_loop_1; }
                dp_ssr_dump_srng_unregister(((b"rx_refill_buf_ring\0".as_ptr()) as *mut u8), ((i) as i32));
                dp_srng_deinit(soc, (((((((&raw mut (*(soc)).rx_refill_buf_ring)) as *mut dp_srng)).wrapping_offset((i) as isize))) as *mut dp_srng), (14 as i32), (0 as i32));
            }
        }
    }
}

// source line 2715
unsafe extern "C" fn dp_soc_srng_free_be(mut soc: *mut dp_soc) {
    let mut i: u32 = 0 as u32;
    dp_soc_ppeds_srng_free(soc);
    if (dp_soc_features::__bf_get_dmac_cmn_src_rxbuf_ring_enabled((((&raw mut (*(soc)).features)) as *const dp_soc_features))) != 0 {
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((*(soc)).num_rx_refill_buf_rings) as u32)))) { break '__kf_loop_1; }
                dp_srng_free(soc, (((((((&raw mut (*(soc)).rx_refill_buf_ring)) as *mut dp_srng)).wrapping_offset((i) as isize))) as *mut dp_srng));
            }
        }
    }
}

// source line 2727
unsafe extern "C" fn dp_soc_srng_alloc_be(mut soc: *mut dp_soc) -> u32 {
    let mut soc_cfg_ctx: *mut wlan_cfg_dp_soc_ctxt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cfg_dp_soc_ctxt);
    let mut ring_size: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    '__lbl_fail: {
        soc_cfg_ctx = (*(soc)).wlan_cfg_ctx;
        ring_size = ((wlan_cfg_get_dp_soc_rxdma_refill_ring_size(soc_cfg_ctx)) as u32);
        if (dp_soc_features::__bf_get_dmac_cmn_src_rxbuf_ring_enabled((((&raw mut (*(soc)).features)) as *const dp_soc_features))) != 0 {
            {
                i = (0 as u32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((((*(soc)).num_rx_refill_buf_rings) as u32)))) { break '__kf_loop_1; }
                    if (dp_srng_alloc(soc, (((((((&raw mut (*(soc)).rx_refill_buf_ring)) as *mut dp_srng)).wrapping_offset((i) as isize))) as *mut dp_srng), (14 as i32), ring_size, ((0 as i32)) != 0)) != 0 {
                        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: dp_srng_alloc failed refill ring\0".as_ptr()) as *const u8), ((b"dp_soc_srng_alloc_be\0".as_ptr()) as *const u8), soc);
                        break '__lbl_fail;
                    }
                }
            }
        }
        if (dp_soc_ppeds_srng_alloc(soc)) != 0 {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: ppe rings alloc failed\0".as_ptr()) as *const u8), ((b"dp_soc_srng_alloc_be\0".as_ptr()) as *const u8), soc);
            break '__lbl_fail;
        }
        return (0 as u32);
    } // label: fail
    dp_soc_srng_free_be(soc);
    return (((2 as i32)) as u32);
    0 as u32
}

// source line 2759
unsafe extern "C" fn dp_soc_srng_init_be(mut soc: *mut dp_soc) -> u32 {
    let mut i: i32 = 0 as i32;
    '__lbl_fail: {
        i = (0 as i32);
        if (dp_soc_features::__bf_get_dmac_cmn_src_rxbuf_ring_enabled((((&raw mut (*(soc)).features)) as *const dp_soc_features))) != 0 {
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((((*(soc)).num_rx_refill_buf_rings) as i32)))) { break '__kf_loop_1; }
                    if (dp_srng_init(soc, (((((((&raw mut (*(soc)).rx_refill_buf_ring)) as *mut dp_srng)).wrapping_offset((i) as isize))) as *mut dp_srng), (14 as i32), (0 as i32), (0 as i32))) != 0 {
                        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: dp_srng_init failed refill ring\0".as_ptr()) as *const u8), ((b"dp_soc_srng_init_be\0".as_ptr()) as *const u8), soc);
                        break '__lbl_fail;
                    }
                    dp_ssr_dump_srng_register(((b"rx_refill_buf_ring\0".as_ptr()) as *mut u8), (((((((&raw mut (*(soc)).rx_refill_buf_ring)) as *mut dp_srng)).wrapping_offset((i) as isize))) as *mut dp_srng), i);
                }
            }
        }
        if (dp_soc_ppeds_srng_init(soc)) != 0 {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: ppe ds rings init failed\0".as_ptr()) as *const u8), ((b"dp_soc_srng_init_be\0".as_ptr()) as *const u8), soc);
            break '__lbl_fail;
        }
        return (0 as u32);
    } // label: fail
    dp_soc_srng_deinit_be(soc);
    return (((2 as i32)) as u32);
    0 as u32
}

// source line 2791
#[inline(always)]
unsafe extern "C" fn dp_mlo_peer_find_hash_index(mut mld_hash_obj: *mut dp_soc_be, mut mac_addr: *mut dp_align_mac_addr) -> u32 {
    let mut index: u32 = ((((((((((*(mac_addr)).align2).bytes_ab) as i32)) ^ (((((*(mac_addr)).align2).bytes_cd) as i32)))) ^ (((((*(mac_addr)).align2).bytes_ef) as i32)))) as u32);
    { let __old = index; let __nv = (__old ^ (((index) >> ((((*(mld_hash_obj)).mld_peer_hash).idx_bits) as u32)))); index = __nv; __nv };
    { let __old = index; let __nv = (__old & (((*(mld_hash_obj)).mld_peer_hash).mask)); index = __nv; __nv };
    return index;
}

// source line 2808
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mlo_peer_find_hash_attach_be(mut mld_hash_obj: *mut dp_soc_be, mut hash_elems: i32) -> u32 {
    let mut i: i32 = 0 as i32;
    let mut log2: i32 = 0 as i32;
    if (!(!(mld_hash_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    { let __old = hash_elems; let __nv = __old.wrapping_mul((2 as i32)); hash_elems = __nv; __nv };
    { let __old = hash_elems; let __nv = (__old >> (((0 as i32)) as u32)); hash_elems = __nv; __nv };
    log2 = dp_log2_ceil(((hash_elems) as u32));
    hash_elems = (((1 as i32)) << ((log2) as u32));
    ((*(mld_hash_obj)).mld_peer_hash).mask = ((((hash_elems).wrapping_sub((1 as i32)))) as u32);
    ((*(mld_hash_obj)).mld_peer_hash).idx_bits = ((log2) as u32);
    ((*(mld_hash_obj)).mld_peer_hash).bins = ((__qdf_mem_malloc(((((hash_elems) as u64)).wrapping_mul((16u64))), ((b"dp_mlo_peer_find_hash_attach_be\0".as_ptr()) as *const u8), (((2825 as i32)) as u32))) as *mut __anon_rec_8314a3c64f1c);
    if (!(!(((*(mld_hash_obj)).mld_peer_hash).bins).is_null())) {
        return (((2 as i32)) as u32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (hash_elems))) { break '__kf_loop_1; }
            (*(((((((*(mld_hash_obj)).mld_peer_hash).bins).wrapping_offset((i) as isize))) as *mut __anon_rec_8314a3c64f1c))).tqh_first = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
            (*(((((((*(mld_hash_obj)).mld_peer_hash).bins).wrapping_offset((i) as isize))) as *mut __anon_rec_8314a3c64f1c))).tqh_last = (((&raw mut (*(((((((*(mld_hash_obj)).mld_peer_hash).bins).wrapping_offset((i) as isize))) as *mut __anon_rec_8314a3c64f1c))).tqh_first)) as *mut *mut dp_peer);
        }
    }
    qdf_spinlock_create((((&raw mut (*(mld_hash_obj)).mld_peer_hash_lock)) as *mut qdf_spinlock), ((b"dp_mlo_peer_find_hash_attach_be\0".as_ptr()) as *const u8), (2832 as i32));
    return (0 as u32);
}

// source line 2838
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mlo_peer_find_hash_detach_be(mut mld_hash_obj: *mut dp_soc_be) {
    if (!(!(mld_hash_obj).is_null())) {
        return;
    }
    if !(((*(mld_hash_obj)).mld_peer_hash).bins).is_null() {
        __qdf_mem_free(((((*(mld_hash_obj)).mld_peer_hash).bins) as *mut core::ffi::c_void));
        ((*(mld_hash_obj)).mld_peer_hash).bins = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __anon_rec_8314a3c64f1c);
        qdf_spinlock_destroy((((&raw mut (*(mld_hash_obj)).mld_peer_hash_lock)) as *mut qdf_spinlock));
    }
}

// source line 2880
unsafe extern "C" fn dp_mlo_peer_find_hash_attach_wrapper(mut soc: *mut dp_soc) -> u32 {
    let mut mld_hash_obj: *mut dp_soc_be = dp_mlo_get_peer_hash_obj(soc);
    if (!(!(mld_hash_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    return dp_mlo_peer_find_hash_attach_be(mld_hash_obj, (((*(soc)).max_peers) as i32));
}

// source line 2892
unsafe extern "C" fn dp_mlo_peer_find_hash_detach_wrapper(mut soc: *mut dp_soc) {
    let mut mld_hash_obj: *mut dp_soc_be = dp_mlo_get_peer_hash_obj(soc);
    if (!(!(mld_hash_obj).is_null())) {
        return;
    }
    dp_mlo_peer_find_hash_detach_be(mld_hash_obj);
    return;
}

// source line 2904
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mlo_dev_ctxt_list_attach_wrapper(mut mlo_dev_obj: *mut dp_soc_be) {
    dp_mlo_dev_ctxt_list_attach(mlo_dev_obj);
}

// source line 2909
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mlo_dev_ctxt_list_detach_wrapper(mut mlo_dev_obj: *mut dp_soc_be) {
    dp_mlo_dev_ctxt_list_detach(mlo_dev_obj);
}

// source line 2915
unsafe extern "C" fn dp_get_hw_link_id_be(mut pdev: *mut dp_pdev) -> u8 {
    return (0 as u8);
}

// source line 2922
unsafe extern "C" fn dp_mlo_peer_find_hash_find_be(mut soc: *mut dp_soc, mut peer_mac_addr: *mut u8, mut mac_addr_is_aligned: i32, mut mod_id: u32, mut vdev_id: u8) -> *mut dp_peer {
    let mut local_mac_addr_aligned: dp_align_mac_addr = core::mem::zeroed::<dp_align_mac_addr>();
    let mut mac_addr: *mut dp_align_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_align_mac_addr);
    let mut index: u32 = 0 as u32;
    let mut peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    let mut vdev: *mut dp_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
    let mut mld_hash_obj: *mut dp_soc_be = dp_mlo_get_peer_hash_obj(soc);
    if (!(!(mld_hash_obj).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    }
    if (!(!(((*(mld_hash_obj)).mld_peer_hash).bins).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    }
    if (mac_addr_is_aligned) != 0 {
        mac_addr = ((peer_mac_addr) as *mut dp_align_mac_addr);
    } else {
        qdf_mem_copy((((((((((&raw mut (local_mac_addr_aligned).raw)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), ((peer_mac_addr) as *const core::ffi::c_void), (((6 as i32)) as u32));
        mac_addr = (((&raw mut (local_mac_addr_aligned))) as *mut dp_align_mac_addr);
    }
    if ((((vdev_id) as i32)) != ((255 as i32))) {
        vdev = dp_vdev_get_ref_by_id(soc, vdev_id, mod_id);
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null\0".as_ptr()) as *const u8), ((b"dp_mlo_peer_find_hash_find_be\0".as_ptr()) as *const u8));
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
        }
    } else {
        vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
    }
    index = dp_mlo_peer_find_hash_index(mld_hash_obj, mac_addr);
    qdf_spin_lock_bh((((&raw mut (*(mld_hash_obj)).mld_peer_hash_lock)) as *mut qdf_spinlock), ((b"dp_mlo_peer_find_hash_find_be\0".as_ptr()) as *const u8));
    {
        peer = (*(((((((*(mld_hash_obj)).mld_peer_hash).bins).wrapping_offset((index) as isize))) as *mut __anon_rec_8314a3c64f1c))).tqh_first;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut dp_peer = ((*(peer)).hash_list_elem).tqe_next; peer = __v; __v }; }
            if !(!(peer).is_null()) { break '__kf_loop_1; }
            if ((dp_peer_find_mac_addr_cmp(mac_addr, (((&raw mut (*(peer)).mac_addr)) as *mut dp_align_mac_addr))) == ((0 as i32))) {
                if ((((((vdev_id) as i32)) == ((255 as i32)))) || (((dp_peer_find_mac_addr_cmp((((&raw mut (*((*(peer)).vdev)).mld_mac_addr)) as *mut dp_align_mac_addr), (((&raw mut (*(vdev)).mld_mac_addr)) as *mut dp_align_mac_addr))) == ((0 as i32))))) {
                    if ((dp_peer_get_ref((core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc), peer, mod_id)) != ((0 as u32))) {
                        peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
                    }
                    if !(vdev).is_null() {
                        dp_vdev_unref_delete(soc, vdev, mod_id);
                    }
                    qdf_spin_unlock_bh((((&raw mut (*(mld_hash_obj)).mld_peer_hash_lock)) as *mut qdf_spinlock));
                    return peer;
                }
            }
        }
    }
    if !(vdev).is_null() {
        dp_vdev_unref_delete(soc, vdev, mod_id);
    }
    qdf_spin_unlock_bh((((&raw mut (*(mld_hash_obj)).mld_peer_hash_lock)) as *mut qdf_spinlock));
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
}

// source line 2994
unsafe extern "C" fn dp_mlo_peer_find_hash_remove_be(mut soc: *mut dp_soc, mut peer: *mut dp_peer) {
    let mut index: u32 = 0 as u32;
    let mut tmppeer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    let mut found: i32 = (0 as i32);
    let mut mld_hash_obj: *mut dp_soc_be = dp_mlo_get_peer_hash_obj(soc);
    if (!(!(mld_hash_obj).is_null())) {
        return;
    }
    index = dp_mlo_peer_find_hash_index(mld_hash_obj, (((&raw mut (*(peer)).mac_addr)) as *mut dp_align_mac_addr));
    {
        if (!((!((((*(((((((*(mld_hash_obj)).mld_peer_hash).bins).wrapping_offset((index) as isize))) as *mut __anon_rec_8314a3c64f1c))).tqh_first) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer))))))) {
        }
    }
    qdf_spin_lock_bh((((&raw mut (*(mld_hash_obj)).mld_peer_hash_lock)) as *mut qdf_spinlock), ((b"dp_mlo_peer_find_hash_remove_be\0".as_ptr()) as *const u8));
    {
        tmppeer = (*(((((((*(mld_hash_obj)).mld_peer_hash).bins).wrapping_offset((index) as isize))) as *mut __anon_rec_8314a3c64f1c))).tqh_first;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut dp_peer = ((*(tmppeer)).hash_list_elem).tqe_next; tmppeer = __v; __v }; }
            if !(!(tmppeer).is_null()) { break '__kf_loop_1; }
            if ((tmppeer) == (peer)) {
                found = (1 as i32);
                break '__kf_loop_1;
            }
        }
    }
    {
        if (!((found) != 0)) {
        }
    }
    {
        if ((((*(peer)).hash_list_elem).tqe_next) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer))) {
            ((*(((*(peer)).hash_list_elem).tqe_next)).hash_list_elem).tqe_prev = ((*(peer)).hash_list_elem).tqe_prev;
        } else {
            (*(((((((*(mld_hash_obj)).mld_peer_hash).bins).wrapping_offset((index) as isize))) as *mut __anon_rec_8314a3c64f1c))).tqh_last = ((*(peer)).hash_list_elem).tqe_prev;
        }
        (*(((*(peer)).hash_list_elem).tqe_prev)) = ((*(peer)).hash_list_elem).tqe_next;
        {
            ((*(peer)).hash_list_elem).tqe_next = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
        }
        {
            ((*(peer)).hash_list_elem).tqe_prev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut dp_peer);
        }
    }
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Peer %pK (%pM) removed. (found %u)\0".as_ptr()) as *const u8), ((b"dp_mlo_peer_find_hash_remove_be\0".as_ptr()) as *const u8), peer, (((&raw mut ((*(peer)).mac_addr).raw)) as *mut u8), found);
    dp_peer_unref_delete(peer, (((12 as i32)) as u32));
    qdf_spin_unlock_bh((((&raw mut (*(mld_hash_obj)).mld_peer_hash_lock)) as *mut qdf_spinlock));
}

// source line 3029
unsafe extern "C" fn dp_mlo_peer_find_hash_add_be(mut soc: *mut dp_soc, mut peer: *mut dp_peer) {
    let mut index: u32 = 0 as u32;
    let mut mld_hash_obj: *mut dp_soc_be = dp_mlo_get_peer_hash_obj(soc);
    if (!(!(mld_hash_obj).is_null())) {
        return;
    }
    index = dp_mlo_peer_find_hash_index(mld_hash_obj, (((&raw mut (*(peer)).mac_addr)) as *mut dp_align_mac_addr));
    qdf_spin_lock_bh((((&raw mut (*(mld_hash_obj)).mld_peer_hash_lock)) as *mut qdf_spinlock), ((b"dp_mlo_peer_find_hash_add_be\0".as_ptr()) as *const u8));
    if (((0 as u32)) != (dp_peer_get_ref((core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc), peer, (((12 as i32)) as u32)))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: fail to get peer ref:%pM\0".as_ptr()) as *const u8), ((b"dp_mlo_peer_find_hash_add_be\0".as_ptr()) as *const u8), (((&raw mut ((*(peer)).mac_addr).raw)) as *mut u8));
        qdf_spin_unlock_bh((((&raw mut (*(mld_hash_obj)).mld_peer_hash_lock)) as *mut qdf_spinlock));
        return;
    }
    {
        ((*(peer)).hash_list_elem).tqe_next = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
        ((*(peer)).hash_list_elem).tqe_prev = (*(((((((*(mld_hash_obj)).mld_peer_hash).bins).wrapping_offset((index) as isize))) as *mut __anon_rec_8314a3c64f1c))).tqh_last;
        (*((*(((((((*(mld_hash_obj)).mld_peer_hash).bins).wrapping_offset((index) as isize))) as *mut __anon_rec_8314a3c64f1c))).tqh_last)) = peer;
        (*(((((((*(mld_hash_obj)).mld_peer_hash).bins).wrapping_offset((index) as isize))) as *mut __anon_rec_8314a3c64f1c))).tqh_last = (((&raw mut ((*(peer)).hash_list_elem).tqe_next)) as *mut *mut dp_peer);
    }
    qdf_spin_unlock_bh((((&raw mut (*(mld_hash_obj)).mld_peer_hash_lock)) as *mut qdf_spinlock));
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Peer %pK (%pM) added\0".as_ptr()) as *const u8), ((b"dp_mlo_peer_find_hash_add_be\0".as_ptr()) as *const u8), peer, (((&raw mut ((*(peer)).mac_addr).raw)) as *mut u8));
}

// source line 3058
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_print_mlo_ast_stats_be(mut soc: *mut dp_soc) {
    let mut index: u32 = 0 as u32;
    let mut peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    let mut mld_hash_obj: *mut dp_soc_be = dp_mlo_get_peer_hash_obj(soc);
    if (!(!(mld_hash_obj).is_null())) {
        return;
    }
    qdf_spin_lock_bh((((&raw mut (*(mld_hash_obj)).mld_peer_hash_lock)) as *mut qdf_spinlock), ((b"dp_print_mlo_ast_stats_be\0".as_ptr()) as *const u8));
    {
        index = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }; }
            if !(((index) < (((*(mld_hash_obj)).mld_peer_hash).mask))) { break '__kf_loop_1; }
            {
                peer = (*(((((((*(mld_hash_obj)).mld_peer_hash).bins).wrapping_offset((index) as isize))) as *mut __anon_rec_8314a3c64f1c))).tqh_first;
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut dp_peer = ((*(peer)).hash_list_elem).tqe_next; peer = __v; __v }; }
                    if !(!(peer).is_null()) { break '__kf_loop_2; }
                    dp_print_peer_ast_entries(soc, peer, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                }
            }
        }
    }
    qdf_spin_unlock_bh((((&raw mut (*(mld_hash_obj)).mld_peer_hash_lock)) as *mut qdf_spinlock));
}

// source line 3289
unsafe extern "C" fn dp_txrx_set_mlo_mcast_primary_vdev_param_be(mut vdev: *mut dp_vdev, mut val: cdp_config_param_t) {
}

// source line 3296
unsafe extern "C" fn dp_txrx_get_vdev_mcast_param_be(mut soc: *mut dp_soc, mut vdev: *mut dp_vdev, mut val: *mut cdp_config_param_t) -> u32 {
    return (0 as u32);
}

// source line 3305
unsafe extern "C" fn dp_txrx_reset_mlo_mcast_primary_vdev_param_be(mut vdev: *mut dp_vdev, mut val: cdp_config_param_t) {
}

// source line 3312
unsafe extern "C" fn dp_get_vdev_stats_for_unmap_peer_be(mut vdev: *mut dp_vdev, mut peer: *mut dp_peer) {
}

// source line 3328
unsafe extern "C" fn dp_tx_implicit_rbm_set_be(mut soc: *mut dp_soc, mut tx_ring_id: u8, mut bm_id: u8) {
}

// source line 3345
unsafe extern "C" fn dp_txrx_set_vdev_param_be(mut soc: *mut dp_soc, mut vdev: *mut dp_vdev, mut param: u32, mut val: cdp_config_param_t) -> u32 {
    let mut be_soc: *mut dp_soc_be = dp_get_be_soc_from_dp_soc(soc);
    let mut be_vdev: *mut dp_vdev_be = dp_get_be_vdev_from_dp_vdev(vdev);
    match ((param) as i128) {
        12 | 22 | 6 => '__kf_sw_1: {
            dp_tx_update_bank_profile(be_soc, be_vdev);
            dp_tx_update_vp_profile(be_soc, be_vdev);
            break '__kf_sw_1;
        },
        9 => '__kf_sw_1: {
            if (((*(vdev)).tx_encap_type) == ((0 as u32))) {
                dp_tx_update_bank_profile(be_soc, be_vdev);
            }
            break '__kf_sw_1;
        },
        23 => '__kf_sw_1: {
            dp_txrx_set_mlo_mcast_primary_vdev_param_be(vdev, val);
            break '__kf_sw_1;
        },
        24 => '__kf_sw_1: {
            dp_txrx_reset_mlo_mcast_primary_vdev_param_be(vdev, val);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((69 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: invalid param %d\0".as_ptr()) as *const u8), ((b"dp_txrx_set_vdev_param_be\0".as_ptr()) as *const u8), param);
            break '__kf_sw_1;
        },
    }
    return (0 as u32);
}

// source line 3381
#[inline(always)]
unsafe extern "C" fn dp_soc_max_peer_id_set(mut soc: *mut dp_soc) {
    (*(soc)).peer_id_shift = ((dp_log2_ceil((*(soc)).max_peers)) as u32);
    (*(soc)).peer_id_mask = (((((((1 as i32)) << (((*(soc)).peer_id_shift) as u32))).wrapping_sub((1 as i32)))) as u32);
    (*(soc)).max_peer_id = (((((1 as i32)) << (((((*(soc)).peer_id_shift).wrapping_add((((1 as i32)) as u32)))) as u32))) as u32);
}

// source line 3407
unsafe extern "C" fn dp_peer_map_detach_be(mut soc: *mut dp_soc) {
    if (*(soc)).host_ast_db_enable {
        dp_peer_ast_hash_detach(soc);
    }
}

// source line 3413
unsafe extern "C" fn dp_peer_map_attach_be(mut soc: *mut dp_soc) -> u32 {
    let mut status: u32 = 0 as u32;
    if (*(soc)).host_ast_db_enable {
        status = dp_peer_ast_hash_attach(soc);
        if (((0 as u32)) != (status)) {
            return status;
        }
    }
    dp_soc_max_peer_id_set(soc);
    return (0 as u32);
}

// source line 3760
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mlo_dev_ctxt_list_attach(mut mlo_dev_obj: *mut dp_soc_be) {
}

// source line 3764
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mlo_dev_ctxt_list_detach(mut mlo_dev_obj: *mut dp_soc_be) {
}

// source line 3769
#[inline(always)]
unsafe extern "C" fn dp_mlo_dev_ctxt_create(mut soc_hdl: *mut cdp_soc_t, mut mld_mac_addr: *mut u8) -> u32 {
    return (0 as u32);
}

// source line 3776
#[inline(always)]
unsafe extern "C" fn dp_mlo_dev_ctxt_destroy(mut soc_hdl: *mut cdp_soc_t, mut mld_mac_addr: *mut u8) -> u32 {
    return (0 as u32);
}

// source line 3783
#[inline(always)]
unsafe extern "C" fn dp_mlo_dev_ctxt_vdev_attach(mut soc_hdl: *mut cdp_soc_t, mut vdev_id: u8, mut mld_mac_addr: *mut u8) -> u32 {
    return (0 as u32);
}

// source line 3791
#[inline(always)]
unsafe extern "C" fn dp_mlo_dev_ctxt_vdev_detach(mut soc_hdl: *mut cdp_soc_t, mut vdev_id: u8, mut mld_mac_addr: *mut u8) -> u32 {
    return (0 as u32);
}

// source line 3810
#[inline(always)]
unsafe extern "C" fn dp_initialize_arch_ops_be_mcast_mlo(mut arch_ops: *mut dp_arch_ops) {
}

// source line 3831
#[inline(always)]
unsafe extern "C" fn dp_initialize_arch_ops_be_mlo_multi_chip(mut arch_ops: *mut dp_arch_ops) {
}

// source line 3837
#[inline(always)]
unsafe extern "C" fn dp_initialize_arch_ops_be_mlo(mut arch_ops: *mut dp_arch_ops) {
    dp_initialize_arch_ops_be_mcast_mlo(arch_ops);
    dp_initialize_arch_ops_be_mlo_multi_chip(arch_ops);
    (*(arch_ops)).mlo_peer_find_hash_detach = Some(dp_mlo_peer_find_hash_detach_wrapper);
    (*(arch_ops)).mlo_peer_find_hash_attach = Some(dp_mlo_peer_find_hash_attach_wrapper);
    (*(arch_ops)).mlo_peer_find_hash_add = Some(dp_mlo_peer_find_hash_add_be);
    (*(arch_ops)).mlo_peer_find_hash_remove = Some(dp_mlo_peer_find_hash_remove_be);
    (*(arch_ops)).mlo_peer_find_hash_find = Some(dp_mlo_peer_find_hash_find_be);
    (*(arch_ops)).get_hw_link_id = Some(dp_get_hw_link_id_be);
}

// source line 3862
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_soc_initialize_cdp_cmn_mlo_ops(mut soc: *mut dp_soc) {
    (*(((*(soc)).cdp_soc).ops)).cmn_mlo_ops = (((&raw mut (dp_cmn_mlo_ops))) as *mut cdp_cmn_mlo_ops);
}

// source line 3942
unsafe extern "C" fn dp_peer_get_reo_hash_be(mut vdev: *mut dp_vdev, mut setup_info: *mut cdp_peer_setup_info, mut reo_dest: *mut u32, mut hash_based: *mut bool, mut lmac_peer_id_msb: *mut u8) {
    dp_vdev_get_default_reo_hash(vdev, reo_dest, hash_based);
}

// source line 3951
unsafe extern "C" fn dp_reo_remap_config_be(mut soc: *mut dp_soc, mut remap0: *mut u32, mut remap1: *mut u32, mut remap2: *mut u32) -> bool {
    return dp_reo_remap_config(soc, remap0, remap1, remap2);
}

// source line 3968
#[inline(always)]
unsafe extern "C" fn dp_initialize_arch_ops_be_single_dev(mut arch_ops: *mut dp_arch_ops) {
}

// source line 3998
#[inline(always)]
unsafe extern "C" fn dp_initialize_arch_ops_be_ipa(mut arch_ops: *mut dp_arch_ops) {
}

// source line 4018
#[inline(always)]
unsafe extern "C" fn dp_initialize_arch_ops_be_ipa_opt_dp_ctrl(mut arch_ops: *mut dp_arch_ops) {
}

// source line 4023
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_initialize_arch_ops_be(mut arch_ops: *mut dp_arch_ops) {
    (*(arch_ops)).tx_hw_enqueue = Some(dp_tx_hw_enqueue_be);
    (*(arch_ops)).dp_rx_process = Some(dp_rx_process_be);
    (*(arch_ops)).dp_tx_send_fast = Some(dp_tx_fast_send_be);
    (*(arch_ops)).tx_comp_get_params_from_hal_desc = Some(dp_tx_comp_get_params_from_hal_desc_be);
    (*(arch_ops)).tx_comp_ring_desc_mark_invalid = Some(dp_srng_tx_comp_ring_desc_mark_invalid);
    (*(arch_ops)).dp_tx_process_htt_completion = Some(dp_tx_process_htt_completion_be);
    (*(arch_ops)).dp_tx_desc_pool_alloc = Some(dp_tx_desc_pool_alloc_be);
    (*(arch_ops)).dp_tx_desc_pool_free = Some(dp_tx_desc_pool_free_be);
    (*(arch_ops)).dp_tx_desc_pool_init = Some(dp_tx_desc_pool_init_be);
    (*(arch_ops)).dp_tx_desc_pool_deinit = Some(dp_tx_desc_pool_deinit_be);
    (*(arch_ops)).dp_rx_desc_pool_init = Some(dp_rx_desc_pool_init_be);
    (*(arch_ops)).dp_rx_desc_pool_deinit = Some(dp_rx_desc_pool_deinit_be);
    (*(arch_ops)).dp_wbm_get_rx_desc_from_hal_desc = Some(dp_wbm_get_rx_desc_from_hal_desc_be);
    (*(arch_ops)).dp_tx_compute_hw_delay = Some(dp_tx_compute_tx_delay_be);
    (*(arch_ops)).dp_rx_wbm_err_reap_desc = Some(dp_rx_wbm_err_reap_desc_be);
    (*(arch_ops)).dp_rx_null_q_desc_handle = Some(dp_rx_null_q_desc_handle_be);
    (*(arch_ops)).dp_rx_intrabss_mlo_mcbc_fwd = Some(dp_rx_intrabss_mlo_mcbc_fwd_be);
    (*(arch_ops)).dp_rx_intrabss_get_params = Some(dp_rx_intrabss_get_params_be);
    (*(arch_ops)).dp_rx_intrabss_get_mcbc_params = Some(dp_rx_intrabss_get_mcbc_params_be);
    (*(arch_ops)).txrx_get_context_size = Some(dp_get_context_size_be);
    (*(arch_ops)).txrx_get_mon_context_size = Some(dp_mon_get_context_size_be);
    (*(arch_ops)).dp_rx_desc_cookie_2_va = Some(dp_rx_desc_cookie_2_va_be);
    (*(arch_ops)).dp_rx_intrabss_mcast_handler = Some(dp_rx_intrabss_mcast_handler_be);
    (*(arch_ops)).dp_rx_word_mask_subscribe = Some(dp_rx_word_mask_subscribe_be);
    (*(arch_ops)).txrx_soc_attach = Some(dp_soc_attach_be);
    (*(arch_ops)).txrx_soc_detach = Some(dp_soc_detach_be);
    (*(arch_ops)).txrx_soc_init = Some(dp_soc_init_be);
    (*(arch_ops)).txrx_soc_deinit = Some(dp_soc_deinit_be_wrapper);
    (*(arch_ops)).txrx_soc_srng_alloc = Some(dp_soc_srng_alloc_be);
    (*(arch_ops)).txrx_soc_srng_init = Some(dp_soc_srng_init_be);
    (*(arch_ops)).txrx_soc_srng_deinit = Some(dp_soc_srng_deinit_be);
    (*(arch_ops)).txrx_soc_srng_free = Some(dp_soc_srng_free_be);
    (*(arch_ops)).txrx_pdev_attach = Some(dp_pdev_attach_be);
    (*(arch_ops)).txrx_pdev_detach = Some(dp_pdev_detach_be);
    (*(arch_ops)).txrx_vdev_attach = Some(dp_vdev_attach_be);
    (*(arch_ops)).txrx_vdev_detach = Some(dp_vdev_detach_be);
    (*(arch_ops)).txrx_peer_setup = Some(dp_peer_setup_be);
    (*(arch_ops)).txrx_peer_map_attach = Some(dp_peer_map_attach_be);
    (*(arch_ops)).txrx_peer_map_detach = Some(dp_peer_map_detach_be);
    (*(arch_ops)).dp_rxdma_ring_sel_cfg = Some(dp_rxdma_ring_sel_cfg_be);
    (*(arch_ops)).dp_rx_peer_metadata_peer_id_get = Some(dp_rx_peer_metadata_peer_id_get_be);
    (*(arch_ops)).soc_cfg_attach = Some(dp_soc_cfg_attach_be);
    (*(arch_ops)).tx_implicit_rbm_set = Some(dp_tx_implicit_rbm_set_be);
    (*(arch_ops)).txrx_set_vdev_param = Some(dp_txrx_set_vdev_param_be);
    dp_initialize_arch_ops_be_mlo(arch_ops);
    (*(arch_ops)).dp_soc_get_num_soc = Some(dp_soc_get_num_soc_be);
    (*(arch_ops)).dp_peer_rx_reorder_queue_setup = Some(dp_peer_rx_reorder_queue_setup_be);
    (*(arch_ops)).dp_rx_peer_set_link_id = Some(dp_rx_set_link_id_be);
    (*(arch_ops)).txrx_print_peer_stats = Some(dp_print_peer_txrx_stats_be);
    dp_init_near_full_arch_ops_be(arch_ops);
    (*(arch_ops)).get_reo_qdesc_addr = Some(dp_rx_get_reo_qdesc_addr_be);
    (*(arch_ops)).get_rx_hash_key = Some(dp_get_rx_hash_key_be);
    (*(arch_ops)).dp_set_rx_fst = Some(dp_set_rx_fst_be);
    (*(arch_ops)).dp_get_rx_fst = Some(dp_get_rx_fst_be);
    (*(arch_ops)).dp_rx_fst_deref = Some(dp_rx_fst_release_ref_be);
    (*(arch_ops)).dp_rx_fst_ref = Some(dp_rx_fst_get_ref_be);
    (*(arch_ops)).print_mlo_ast_stats = Some(dp_print_mlo_ast_stats_be);
    (*(arch_ops)).peer_get_reo_hash = Some(dp_peer_get_reo_hash_be);
    (*(arch_ops)).reo_remap_config = Some(dp_reo_remap_config_be);
    (*(arch_ops)).txrx_get_vdev_mcast_param = Some(dp_txrx_get_vdev_mcast_param_be);
    (*(arch_ops)).txrx_srng_init = Some(dp_srng_init_be);
    (*(arch_ops)).dp_get_vdev_stats_for_unmap_peer = Some(dp_get_vdev_stats_for_unmap_peer_be);
    (*(arch_ops)).dp_update_ring_hptp = Some(dp_update_ring_hptp);
    (*(arch_ops)).dp_flush_tx_ring = Some(dp_flush_tcl_ring);
    (*(arch_ops)).dp_soc_interrupt_attach = Some(dp_soc_interrupt_attach_be);
    (*(arch_ops)).dp_soc_attach_poll = Some(dp_soc_attach_poll_be);
    (*(arch_ops)).dp_soc_interrupt_detach = Some(dp_soc_interrupt_detach_be);
    (*(arch_ops)).dp_service_srngs = Some(dp_service_srngs_be);
    (*(arch_ops)).dp_mlo_tx_pool_map = Some(dp_mlo_tx_pool_map_be);
    (*(arch_ops)).dp_mlo_tx_pool_unmap = Some(dp_mlo_tx_pool_unmap_be);
    (*(arch_ops)).dp_tx_override_flow_pool_id = Some(dp_tx_override_flow_pool_id_be);
    dp_initialize_arch_ops_be_ipa(arch_ops);
    dp_initialize_arch_ops_be_single_dev(arch_ops);
    dp_initialize_arch_ops_be_fisa(arch_ops);
    dp_initialize_arch_ops_be_ipa_opt_dp_ctrl(arch_ops);
}

