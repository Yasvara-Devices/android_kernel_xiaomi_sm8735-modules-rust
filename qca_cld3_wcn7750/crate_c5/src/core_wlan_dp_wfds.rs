// ===========================================================================
// LAYER 1: Module Core Logic — wlan_dp_wfds
// Source: qcom/opensource/wlan/qcacld-3.0/components/dp/core/src/wlan_dp_wfds.c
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
    pub static mut gp_dl_wfds_ctx: *mut dp_direct_link_wfds_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_direct_link_wfds_context);
}
use __globals::gp_dl_wfds_ctx;

// source line 36
unsafe extern "C" fn dp_wfds_send_config_msg(mut dl_wfds: *mut dp_direct_link_wfds_context) -> u32 {
    let mut direct_link_ctx: *mut dp_direct_link_context = (*(dl_wfds)).direct_link_ctx;
    let mut dp_ctx: *mut wlan_dp_psoc_context = (*(direct_link_ctx)).dp_ctx;
    let mut info: *mut wlan_qmi_wfds_config_req_msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_qmi_wfds_config_req_msg);
    let mut dp_soc: *mut dp_soc = ((wlan_psoc_get_dp_handle((*(dp_ctx)).psoc)) as *mut dp_soc);
    let mut hif_ctx: *mut hif_opaque_softc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_opaque_softc);
    let mut qdf_dev: *mut __qdf_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __qdf_device);
    let mut hal_soc: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut mem_info: hal_mem_info = { let mut __init: hal_mem_info = core::mem::zeroed();
__init.dev_base_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init };
    let mut ce_info: [hif_direct_link_ce_info; 3] = { let mut __init: [hif_direct_link_ce_info; 3] = core::mem::zeroed();
__init };
    let mut status: u32 = 0 as u32;
    let mut srng_info: *mut hif_ce_ring_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_ce_ring_info);
    let mut srng_params: hal_srng_params = { let mut __init: hal_srng_params = core::mem::zeroed();
__init.ring_base_paddr = (0 as u64);
__init };
    let mut refill_ring: *mut hal_ring_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hal_ring_handle);
    let mut fw_lpass_mem_iova: u64 = (0 as u64);
    let mut fw_lpass_mem_size: u64 = 0 as u64;
    let mut lpass_sid: u16 = (0 as u16);
    let mut i: u8 = 0 as u8;
    qdf_dev = (*(dp_ctx)).qdf_dev;
    if (((((!(!(dp_soc).is_null()))) || ((!(!((*(dp_soc)).hif_handle).is_null()))))) || ((!(!(qdf_dev).is_null())))) {
        return (((16 as i32)) as u32);
    }
    hif_ctx = (*(dp_soc)).hif_handle;
    hal_soc = hif_get_hal_handle(hif_ctx);
    if (!(!(hal_soc).is_null())) {
        return (((16 as i32)) as u32);
    }
    hal_get_meminfo(((hal_soc) as *mut hal_soc_handle), (((&raw mut (mem_info))) as *mut hal_mem_info));
    info = ((__qdf_mem_malloc((336u64), ((b"dp_wfds_send_config_msg\0".as_ptr()) as *const u8), (((70 as i32)) as u32))) as *mut wlan_qmi_wfds_config_req_msg);
    if (!(!(info).is_null())) {
        return (((2 as i32)) as u32);
    }
    (*(info)).shadow_rdptr_mem_paddr = (((mem_info).shadow_rdptr_mem_paddr) as u64);
    (*(info)).shadow_rdptr_mem_size = (924 as u64);
    (*(info)).shadow_wrptr_mem_paddr = (((mem_info).shadow_wrptr_mem_paddr) as u64);
    (*(info)).shadow_wrptr_mem_size = (192 as u64);
    (*(info)).pcie_bar_pa = (((mem_info).dev_base_paddr) as u64);
    ((*(dl_wfds)).iommu_cfg).shadow_rdptr_paddr = (*(info)).shadow_rdptr_mem_paddr;
    ((*(dl_wfds)).iommu_cfg).shadow_rdptr_map_size = (((*(info)).shadow_rdptr_mem_size) as u16);
    ((*(dl_wfds)).iommu_cfg).shadow_wrptr_paddr = (*(info)).shadow_wrptr_mem_paddr;
    ((*(dl_wfds)).iommu_cfg).shadow_wrptr_map_size = (((*(info)).shadow_wrptr_mem_size) as u16);
    if (!((*(dl_wfds)).is_audio_shared_iommu_group)) {
        pld_audio_smmu_map((*(qdf_dev)).dev, qdf_mem_paddr_from_dmaaddr(qdf_dev, (*(info)).shadow_rdptr_mem_paddr), (*(info)).shadow_rdptr_mem_paddr, (*(info)).shadow_rdptr_mem_size);
    }
    if (!((*(dl_wfds)).is_audio_shared_iommu_group)) {
        pld_audio_smmu_map((*(qdf_dev)).dev, qdf_mem_paddr_from_dmaaddr(qdf_dev, (*(info)).shadow_wrptr_mem_paddr), (*(info)).shadow_wrptr_mem_paddr, (*(info)).shadow_wrptr_mem_size);
    }
    (*(info)).ce_info_len = (((3 as i32)) as u32);
    status = hif_get_direct_link_ce_srng_info(hif_ctx, (((&raw mut (ce_info))) as *mut hif_direct_link_ce_info), (((3 as i32)) as u8));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Direct Link CE srng info get failed\0".as_ptr()) as *const u8), ((b"dp_wfds_send_config_msg\0".as_ptr()) as *const u8));
        __qdf_mem_free(((info) as *mut core::ffi::c_void));
        return status;
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((3 as i32)))) { break '__kf_loop_1; }
            ((*((((&raw mut (*(info)).ce_info)) as *mut wlan_qmi_wfds_ce_info)).wrapping_offset((i) as isize))).ce_id = ((*((((&raw mut (ce_info))) as *mut hif_direct_link_ce_info)).wrapping_offset((i) as isize))).ce_id;
            ((*((((&raw mut (*(info)).ce_info)) as *mut wlan_qmi_wfds_ce_info)).wrapping_offset((i) as isize))).ce_dir = ((((*((((&raw mut (ce_info))) as *mut hif_direct_link_ce_info)).wrapping_offset((i) as isize))).pipe_dir) as u32);
            srng_info = (((&raw mut ((*((((&raw mut (ce_info))) as *mut hif_direct_link_ce_info)).wrapping_offset((i) as isize))).ring_info)) as *mut hif_ce_ring_info);
            (((*((((&raw mut (*(info)).ce_info)) as *mut wlan_qmi_wfds_ce_info)).wrapping_offset((i) as isize))).srng_info).ring_id = (*(srng_info)).ring_id;
            (((*((((&raw mut (*(info)).ce_info)) as *mut wlan_qmi_wfds_ce_info)).wrapping_offset((i) as isize))).srng_info).dir = (((*(srng_info)).ring_dir) as u32);
            (((*((((&raw mut (*(info)).ce_info)) as *mut wlan_qmi_wfds_ce_info)).wrapping_offset((i) as isize))).srng_info).num_entries = (*(srng_info)).num_entries;
            (((*((((&raw mut (*(info)).ce_info)) as *mut wlan_qmi_wfds_ce_info)).wrapping_offset((i) as isize))).srng_info).entry_size = (*(srng_info)).entry_size;
            (((*((((&raw mut (*(info)).ce_info)) as *mut wlan_qmi_wfds_ce_info)).wrapping_offset((i) as isize))).srng_info).ring_base_paddr = (*(srng_info)).ring_base_paddr;
            (((*((((&raw mut (*(info)).ce_info)) as *mut wlan_qmi_wfds_ce_info)).wrapping_offset((i) as isize))).srng_info).hp_paddr = (*(srng_info)).hp_paddr;
            (((*((((&raw mut (*(info)).ce_info)) as *mut wlan_qmi_wfds_ce_info)).wrapping_offset((i) as isize))).srng_info).tp_paddr = (*(srng_info)).tp_paddr;
            (*((((&raw mut ((*(dl_wfds)).iommu_cfg).direct_link_srng_ring_base_paddr)) as *mut u64)).wrapping_offset((i) as isize)) = (*(srng_info)).ring_base_paddr;
            (*((((&raw mut ((*(dl_wfds)).iommu_cfg).direct_link_srng_ring_map_size)) as *mut u16)).wrapping_offset((i) as isize)) = (((((((*(srng_info)).entry_size).wrapping_mul((*(srng_info)).num_entries))).wrapping_mul((((4 as i32)) as u32)))) as u16);
            if (!((*(dl_wfds)).is_audio_shared_iommu_group)) {
                pld_audio_smmu_map((*(qdf_dev)).dev, qdf_mem_paddr_from_dmaaddr(qdf_dev, (*(srng_info)).ring_base_paddr), (*(srng_info)).ring_base_paddr, (((*((((&raw mut ((*(dl_wfds)).iommu_cfg).direct_link_srng_ring_map_size)) as *mut u16)).wrapping_offset((i) as isize))) as u64));
            }
        }
    }
    refill_ring = (*((*(direct_link_ctx)).direct_link_refill_ring_hdl)).hal_srng;
    hal_get_srng_params(((hal_soc) as *mut hal_soc_handle), refill_ring, (((&raw mut (srng_params))) as *mut hal_srng_params));
    ((*(info)).rx_refill_ring).ring_id = (srng_params).ring_id;
    ((*(info)).rx_refill_ring).dir = (((if (((srng_params).ring_dir) == ((0 as u32))) { (0 as i32) } else { (1 as i32) })) as u32);
    ((*(info)).rx_refill_ring).num_entries = (srng_params).num_entries;
    ((*(info)).rx_refill_ring).entry_size = (srng_params).entry_size;
    ((*(info)).rx_refill_ring).ring_base_paddr = (srng_params).ring_base_paddr;
    ((*(dl_wfds)).iommu_cfg).direct_link_refill_ring_base_paddr = (srng_params).ring_base_paddr;
    ((*(dl_wfds)).iommu_cfg).direct_link_refill_ring_map_size = (((((((srng_params).entry_size).wrapping_mul((srng_params).num_entries))).wrapping_mul((((4 as i32)) as u32)))) as u16);
    if (!((*(dl_wfds)).is_audio_shared_iommu_group)) {
        pld_audio_smmu_map((*(qdf_dev)).dev, qdf_mem_paddr_from_dmaaddr(qdf_dev, (srng_params).ring_base_paddr), (srng_params).ring_base_paddr, ((((*(dl_wfds)).iommu_cfg).direct_link_refill_ring_map_size) as u64));
    }
    ((*(info)).rx_refill_ring).hp_paddr = hal_srng_get_hp_addr(hal_soc, refill_ring);
    ((*(info)).rx_refill_ring).tp_paddr = hal_srng_get_tp_addr(hal_soc, refill_ring);
    (*(info)).rx_pkt_tlv_len = (((*(dp_soc)).rx_pkt_tlv_size) as u32);
    (*(info)).rx_rbm = ((dp_rx_get_rx_bm_id(dp_soc)) as u32);
    (*(info)).pci_slot = ((pld_get_pci_slot((*(qdf_dev)).dev)) as u32);
    (*(info)).lpass_ep_id = (((*(direct_link_ctx)).lpass_ep_id) as u32);
    pld_get_fw_lpass_shared_mem((*(qdf_dev)).dev, (((&raw mut (fw_lpass_mem_iova))) as *mut u64), (((&raw mut (fw_lpass_mem_size))) as *mut u64));
    if (fw_lpass_mem_iova) != 0 {
        (*(dl_wfds)).fw_lpass_shared_mem_pa = fw_lpass_mem_iova;
        (*(dl_wfds)).fw_lpass_shared_mem_size = ((fw_lpass_mem_size) as u32);
        if (!((*(dl_wfds)).is_audio_shared_iommu_group)) {
            pld_audio_smmu_map((*(qdf_dev)).dev, qdf_mem_paddr_from_dmaaddr(qdf_dev, fw_lpass_mem_iova), fw_lpass_mem_iova, fw_lpass_mem_size);
        }
        (*(info)).fw_shared_wrmem_paddr_valid = (((1 as i32)) as u8);
        (*(info)).fw_shared_wrmem_paddr = fw_lpass_mem_iova;
        (*(info)).fw_shared_wrmem_size_valid = (((1 as i32)) as u8);
        (*(info)).fw_shared_wrmem_size = (((4 as i32)) as u32);
        (*(info)).fw_shared_rdmem_paddr_valid = (((1 as i32)) as u8);
        (*(info)).fw_shared_rdmem_paddr = ((fw_lpass_mem_iova).wrapping_add((((4 as i32)) as u64)));
        (*(info)).fw_shared_rdmem_size_valid = (((1 as i32)) as u8);
        (*(info)).fw_shared_rdmem_size = (((4 as i32)) as u32);
    } else {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get fw_lpass shared memory info\0".as_ptr()) as *const u8), ((b"dp_wfds_send_config_msg\0".as_ptr()) as *const u8));
    }
    (*(dl_wfds)).apss_lpass_shared_mem_size = (((4 as i32)) as u32);
    (*(dl_wfds)).apss_lpass_shared_mem_va = ((__qdf_mem_alloc_consistent(qdf_dev, (((*(qdf_dev)).dev) as *mut core::ffi::c_void), (((*(dl_wfds)).apss_lpass_shared_mem_size) as u64), (((&raw mut (*(dl_wfds)).apss_lpass_shared_mem_pa)) as *mut u64), ((b"dp_wfds_send_config_msg\0".as_ptr()) as *const u8), (((202 as i32)) as u32))) as *mut u32);
    if !((*(dl_wfds)).apss_lpass_shared_mem_va).is_null() {
        (*(info)).apss_shared_wrmem_paddr_valid = (((1 as i32)) as u8);
        (*(info)).apss_shared_wrmem_paddr = (*(dl_wfds)).apss_lpass_shared_mem_pa;
        (*(info)).apss_shared_wrmem_size_valid = (((1 as i32)) as u8);
        (*(info)).apss_shared_wrmem_size = (((4 as i32)) as u32);
        if (!((*(dl_wfds)).is_audio_shared_iommu_group)) {
            pld_audio_smmu_map((*(qdf_dev)).dev, qdf_mem_paddr_from_dmaaddr(qdf_dev, (*(info)).apss_shared_wrmem_paddr), (*(info)).apss_shared_wrmem_paddr, (((*(info)).apss_shared_wrmem_size) as u64));
        }
    } else {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to allocate apss_lpass shared memory\0".as_ptr()) as *const u8), ((b"dp_wfds_send_config_msg\0".as_ptr()) as *const u8));
    }
    if (((*(qdf_dev)).bus_type) == ((0 as i32))) {
        (*(info)).target_type_valid = (((1 as i32)) as u8);
        (*(info)).target_type = (0 as u32);
    } else {
        if (((*(qdf_dev)).bus_type) == ((6 as i32))) {
            (*(info)).target_type_valid = (((1 as i32)) as u8);
            (*(info)).target_type = (((1 as i32)) as u32);
        } else {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Direct link not supported for %d bus type\0".as_ptr()) as *const u8), ((b"dp_wfds_send_config_msg\0".as_ptr()) as *const u8), (*(qdf_dev)).bus_type);
        }
    }
    status = ((pld_get_direct_link_sid((*(qdf_dev)).dev, (((&raw mut (lpass_sid))) as *mut u16))) as u32);
    if (((0 as u32)) == (status)) {
        (*(info)).wfds_lpass_sid_valid = (((1 as i32)) as u8);
        (*(info)).wfds_lpass_sid = ((lpass_sid) as u32);
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Direct link LPASS SID value:%u\0".as_ptr()) as *const u8), ((b"dp_wfds_send_config_msg\0".as_ptr()) as *const u8), (*(info)).wfds_lpass_sid);
    } else {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get LPASS SID value\0".as_ptr()) as *const u8), ((b"dp_wfds_send_config_msg\0".as_ptr()) as *const u8));
    }
    status = wlan_qmi_wfds_send_config_msg((*(dp_ctx)).psoc, info);
    __qdf_mem_free(((info) as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Configuration message send failed %d\0".as_ptr()) as *const u8), ((b"dp_wfds_send_config_msg\0".as_ptr()) as *const u8), status);
        return status;
    }
    qdf_atomic_set((((&raw mut (*(dl_wfds)).wfds_state)) as *mut atomic_t), (2 as i32));
    return status;
}

// source line 260
unsafe extern "C" fn dp_wfds_req_mem_msg(mut dl_wfds: *mut dp_direct_link_wfds_context) -> u32 {
    let mut info: *mut wlan_qmi_wfds_mem_req_msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_qmi_wfds_mem_req_msg);
    let mut dp_soc: *mut dp_soc = ((wlan_psoc_get_dp_handle((*((*((*(dl_wfds)).direct_link_ctx)).dp_ctx)).psoc)) as *mut dp_soc);
    let mut hif_ctx: *mut hif_opaque_softc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_opaque_softc);
    let mut qdf_dev: *mut __qdf_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __qdf_device);
    let mut status: u32 = 0 as u32;
    let mut pages: *mut qdf_mem_multi_page_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mem_multi_page_t);
    let mut num_pages: u16 = 0 as u16;
    let mut i: u8 = 0 as u8;
    qdf_dev = (*((*((*(dl_wfds)).direct_link_ctx)).dp_ctx)).qdf_dev;
    if (((((((!(!(dl_wfds).is_null()))) || ((!(!(dp_soc).is_null()))))) || ((!(!((*(dp_soc)).hif_handle).is_null()))))) || ((!(!(qdf_dev).is_null())))) {
        return (((11 as i32)) as u32);
    }
    hif_ctx = (*(dp_soc)).hif_handle;
    info = ((__qdf_mem_malloc((16392u64), ((b"dp_wfds_req_mem_msg\0".as_ptr()) as *const u8), (((279 as i32)) as u32))) as *mut wlan_qmi_wfds_mem_req_msg);
    if (!(!(info).is_null())) {
        return (((2 as i32)) as u32);
    }
    (*(info)).mem_arena_page_info_len = (*(dl_wfds)).num_mem_arenas;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(dl_wfds)).num_mem_arenas))) { break '__kf_loop_1; }
            if ((((i) as i32)) == ((2 as i32))) {
                let mut dma_addr: *mut u64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
                let mut buf_size: u32 = 0 as u32;
                num_pages = hif_get_direct_link_ce_dest_srng_buffers(hif_ctx, (((&raw mut (dma_addr))) as *mut *mut u64), (((&raw mut (buf_size))) as *mut u32));
                ((*((((&raw mut (*(info)).mem_arena_page_info)) as *mut wlan_qmi_wfds_mem_arena_page_info)).wrapping_offset((i) as isize))).num_entries_per_page = (({ let __a: u64 = (4096 as u64); let __b: u64 = ((buf_size) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u16);
                ((*((((&raw mut (*(info)).mem_arena_page_info)) as *mut wlan_qmi_wfds_mem_arena_page_info)).wrapping_offset((i) as isize))).page_dma_addr_len = ((num_pages) as u32);
                '__kf_loop_2: while ({ let __old = num_pages; let __nv = (__old).wrapping_sub(1); num_pages = __nv; __old }) != 0 {
                    (*((((&raw mut ((*((((&raw mut (*(info)).mem_arena_page_info)) as *mut wlan_qmi_wfds_mem_arena_page_info)).wrapping_offset((i) as isize))).page_dma_addr)) as *mut u64)).wrapping_offset((num_pages) as isize)) = (*(dma_addr).wrapping_offset((num_pages) as isize));
                    if (!((*(dl_wfds)).is_audio_shared_iommu_group)) {
                        pld_audio_smmu_map((*(qdf_dev)).dev, qdf_mem_paddr_from_dmaaddr(qdf_dev, (*(dma_addr).wrapping_offset((num_pages) as isize))), (*(dma_addr).wrapping_offset((num_pages) as isize)), ((buf_size) as u64));
                    }
                }
                __qdf_mem_free(((dma_addr) as *mut core::ffi::c_void));
                continue '__kf_loop_1;
            }
            num_pages = ((*((*(dl_wfds)).mem_arena_pages).wrapping_offset((i) as isize))).num_pages;
            pages = (((((*(dl_wfds)).mem_arena_pages).wrapping_offset((i) as isize))) as *mut qdf_mem_multi_page_t);
            ((*((((&raw mut (*(info)).mem_arena_page_info)) as *mut wlan_qmi_wfds_mem_arena_page_info)).wrapping_offset((i) as isize))).num_entries_per_page = ((*((*(dl_wfds)).mem_arena_pages).wrapping_offset((i) as isize))).num_element_per_page;
            ((*((((&raw mut (*(info)).mem_arena_page_info)) as *mut wlan_qmi_wfds_mem_arena_page_info)).wrapping_offset((i) as isize))).page_dma_addr_len = ((num_pages) as u32);
            '__kf_loop_3: while ({ let __old = num_pages; let __nv = (__old).wrapping_sub(1); num_pages = __nv; __old }) != 0 {
                (*((((&raw mut ((*((((&raw mut (*(info)).mem_arena_page_info)) as *mut wlan_qmi_wfds_mem_arena_page_info)).wrapping_offset((i) as isize))).page_dma_addr)) as *mut u64)).wrapping_offset((num_pages) as isize)) = ((*((*(pages)).dma_pages).wrapping_offset((num_pages) as isize))).page_p_addr;
                if (!((*(dl_wfds)).is_audio_shared_iommu_group)) {
                    pld_audio_smmu_map((*(qdf_dev)).dev, qdf_mem_paddr_from_dmaaddr(qdf_dev, ((*((*(pages)).dma_pages).wrapping_offset((num_pages) as isize))).page_p_addr), ((*((*(pages)).dma_pages).wrapping_offset((num_pages) as isize))).page_p_addr, (*(pages)).page_size);
                }
            }
        }
    }
    status = wlan_qmi_wfds_send_req_mem_msg((*((*((*(dl_wfds)).direct_link_ctx)).dp_ctx)).psoc, info);
    __qdf_mem_free(((info) as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Memory request message send failed %d\0".as_ptr()) as *const u8), ((b"dp_wfds_req_mem_msg\0".as_ptr()) as *const u8), status);
        return status;
    }
    qdf_atomic_set((((&raw mut (*(dl_wfds)).wfds_state)) as *mut atomic_t), (3 as i32));
    return status;
}

// source line 356
unsafe extern "C" fn dp_wfds_ipcc_map_n_cfg_msg(mut dlink_wfds: *mut dp_direct_link_wfds_context) -> u32 {
    let mut info: wlan_qmi_wfds_ipcc_map_n_cfg_req_msg = { let mut __init: wlan_qmi_wfds_ipcc_map_n_cfg_req_msg = core::mem::zeroed();
__init.status = (0 as u32);
__init };
    let mut status: u32 = 0 as u32;
    (info).status = (0 as u32);
    status = wlan_qmi_wfds_ipcc_map_n_cfg_msg((*((*((*(dlink_wfds)).direct_link_ctx)).dp_ctx)).psoc, (((&raw mut (info))) as *mut wlan_qmi_wfds_ipcc_map_n_cfg_req_msg));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: IPCC map n cfg message send failed %d\0".as_ptr()) as *const u8), ((b"dp_wfds_ipcc_map_n_cfg_msg\0".as_ptr()) as *const u8), status);
        return status;
    }
    qdf_atomic_set((((&raw mut (*(dlink_wfds)).wfds_state)) as *mut atomic_t), (4 as i32));
    return status;
}

// source line 383
unsafe extern "C" fn dp_wfds_work(mut arg: *mut core::ffi::c_void) {
    let mut dl_wfds: *mut dp_direct_link_wfds_context = ((arg) as *mut dp_direct_link_wfds_context);
    let mut wfds_evt: *mut dp_wfds_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_wfds_event);
    __qdf_trace_noop((((69 as i32)) as u32), ((b"entry\0".as_ptr()) as *const u8));
    qdf_spinlock_acquire((((&raw mut (*(dl_wfds)).wfds_event_list_lock)) as *mut qdf_spinlock));
    '__kf_loop_1: while !({ let __v: *mut dp_wfds_event = { let mut head__: *mut list_head = (((&raw mut (*((((&raw mut (*(dl_wfds)).wfds_event_list)) as *mut qdf_list_s))).anchor)) as *mut list_head);
let mut pos__: *mut list_head = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(head__)).next)) as *mut *mut list_head)) as *const *mut list_head)) as *const *mut list_head) };
(if ((pos__) != (head__)) { { {
}
(((((((pos__) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_wfds_event) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_wfds_event) }) }; wfds_evt = __v; __v }).is_null() {
        qdf_list_remove_node((((&raw mut (*(dl_wfds)).wfds_event_list)) as *mut qdf_list_s), (((&raw mut (*(wfds_evt)).list_node)) as *mut list_head));
        qdf_spinlock_release((((&raw mut (*(dl_wfds)).wfds_event_list_lock)) as *mut qdf_spinlock));
        match (((*(wfds_evt)).wfds_evt_type) as i128) {
            0 => '__kf_sw_2: {
                dp_wfds_send_config_msg(dl_wfds);
                break '__kf_sw_2;
            },
            1 => '__kf_sw_2: {
                dp_wfds_req_mem_msg(dl_wfds);
                break '__kf_sw_2;
            },
            2 => '__kf_sw_2: {
                dp_wfds_ipcc_map_n_cfg_msg(dl_wfds);
                break '__kf_sw_2;
            },
            _ => '__kf_sw_2: {
                break '__kf_sw_2;
            },
        }
        __qdf_mem_free(((wfds_evt) as *mut core::ffi::c_void));
        qdf_spinlock_acquire((((&raw mut (*(dl_wfds)).wfds_event_list_lock)) as *mut qdf_spinlock));
    }
    qdf_spinlock_release((((&raw mut (*(dl_wfds)).wfds_event_list_lock)) as *mut qdf_spinlock));
    __qdf_trace_noop((((69 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
}

// source line 431
unsafe extern "C" fn dp_wfds_event_post(mut dl_wfds: *mut dp_direct_link_wfds_context, mut wfds_evt_type: u32, mut data: *mut core::ffi::c_void) -> u32 {
    let mut wfds_evt: *mut dp_wfds_event = ((__qdf_mem_malloc((32u64), ((b"dp_wfds_event_post\0".as_ptr()) as *const u8), (((436 as i32)) as u32))) as *mut dp_wfds_event);
    if (!(!(wfds_evt).is_null())) {
        return (((2 as i32)) as u32);
    }
    (*(wfds_evt)).wfds_evt_type = wfds_evt_type;
    (*(wfds_evt)).data = data;
    qdf_spinlock_acquire((((&raw mut (*(dl_wfds)).wfds_event_list_lock)) as *mut qdf_spinlock));
    qdf_list_insert_back((((&raw mut (*(dl_wfds)).wfds_event_list)) as *mut qdf_list_s), (((&raw mut (*(wfds_evt)).list_node)) as *mut list_head));
    qdf_spinlock_release((((&raw mut (*(dl_wfds)).wfds_event_list_lock)) as *mut qdf_spinlock));
    qdf_queue_work((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (*(dl_wfds)).wfds_wq, (((&raw mut (*(dl_wfds)).wfds_work)) as *mut __qdf_work_t));
    return (0 as u32);
}

// source line 462
unsafe extern "C" fn dp_wfds_get_desc_type_from_mem_arena(mut mem_arena: u32) -> u32 {
    match ((mem_arena) as i128) {
        0 => '__kf_sw_1: {
            return (((14 as i32)) as u32);
        },
        1 => '__kf_sw_1: {
            return (((13 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            __qdf_trace_noop((((69 as i32)) as u32), ((b"No desc type for mem arena %d\0".as_ptr()) as *const u8), mem_arena);
            return (((16 as i32)) as u32);
        },
    }
    0 as u32
}

// source line 486
unsafe extern "C" fn dp_wfds_alloc_mem_arena(mut dl_wfds: *mut dp_direct_link_wfds_context, mut mem_arena: u32, mut entry_size: u16, mut num_entries: u16) {
    let mut qdf_ctx: *mut __qdf_device = (*((*((*(dl_wfds)).direct_link_ctx)).dp_ctx)).qdf_dev;
    let mut desc_type: u32 = dp_wfds_get_desc_type_from_mem_arena(mem_arena);
    if ((desc_type) != ((((16 as i32)) as u32))) {
        dp_prealloc_get_multi_pages(desc_type, ((entry_size) as u64), num_entries, (((((*(dl_wfds)).mem_arena_pages).wrapping_offset((mem_arena) as isize))) as *mut qdf_mem_multi_page_t), ((0 as i32)) != 0);
    }
    if (!((((*((*(dl_wfds)).mem_arena_pages).wrapping_offset((mem_arena) as isize))).num_pages) != 0)) {
        qdf_mem_multi_pages_alloc(qdf_ctx, (((((*(dl_wfds)).mem_arena_pages).wrapping_offset((mem_arena) as isize))) as *mut qdf_mem_multi_page_t), ((entry_size) as u64), ((num_entries) as u32), (0 as u64), ((0 as i32)) != 0);
    }
}

// source line 515
unsafe extern "C" fn dp_wfds_free_mem_arena(mut dl_wfds: *mut dp_direct_link_wfds_context, mut mem_arena: u32) {
    let mut qdf_ctx: *mut __qdf_device = (*((*((*(dl_wfds)).direct_link_ctx)).dp_ctx)).qdf_dev;
    let mut desc_type: u32 = 0 as u32;
    if (((*((*(dl_wfds)).mem_arena_pages).wrapping_offset((mem_arena) as isize))).is_mem_prealloc) != 0 {
        desc_type = dp_wfds_get_desc_type_from_mem_arena(mem_arena);
        dp_prealloc_put_multi_pages(desc_type, (((((*(dl_wfds)).mem_arena_pages).wrapping_offset((mem_arena) as isize))) as *mut qdf_mem_multi_page_t));
    } else {
        qdf_mem_multi_pages_free(qdf_ctx, (((((*(dl_wfds)).mem_arena_pages).wrapping_offset((mem_arena) as isize))) as *mut qdf_mem_multi_page_t), (0 as u64), ((0 as i32)) != 0);
    }
}

// source line 557
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_wfds_handle_request_mem_ind(mut mem_msg: *mut wlan_qmi_wfds_mem_ind_msg) {
    let mut dl_wfds: *mut dp_direct_link_wfds_context = gp_dl_wfds_ctx;
    let mut i: u8 = 0 as u8;
    if (!(!(dl_wfds).is_null())) {
        return;
    }
    __qdf_trace_noop((((69 as i32)) as u32), ((b"Received request mem indication from QMI server\0".as_ptr()) as *const u8));
    (*(dl_wfds)).num_mem_arenas = (*(mem_msg)).mem_arena_info_len;
    (*(dl_wfds)).mem_arena_pages = ((__qdf_mem_malloc((((40u64)).wrapping_mul((((*(mem_msg)).mem_arena_info_len) as u64))), ((b"dp_wfds_handle_request_mem_ind\0".as_ptr()) as *const u8), (((570 as i32)) as u32))) as *mut qdf_mem_multi_page_t);
    if (!(!((*(dl_wfds)).mem_arena_pages).is_null())) {
        return;
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(dl_wfds)).num_mem_arenas))) { break '__kf_loop_1; }
            if ((((i) as i32)) == ((2 as i32))) {
                continue '__kf_loop_1;
            }
            dp_wfds_alloc_mem_arena(dl_wfds, ((i) as u32), ((*((((&raw mut (*(mem_msg)).mem_arena_info)) as *mut wlan_qmi_wfds_mem_arena_info)).wrapping_offset((i) as isize))).entry_size, ((*((((&raw mut (*(mem_msg)).mem_arena_info)) as *mut wlan_qmi_wfds_mem_arena_info)).wrapping_offset((i) as isize))).num_entries);
            if (!((((*((*(dl_wfds)).mem_arena_pages).wrapping_offset((i) as isize))).num_pages) != 0)) {
                '__kf_loop_2: while (((((({ let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __nv }) as i32)) >= ((0 as i32)))) && ((((((*((*(dl_wfds)).mem_arena_pages).wrapping_offset((i) as isize))).num_pages) as i32)) != 0)) {
                    dp_wfds_free_mem_arena(dl_wfds, ((i) as u32));
                }
                __qdf_mem_free((((*(dl_wfds)).mem_arena_pages) as *mut core::ffi::c_void));
                (*(dl_wfds)).mem_arena_pages = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mem_multi_page_t);
                (*(dl_wfds)).num_mem_arenas = (0 as u32);
                return;
            }
        }
    }
    dp_wfds_event_post(dl_wfds, (((1 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 599
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_wfds_handle_ipcc_map_n_cfg_ind(mut ipcc_msg: *mut wlan_qmi_wfds_ipcc_map_n_cfg_ind_msg) {
    let mut dl_wfds: *mut dp_direct_link_wfds_context = gp_dl_wfds_ctx;
    let mut qdf_ctx: *mut __qdf_device = (*((*((*(dl_wfds)).direct_link_ctx)).dp_ctx)).qdf_dev;
    let mut dp_soc: *mut dp_soc = ((wlan_psoc_get_dp_handle((*((*((*(dl_wfds)).direct_link_ctx)).dp_ctx)).psoc)) as *mut dp_soc);
    let mut hif_ctx: *mut hif_opaque_softc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_opaque_softc);
    let mut i: u8 = 0 as u8;
    if (((((((!(!(dl_wfds).is_null()))) || ((!(!(qdf_ctx).is_null()))))) || ((!(!(dp_soc).is_null()))))) || ((!(!((*(dp_soc)).hif_handle).is_null())))) {
        return;
    }
    hif_ctx = (*(dp_soc)).hif_handle;
    __qdf_trace_noop((((69 as i32)) as u32), ((b"Received IPCC map n cfg indication from QMI server\0".as_ptr()) as *const u8));
    pld_smmu_map((*(qdf_ctx)).dev, ((*((((&raw mut (*(ipcc_msg)).ipcc_ce_info)) as *mut wlan_qmi_wfds_ipcc_info)).wrapping_offset(((0 as i32)) as isize))).ipcc_trig_addr, (((&raw mut (*(dl_wfds)).ipcc_dma_addr)) as *mut u32), (4u64));
    (*(dl_wfds)).ipcc_ce_id_len = (((*(ipcc_msg)).ipcc_ce_info_len) as u8);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(ipcc_msg)).ipcc_ce_info_len))) { break '__kf_loop_1; }
            (*((((&raw mut (*(dl_wfds)).ipcc_ce_id)) as *mut u8)).wrapping_offset((i) as isize)) = ((*((((&raw mut (*(ipcc_msg)).ipcc_ce_info)) as *mut wlan_qmi_wfds_ipcc_info)).wrapping_offset((i) as isize))).ce_id;
            hif_set_irq_config_by_ceid(hif_ctx, ((*((((&raw mut (*(ipcc_msg)).ipcc_ce_info)) as *mut wlan_qmi_wfds_ipcc_info)).wrapping_offset((i) as isize))).ce_id, (((*(dl_wfds)).ipcc_dma_addr) as u64), ((*((((&raw mut (*(ipcc_msg)).ipcc_ce_info)) as *mut wlan_qmi_wfds_ipcc_info)).wrapping_offset((i) as isize))).ipcc_trig_data);
        }
    }
    dp_wfds_event_post(dl_wfds, (((2 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 635
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_wfds_new_server() -> u32 {
    let mut dl_wfds: *mut dp_direct_link_wfds_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_direct_link_wfds_context);
    let mut htc_handle: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut dp_ctx: *mut wlan_dp_psoc_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_psoc_context);
    let mut status: u32 = 0 as u32;
    '__lbl_lpass_ssr_notifier_failed: {
        '__lbl_wfds_event_post_failed: {
            dl_wfds = gp_dl_wfds_ctx;
            htc_handle = __cds_get_context((((62 as i32)) as u32), ((b"dp_wfds_new_server\0".as_ptr()) as *const u8));
            if (((!(!(dl_wfds).is_null()))) || ((!(!(htc_handle).is_null())))) {
                return (((4 as i32)) as u32);
            }
            dp_ctx = (*((*(dl_wfds)).direct_link_ctx)).dp_ctx;
            if (!(pld_audio_is_direct_link_supported((*((*(dp_ctx)).qdf_dev)).dev))) {
                qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Audio Direct link cap not supported\0".as_ptr()) as *const u8), ((b"dp_wfds_new_server\0".as_ptr()) as *const u8));
                return (((11 as i32)) as u32);
            }
            qdf_atomic_set((((&raw mut (*(dl_wfds)).wfds_state)) as *mut atomic_t), (1 as i32));
            htc_vote_link_up(((htc_handle) as *mut opaque_htc_handle), (((6 as i32)) as u32));
            __qdf_trace_noop((((69 as i32)) as u32), ((b"Connected to WFDS QMI service, state: 0x%x\0".as_ptr()) as *const u8), qdf_atomic_read((((&raw mut (*(dl_wfds)).wfds_state)) as *mut atomic_t)));
            dp_rx_handle_buf_pool_audio_smmu_mapping(((wlan_psoc_get_dp_handle((*(dp_ctx)).psoc)) as *mut dp_soc), wlan_objmgr_pdev_get_pdev_id((*(dp_ctx)).pdev), ((1 as i32)) != 0);
            if (((*(dp_ctx)).dp_ops).dp_register_lpass_ssr_notifier).is_some() {
                status = ((((*(dp_ctx)).dp_ops).dp_register_lpass_ssr_notifier).unwrap_unchecked())((*(dp_ctx)).psoc);
                if (((0 as u32)) != (status)) {
                    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP LPASS SSR notifier registration failed %d\0".as_ptr()) as *const u8), ((b"dp_wfds_new_server\0".as_ptr()) as *const u8), status);
                    break '__lbl_lpass_ssr_notifier_failed;
                }
            }
            status = dp_wfds_event_post(dl_wfds, (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP WFDS event post failed %d\0".as_ptr()) as *const u8), ((b"dp_wfds_new_server\0".as_ptr()) as *const u8), status);
                break '__lbl_wfds_event_post_failed;
            }
            return status;
        } // label: wfds_event_post_failed
        if (((*(dp_ctx)).dp_ops).dp_unregister_lpass_ssr_notifier).is_some() {
            ((((*(dp_ctx)).dp_ops).dp_unregister_lpass_ssr_notifier).unwrap_unchecked())((*(dp_ctx)).psoc);
        }
    } // label: lpass_ssr_notifier_failed
    htc_vote_link_down(((htc_handle) as *mut opaque_htc_handle), (((6 as i32)) as u32));
    qdf_atomic_set((((&raw mut (*(dl_wfds)).wfds_state)) as *mut atomic_t), (0 as i32));
    return status;
    0 as u32
}

// source line 690
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_wfds_del_server() {
    let mut dl_wfds: *mut dp_direct_link_wfds_context = gp_dl_wfds_ctx;
    let mut dp_ctx: *mut wlan_dp_psoc_context = (*((*(dl_wfds)).direct_link_ctx)).dp_ctx;
    let mut qdf_ctx: *mut __qdf_device = (*(dp_ctx)).qdf_dev;
    let mut htc_handle: *mut core::ffi::c_void = __cds_get_context((((62 as i32)) as u32), ((b"dp_wfds_del_server\0".as_ptr()) as *const u8));
    let mut hif_ctx: *mut core::ffi::c_void = __cds_get_context((((61 as i32)) as u32), ((b"dp_wfds_del_server\0".as_ptr()) as *const u8));
    let mut dl_wfds_state: u32 = 0 as u32;
    let mut i: u8 = 0 as u8;
    let mut page_idx: u16 = 0 as u16;
    if (((((((!(!(dl_wfds).is_null()))) || ((!(!(qdf_ctx).is_null()))))) || ((!(!(hif_ctx).is_null()))))) || ((!(!(htc_handle).is_null())))) {
        return;
    }
    __qdf_trace_noop((((69 as i32)) as u32), ((b"WFDS QMI server exiting\0".as_ptr()) as *const u8));
    dl_wfds_state = ((qdf_atomic_read((((&raw mut (*(dl_wfds)).wfds_state)) as *mut atomic_t))) as u32);
    qdf_atomic_set((((&raw mut (*(dl_wfds)).wfds_state)) as *mut atomic_t), (0 as i32));
    if ((((dl_wfds_state) >= ((((4 as i32)) as u32)))) && (((*(dl_wfds)).ipcc_dma_addr) != 0)) {
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((((*(dl_wfds)).ipcc_ce_id_len) as i32)))) { break '__kf_loop_1; }
                hif_set_irq_config_by_ceid(((hif_ctx) as *mut hif_opaque_softc), (*((((&raw mut (*(dl_wfds)).ipcc_ce_id)) as *mut u8)).wrapping_offset((i) as isize)), (0 as u64), (0 as u32));
            }
        }
        pld_smmu_unmap((*(qdf_ctx)).dev, (*(dl_wfds)).ipcc_dma_addr, (4u64));
    }
    if ((dl_wfds_state) >= ((((3 as i32)) as u32))) {
        let mut dma_addr: *mut u64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
        let mut num_pages: u16 = 0 as u16;
        let mut buf_size: u32 = 0 as u32;
        {
            i = (0 as u8);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(dl_wfds)).num_mem_arenas))) { break '__kf_loop_2; }
                let mut mp_info: *mut qdf_mem_multi_page_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mem_multi_page_t);
                if (!((((*((*(dl_wfds)).mem_arena_pages).wrapping_offset((i) as isize))).num_pages) != 0)) {
                    continue '__kf_loop_2;
                }
                mp_info = (((((*(dl_wfds)).mem_arena_pages).wrapping_offset((i) as isize))) as *mut qdf_mem_multi_page_t);
                {
                    page_idx = (0 as u16);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = page_idx; let __nv = (__old).wrapping_add(1); page_idx = __nv; __old }; }
                        if !(((((page_idx) as i32)) < ((((*(mp_info)).num_pages) as i32)))) { break '__kf_loop_3; }
                        if (!((*(dl_wfds)).is_audio_shared_iommu_group)) {
                            pld_audio_smmu_unmap((*(qdf_ctx)).dev, ((*((*(mp_info)).dma_pages).wrapping_offset((page_idx) as isize))).page_p_addr, (*(mp_info)).page_size);
                        }
                    }
                }
                dp_wfds_free_mem_arena(dl_wfds, ((i) as u32));
            }
        }
        __qdf_mem_free((((*(dl_wfds)).mem_arena_pages) as *mut core::ffi::c_void));
        (*(dl_wfds)).mem_arena_pages = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mem_multi_page_t);
        (*(dl_wfds)).num_mem_arenas = (0 as u32);
        num_pages = hif_get_direct_link_ce_dest_srng_buffers(((hif_ctx) as *mut hif_opaque_softc), (((&raw mut (dma_addr))) as *mut *mut u64), (((&raw mut (buf_size))) as *mut u32));
        if (!((*(dl_wfds)).is_audio_shared_iommu_group)) {
            '__kf_loop_4: while ({ let __old = num_pages; let __nv = (__old).wrapping_sub(1); num_pages = __nv; __old }) != 0 {
                pld_audio_smmu_unmap((*(qdf_ctx)).dev, (*(dma_addr).wrapping_offset((num_pages) as isize)), ((buf_size) as u64));
            }
        }
        __qdf_mem_free(((dma_addr) as *mut core::ffi::c_void));
    }
    if ((dl_wfds_state) >= ((((2 as i32)) as u32))) {
        if (!((*(dl_wfds)).is_audio_shared_iommu_group)) {
            pld_audio_smmu_unmap((*(qdf_ctx)).dev, ((*(dl_wfds)).iommu_cfg).shadow_rdptr_paddr, ((((*(dl_wfds)).iommu_cfg).shadow_rdptr_map_size) as u64));
            pld_audio_smmu_unmap((*(qdf_ctx)).dev, ((*(dl_wfds)).iommu_cfg).shadow_wrptr_paddr, ((((*(dl_wfds)).iommu_cfg).shadow_wrptr_map_size) as u64));
            {
                i = (0 as u8);
                let mut __kf_first_5: bool = true;
                '__kf_loop_5: loop {
                    if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i32)) < ((3 as i32)))) { break '__kf_loop_5; }
                    pld_audio_smmu_unmap((*(qdf_ctx)).dev, (*((((&raw mut ((*(dl_wfds)).iommu_cfg).direct_link_srng_ring_base_paddr)) as *mut u64)).wrapping_offset((i) as isize)), (((*((((&raw mut ((*(dl_wfds)).iommu_cfg).direct_link_srng_ring_map_size)) as *mut u16)).wrapping_offset((i) as isize))) as u64));
                }
            }
            pld_audio_smmu_unmap((*(qdf_ctx)).dev, ((*(dl_wfds)).iommu_cfg).direct_link_refill_ring_base_paddr, ((((*(dl_wfds)).iommu_cfg).direct_link_refill_ring_map_size) as u64));
            if ((*(dl_wfds)).fw_lpass_shared_mem_pa) != 0 {
                pld_audio_smmu_unmap((*(qdf_ctx)).dev, (*(dl_wfds)).fw_lpass_shared_mem_pa, (((*(dl_wfds)).fw_lpass_shared_mem_size) as u64));
            }
            if ((*(dl_wfds)).apss_lpass_shared_mem_pa) != 0 {
                pld_audio_smmu_unmap((*(qdf_ctx)).dev, (*(dl_wfds)).apss_lpass_shared_mem_pa, (((*(dl_wfds)).apss_lpass_shared_mem_size) as u64));
            }
        }
        if !((*(dl_wfds)).apss_lpass_shared_mem_va).is_null() {
            __qdf_mem_free_consistent(qdf_ctx, (((*(qdf_ctx)).dev) as *mut core::ffi::c_void), (((*(dl_wfds)).apss_lpass_shared_mem_size) as u64), (((*(dl_wfds)).apss_lpass_shared_mem_va) as *mut core::ffi::c_void), (*(dl_wfds)).apss_lpass_shared_mem_pa, (0 as u64));
        }
    }
    if (((*(dp_ctx)).dp_ops).dp_unregister_lpass_ssr_notifier).is_some() {
        ((((*(dp_ctx)).dp_ops).dp_unregister_lpass_ssr_notifier).unwrap_unchecked())((*(dp_ctx)).psoc);
    }
    dp_rx_handle_buf_pool_audio_smmu_mapping(((wlan_psoc_get_dp_handle((*(dp_ctx)).psoc)) as *mut dp_soc), wlan_objmgr_pdev_get_pdev_id((*(dp_ctx)).pdev), ((0 as i32)) != 0);
    htc_vote_link_down(((htc_handle) as *mut opaque_htc_handle), (((6 as i32)) as u32));
}

// source line 808
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_wfds_init(mut dp_direct_link_ctx: *mut dp_direct_link_context) -> u32 {
    let mut dl_wfds: *mut dp_direct_link_wfds_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_direct_link_wfds_context);
    let mut status: u32 = 0 as u32;
    let mut qdf_dev: *mut __qdf_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __qdf_device);
    '__lbl_out: {
        '__lbl_wfds_work_create_fail: {
            '__lbl_wfds_wq_alloc_fail: {
                '__lbl_qmi_wfds_init_fail: {
                    qdf_dev = (*((*(dp_direct_link_ctx)).dp_ctx)).qdf_dev;
                    dl_wfds = ((__qdf_mem_malloc((248u64), ((b"dp_wfds_init\0".as_ptr()) as *const u8), (((814 as i32)) as u32))) as *mut dp_direct_link_wfds_context);
                    if (!(!(dl_wfds).is_null())) {
                        status = (((2 as i32)) as u32);
                        break '__lbl_out;
                    }
                    qdf_spinlock_create((((&raw mut (*(dl_wfds)).wfds_event_list_lock)) as *mut qdf_spinlock), ((b"dp_wfds_init\0".as_ptr()) as *const u8), (820 as i32));
                    qdf_list_create((((&raw mut (*(dl_wfds)).wfds_event_list)) as *mut qdf_list_s), (0 as u32));
                    status = qdf_create_work((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((&raw mut (*(dl_wfds)).wfds_work)) as *mut __qdf_work_t), Some(dp_wfds_work), ((dl_wfds) as *mut core::ffi::c_void));
                    if ((status) != ((0 as u32))) {
                        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP QMI work create failed\0".as_ptr()) as *const u8), ((b"dp_wfds_init\0".as_ptr()) as *const u8));
                        break '__lbl_wfds_work_create_fail;
                    }
                    (*(dl_wfds)).wfds_wq = qdf_alloc_unbound_workqueue(((b"dp_wfds_wq\0".as_ptr()) as *mut u8));
                    if (!(!((*(dl_wfds)).wfds_wq).is_null())) {
                        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP QMI workqueue allocate failed\0".as_ptr()) as *const u8), ((b"dp_wfds_init\0".as_ptr()) as *const u8));
                        break '__lbl_wfds_wq_alloc_fail;
                    }
                    qdf_atomic_set((((&raw mut (*(dl_wfds)).wfds_state)) as *mut atomic_t), (0 as i32));
                    status = wlan_qmi_wfds_init((*((*(dp_direct_link_ctx)).dp_ctx)).psoc);
                    if (((0 as u32)) != (status)) {
                        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: WFDS QMI initialization failed %d\0".as_ptr()) as *const u8), ((b"dp_wfds_init\0".as_ptr()) as *const u8), status);
                        break '__lbl_qmi_wfds_init_fail;
                    }
                    (*(dp_direct_link_ctx)).dl_wfds = dl_wfds;
                    (*(dl_wfds)).direct_link_ctx = dp_direct_link_ctx;
                    gp_dl_wfds_ctx = dl_wfds;
                    (*(dl_wfds)).is_audio_shared_iommu_group = pld_is_audio_shared_iommu_group((*(qdf_dev)).dev);
                    __qdf_trace_noop((((69 as i32)) as u32), ((b"WFDS QMI init successful\0".as_ptr()) as *const u8));
                    return status;
                } // label: qmi_wfds_init_fail
                qdf_flush_workqueue((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (*(dl_wfds)).wfds_wq);
                qdf_destroy_workqueue((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (*(dl_wfds)).wfds_wq);
            } // label: wfds_wq_alloc_fail
            qdf_flush_work((((&raw mut (*(dl_wfds)).wfds_work)) as *mut __qdf_work_t));
            qdf_destroy_work((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((&raw mut (*(dl_wfds)).wfds_work)) as *mut __qdf_work_t));
        } // label: wfds_work_create_fail
        qdf_spinlock_destroy((((&raw mut (*(dl_wfds)).wfds_event_list_lock)) as *mut qdf_spinlock));
        qdf_list_destroy((((&raw mut (*(dl_wfds)).wfds_event_list)) as *mut qdf_list_s));
        __qdf_mem_free(((dl_wfds) as *mut core::ffi::c_void));
    } // label: out
    return status;
    0 as u32
}

// source line 871
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_wfds_deinit(mut dp_direct_link_ctx: *mut dp_direct_link_context, mut is_ssr: bool) {
    let mut dl_wfds: *mut dp_direct_link_wfds_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_direct_link_wfds_context);
    if (!(!(dp_direct_link_ctx).is_null())) {
        return;
    }
    dl_wfds = (*(dp_direct_link_ctx)).dl_wfds;
    __qdf_trace_noop((((69 as i32)) as u32), ((b"WFDS QMI deinit\0".as_ptr()) as *const u8));
    if ((qdf_atomic_read((((&raw mut (*(dl_wfds)).wfds_state)) as *mut atomic_t))) != ((0 as i32))) {
        wlan_qmi_wfds_send_misc_req_msg((*((*(dp_direct_link_ctx)).dp_ctx)).psoc, is_ssr);
    }
    wlan_qmi_wfds_deinit((*((*(dp_direct_link_ctx)).dp_ctx)).psoc);
    qdf_flush_work((((&raw mut (*(dl_wfds)).wfds_work)) as *mut __qdf_work_t));
    qdf_destroy_work((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((&raw mut (*(dl_wfds)).wfds_work)) as *mut __qdf_work_t));
    qdf_flush_workqueue((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (*(dl_wfds)).wfds_wq);
    qdf_destroy_workqueue((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (*(dl_wfds)).wfds_wq);
    qdf_spinlock_destroy((((&raw mut (*(dl_wfds)).wfds_event_list_lock)) as *mut qdf_spinlock));
    qdf_list_destroy((((&raw mut (*(dl_wfds)).wfds_event_list)) as *mut qdf_list_s));
    gp_dl_wfds_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_direct_link_wfds_context);
    __qdf_mem_free(((dl_wfds) as *mut core::ffi::c_void));
}

