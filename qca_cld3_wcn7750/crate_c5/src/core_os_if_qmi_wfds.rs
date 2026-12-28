// ===========================================================================
// LAYER 1: Module Core Logic — os_if_qmi_wfds
// Source: qcom/opensource/wlan/qcacld-3.0/os_if/qmi/src/os_if_qmi_wfds.c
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
    pub static mut qmi_wfds: qmi_handle = unsafe { core::mem::zeroed() };
    pub static mut qmi_wfds_msg_handler: [qmi_msg_handler; 2] = unsafe { { let mut __init: [qmi_msg_handler; 2] = core::mem::zeroed();
__init[0].r#type = (((4 as i32)) as u32);
__init[0].msg_id = (((2 as i32)) as u32);
__init[0].ei = (((((&raw mut (wfds_mem_ind_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info);
__init[0].decoded_size = (36u64);
__init[0].r#fn = Some(os_if_qmi_wfds_request_mem_ind_cb);
__init[1].r#type = (((4 as i32)) as u32);
__init[1].msg_id = (((3 as i32)) as u32);
__init[1].ei = (((((&raw mut (wfds_ipcc_map_n_cfg_ind_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info);
__init[1].decoded_size = (80u64);
__init[1].r#fn = Some(os_if_wfds_ipcc_map_n_cfg_ind_cb);
__init } };
    pub static mut qmi_wfds_ops: qmi_ops = unsafe { { let mut __init: qmi_ops = core::mem::zeroed();
__init.new_server = Some(os_if_qmi_wfds_new_server);
__init.del_server = Some(os_if_qmi_wfds_del_server);
__init } };
}
use __globals::qmi_wfds;
use __globals::qmi_wfds_msg_handler;
use __globals::qmi_wfds_ops;

// source line 33
unsafe extern "C" fn os_if_ce_dir_qmi_to_wfds_type(mut ce_dir: u32) -> i32 {
    match ((ce_dir) as i128) {
        0 => '__kf_sw_1: {
            return (0 as i32);
        },
        1 => '__kf_sw_1: {
            return (1 as i32);
        },
        2 => '__kf_sw_1: {
            return (2 as i32);
        },
        _ => '__kf_sw_1: {
            return (2147483647 as i32);
        },
    }
    0 as i32
}

// source line 55
unsafe extern "C" fn os_if_srng_dir_qmi_to_wfds_type(mut srng_dir: u32) -> i32 {
    match ((srng_dir) as i128) {
        0 => '__kf_sw_1: {
            return (0 as i32);
        },
        1 => '__kf_sw_1: {
            return (1 as i32);
        },
        _ => '__kf_sw_1: {
            return (2147483647 as i32);
        },
    }
    0 as i32
}

// source line 75
unsafe extern "C" fn os_if_qmi_wfds_send_config_msg(mut src_info: *mut wlan_qmi_wfds_config_req_msg) -> u32 {
    let mut req: *mut wfds_config_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wfds_config_req_msg_v01);
    let mut resp: *mut wfds_gen_resp_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wfds_gen_resp_msg_v01);
    let mut txn: qmi_txn = core::mem::zeroed::<qmi_txn>();
    let mut status: u32 = 0 as u32;
    let mut i: u8 = 0 as u8;
    '__lbl_out: {
        req = ((__qdf_mem_malloc((336u64), ((b"os_if_qmi_wfds_send_config_msg\0".as_ptr()) as *const u8), (((83 as i32)) as u32))) as *mut wfds_config_req_msg_v01);
        if (!(!(req).is_null())) {
            return (((2 as i32)) as u32);
        }
        resp = ((__qdf_mem_malloc((4u64), ((b"os_if_qmi_wfds_send_config_msg\0".as_ptr()) as *const u8), (((87 as i32)) as u32))) as *mut wfds_gen_resp_msg_v01);
        if (!(!(resp).is_null())) {
            __qdf_mem_free(((req) as *mut core::ffi::c_void));
            return (((2 as i32)) as u32);
        }
        if (((*(src_info)).ce_info_len) > ((((3 as i32)) as u32))) {
            status = (((4 as i32)) as u32);
            break '__lbl_out;
        }
        (*(req)).ce_info_len = (*(src_info)).ce_info_len;
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(req)).ce_info_len))) { break '__kf_loop_1; }
                ((*((((&raw mut (*(req)).ce_info)) as *mut wifi_drv_qmi_ce_information_v01)).wrapping_offset((i) as isize))).ce_id = ((*((((&raw mut (*(src_info)).ce_info)) as *mut wlan_qmi_wfds_ce_info)).wrapping_offset((i) as isize))).ce_id;
                ((*((((&raw mut (*(req)).ce_info)) as *mut wifi_drv_qmi_ce_information_v01)).wrapping_offset((i) as isize))).ce_dir = os_if_ce_dir_qmi_to_wfds_type(((*((((&raw mut (*(src_info)).ce_info)) as *mut wlan_qmi_wfds_ce_info)).wrapping_offset((i) as isize))).ce_dir);
                (((*((((&raw mut (*(req)).ce_info)) as *mut wifi_drv_qmi_ce_information_v01)).wrapping_offset((i) as isize))).srng_info).ring_id = (((*((((&raw mut (*(src_info)).ce_info)) as *mut wlan_qmi_wfds_ce_info)).wrapping_offset((i) as isize))).srng_info).ring_id;
                (((*((((&raw mut (*(req)).ce_info)) as *mut wifi_drv_qmi_ce_information_v01)).wrapping_offset((i) as isize))).srng_info).dir = os_if_srng_dir_qmi_to_wfds_type((((*((((&raw mut (*(src_info)).ce_info)) as *mut wlan_qmi_wfds_ce_info)).wrapping_offset((i) as isize))).srng_info).dir);
                (((*((((&raw mut (*(req)).ce_info)) as *mut wifi_drv_qmi_ce_information_v01)).wrapping_offset((i) as isize))).srng_info).num_entries = (((*((((&raw mut (*(src_info)).ce_info)) as *mut wlan_qmi_wfds_ce_info)).wrapping_offset((i) as isize))).srng_info).num_entries;
                (((*((((&raw mut (*(req)).ce_info)) as *mut wifi_drv_qmi_ce_information_v01)).wrapping_offset((i) as isize))).srng_info).entry_size = (((*((((&raw mut (*(src_info)).ce_info)) as *mut wlan_qmi_wfds_ce_info)).wrapping_offset((i) as isize))).srng_info).entry_size;
                (((*((((&raw mut (*(req)).ce_info)) as *mut wifi_drv_qmi_ce_information_v01)).wrapping_offset((i) as isize))).srng_info).ring_base_paddr = (((*((((&raw mut (*(src_info)).ce_info)) as *mut wlan_qmi_wfds_ce_info)).wrapping_offset((i) as isize))).srng_info).ring_base_paddr;
                (((*((((&raw mut (*(req)).ce_info)) as *mut wifi_drv_qmi_ce_information_v01)).wrapping_offset((i) as isize))).srng_info).hp_paddr = (((*((((&raw mut (*(src_info)).ce_info)) as *mut wlan_qmi_wfds_ce_info)).wrapping_offset((i) as isize))).srng_info).hp_paddr;
                (((*((((&raw mut (*(req)).ce_info)) as *mut wifi_drv_qmi_ce_information_v01)).wrapping_offset((i) as isize))).srng_info).tp_paddr = (((*((((&raw mut (*(src_info)).ce_info)) as *mut wlan_qmi_wfds_ce_info)).wrapping_offset((i) as isize))).srng_info).tp_paddr;
            }
        }
        ((*(req)).rx_refill_ring).ring_id = ((*(src_info)).rx_refill_ring).ring_id;
        ((*(req)).rx_refill_ring).dir = os_if_srng_dir_qmi_to_wfds_type(((*(src_info)).rx_refill_ring).dir);
        ((*(req)).rx_refill_ring).num_entries = ((*(src_info)).rx_refill_ring).num_entries;
        ((*(req)).rx_refill_ring).entry_size = ((*(src_info)).rx_refill_ring).entry_size;
        ((*(req)).rx_refill_ring).ring_base_paddr = ((*(src_info)).rx_refill_ring).ring_base_paddr;
        ((*(req)).rx_refill_ring).hp_paddr = ((*(src_info)).rx_refill_ring).hp_paddr;
        ((*(req)).rx_refill_ring).tp_paddr = ((*(src_info)).rx_refill_ring).tp_paddr;
        (*(req)).shadow_rdptr_mem_paddr = (*(src_info)).shadow_rdptr_mem_paddr;
        (*(req)).shadow_rdptr_mem_size = (*(src_info)).shadow_rdptr_mem_size;
        (*(req)).shadow_wrptr_mem_paddr = (*(src_info)).shadow_wrptr_mem_paddr;
        (*(req)).shadow_wrptr_mem_size = (*(src_info)).shadow_wrptr_mem_size;
        (*(req)).rx_pkt_tlv_len = (*(src_info)).rx_pkt_tlv_len;
        (*(req)).rx_rbm = (*(src_info)).rx_rbm;
        (*(req)).pcie_bar_pa = (*(src_info)).pcie_bar_pa;
        (*(req)).pci_slot = (*(src_info)).pci_slot;
        (*(req)).lpass_ep_id = (*(src_info)).lpass_ep_id;
        (*(req)).apss_shared_wrmem_paddr_valid = (*(src_info)).apss_shared_wrmem_paddr_valid;
        (*(req)).apss_shared_wrmem_paddr = (*(src_info)).apss_shared_wrmem_paddr;
        (*(req)).apss_shared_wrmem_size_valid = (*(src_info)).apss_shared_wrmem_size_valid;
        (*(req)).apss_shared_wrmem_size = (*(src_info)).apss_shared_wrmem_size;
        (*(req)).fw_shared_rdmem_paddr_valid = (*(src_info)).fw_shared_rdmem_paddr_valid;
        (*(req)).fw_shared_rdmem_paddr = (*(src_info)).fw_shared_rdmem_paddr;
        (*(req)).fw_shared_rdmem_size_valid = (*(src_info)).fw_shared_rdmem_size_valid;
        (*(req)).fw_shared_rdmem_size = (*(src_info)).fw_shared_rdmem_size;
        (*(req)).fw_shared_wrmem_paddr_valid = (*(src_info)).fw_shared_wrmem_paddr_valid;
        (*(req)).fw_shared_wrmem_paddr = (*(src_info)).fw_shared_wrmem_paddr;
        (*(req)).fw_shared_wrmem_size_valid = (*(src_info)).fw_shared_wrmem_size_valid;
        (*(req)).fw_shared_wrmem_size = (*(src_info)).fw_shared_wrmem_size;
        (*(req)).target_type_valid = (*(src_info)).target_type_valid;
        (*(req)).target_type = (((*(src_info)).target_type) as i32);
        (*(req)).wfds_lpass_sid_valid = (*(src_info)).wfds_lpass_sid_valid;
        (*(req)).wfds_lpass_sid = (*(src_info)).wfds_lpass_sid;
        status = os_if_qmi_txn_init((((&raw mut (qmi_wfds))) as *mut qmi_handle), (((&raw mut (txn))) as *mut qmi_txn), (((&raw mut (wfds_gen_resp_msg_v01_ei))) as *mut qmi_elem_info), ((resp) as *mut core::ffi::c_void));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((72 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: QMI txn init failed for WFDS config message %d\0".as_ptr()) as *const u8), ((b"os_if_qmi_wfds_send_config_msg\0".as_ptr()) as *const u8), status);
            break '__lbl_out;
        }
        status = os_if_qmi_send_request((((&raw mut (qmi_wfds))) as *mut qmi_handle), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sockaddr_qrtr), (((&raw mut (txn))) as *mut qmi_txn), (1 as i32), (((321 as i32)) as u32), (((&raw mut (wfds_config_req_msg_v01_ei))) as *mut qmi_elem_info), ((req) as *const core::ffi::c_void));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((72 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: QMI WFDS config send request failed %d\0".as_ptr()) as *const u8), ((b"os_if_qmi_wfds_send_config_msg\0".as_ptr()) as *const u8), status);
            os_if_qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
            break '__lbl_out;
        }
        status = os_if_qmi_txn_wait((((&raw mut (txn))) as *mut qmi_txn), qdf_system_msecs_to_ticks((((10000 as i32)) as u32)));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((72 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Wait for QMI WFDS config response timed out %d\0".as_ptr()) as *const u8), ((b"os_if_qmi_wfds_send_config_msg\0".as_ptr()) as *const u8), status);
            break '__lbl_out;
        }
    } // label: out
    __qdf_mem_free(((resp) as *mut core::ffi::c_void));
    __qdf_mem_free(((req) as *mut core::ffi::c_void));
    return status;
    0 as u32
}

// source line 212
unsafe extern "C" fn os_if_qmi_wfds_send_req_mem_msg(mut src_info: *mut wlan_qmi_wfds_mem_req_msg) -> u32 {
    let mut req: *mut wfds_mem_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wfds_mem_req_msg_v01);
    let mut resp: *mut wfds_gen_resp_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wfds_gen_resp_msg_v01);
    let mut txn: qmi_txn = core::mem::zeroed::<qmi_txn>();
    let mut status: u32 = 0 as u32;
    let mut i: u8 = 0 as u8;
    let mut j: u16 = 0 as u16;
    '__lbl_out: {
        req = ((__qdf_mem_malloc((16392u64), ((b"os_if_qmi_wfds_send_req_mem_msg\0".as_ptr()) as *const u8), (((221 as i32)) as u32))) as *mut wfds_mem_req_msg_v01);
        if (!(!(req).is_null())) {
            return (((2 as i32)) as u32);
        }
        resp = ((__qdf_mem_malloc((4u64), ((b"os_if_qmi_wfds_send_req_mem_msg\0".as_ptr()) as *const u8), (((225 as i32)) as u32))) as *mut wfds_gen_resp_msg_v01);
        if (!(!(resp).is_null())) {
            __qdf_mem_free(((req) as *mut core::ffi::c_void));
            return (((2 as i32)) as u32);
        }
        if (((*(src_info)).mem_arena_page_info_len) > ((((8 as i32)) as u32))) {
            status = (((4 as i32)) as u32);
            break '__lbl_out;
        }
        (*(req)).mem_arena_page_info_len = (*(src_info)).mem_arena_page_info_len;
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(req)).mem_arena_page_info_len))) { break '__kf_loop_1; }
                ((*((((&raw mut (*(req)).mem_arena_page_info)) as *mut wifi_drv_qmi_mem_arena_page_information_v01)).wrapping_offset((i) as isize))).num_entries_per_page = ((*((((&raw mut (*(src_info)).mem_arena_page_info)) as *mut wlan_qmi_wfds_mem_arena_page_info)).wrapping_offset((i) as isize))).num_entries_per_page;
                ((*((((&raw mut (*(req)).mem_arena_page_info)) as *mut wifi_drv_qmi_mem_arena_page_information_v01)).wrapping_offset((i) as isize))).page_dma_addr_len = ((*((((&raw mut (*(src_info)).mem_arena_page_info)) as *mut wlan_qmi_wfds_mem_arena_page_info)).wrapping_offset((i) as isize))).page_dma_addr_len;
                if ((((*((((&raw mut (*(src_info)).mem_arena_page_info)) as *mut wlan_qmi_wfds_mem_arena_page_info)).wrapping_offset((i) as isize))).page_dma_addr_len) > ((((255 as i32)) as u32))) {
                    status = (((4 as i32)) as u32);
                    break '__lbl_out;
                }
                {
                    j = (0 as u16);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((((j) as u32)) < (((*((((&raw mut (*(req)).mem_arena_page_info)) as *mut wifi_drv_qmi_mem_arena_page_information_v01)).wrapping_offset((i) as isize))).page_dma_addr_len))) { break '__kf_loop_2; }
                        (*((((&raw mut ((*((((&raw mut (*(req)).mem_arena_page_info)) as *mut wifi_drv_qmi_mem_arena_page_information_v01)).wrapping_offset((i) as isize))).page_dma_addr)) as *mut u64)).wrapping_offset((j) as isize)) = (*((((&raw mut ((*((((&raw mut (*(src_info)).mem_arena_page_info)) as *mut wlan_qmi_wfds_mem_arena_page_info)).wrapping_offset((i) as isize))).page_dma_addr)) as *mut u64)).wrapping_offset((j) as isize));
                    }
                }
            }
        }
        status = os_if_qmi_txn_init((((&raw mut (qmi_wfds))) as *mut qmi_handle), (((&raw mut (txn))) as *mut qmi_txn), (((&raw mut (wfds_gen_resp_msg_v01_ei))) as *mut qmi_elem_info), ((resp) as *mut core::ffi::c_void));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((72 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: QMI txn init failed for WFDS mem req message %d\0".as_ptr()) as *const u8), ((b"os_if_qmi_wfds_send_req_mem_msg\0".as_ptr()) as *const u8), status);
            break '__lbl_out;
        }
        status = os_if_qmi_send_request((((&raw mut (qmi_wfds))) as *mut qmi_handle), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sockaddr_qrtr), (((&raw mut (txn))) as *mut qmi_txn), (2 as i32), (((16348 as i32)) as u32), (((&raw mut (wfds_mem_req_msg_v01_ei))) as *mut qmi_elem_info), ((req) as *const core::ffi::c_void));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((72 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: QMI WFDS mem request send failed %d\0".as_ptr()) as *const u8), ((b"os_if_qmi_wfds_send_req_mem_msg\0".as_ptr()) as *const u8), status);
            os_if_qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
            break '__lbl_out;
        }
        status = os_if_qmi_txn_wait((((&raw mut (txn))) as *mut qmi_txn), qdf_system_msecs_to_ticks((((10000 as i32)) as u32)));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((72 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Wait for QMI WFDS mem response timed out %d\0".as_ptr()) as *const u8), ((b"os_if_qmi_wfds_send_req_mem_msg\0".as_ptr()) as *const u8), status);
            break '__lbl_out;
        }
    } // label: out
    __qdf_mem_free(((resp) as *mut core::ffi::c_void));
    __qdf_mem_free(((req) as *mut core::ffi::c_void));
    return status;
    0 as u32
}

// source line 296
unsafe extern "C" fn os_if_qmi_wfds_send_misc_req_msg(mut is_ssr: bool) -> u32 {
    let mut req: *mut wfds_misc_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wfds_misc_req_msg_v01);
    let mut resp: *mut wfds_gen_resp_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wfds_gen_resp_msg_v01);
    let mut txn: qmi_txn = core::mem::zeroed::<qmi_txn>();
    let mut status: u32 = 0 as u32;
    '__lbl_out: {
        req = ((__qdf_mem_malloc((4u64), ((b"os_if_qmi_wfds_send_misc_req_msg\0".as_ptr()) as *const u8), (((303 as i32)) as u32))) as *mut wfds_misc_req_msg_v01);
        if (!(!(req).is_null())) {
            return (((2 as i32)) as u32);
        }
        resp = ((__qdf_mem_malloc((4u64), ((b"os_if_qmi_wfds_send_misc_req_msg\0".as_ptr()) as *const u8), (((307 as i32)) as u32))) as *mut wfds_gen_resp_msg_v01);
        if (!(!(resp).is_null())) {
            __qdf_mem_free(((req) as *mut core::ffi::c_void));
            return (((2 as i32)) as u32);
        }
        (*(req)).event = (if (((is_ssr) as i32)) != 0 { (1 as i32) } else { (0 as i32) });
        status = os_if_qmi_txn_init((((&raw mut (qmi_wfds))) as *mut qmi_handle), (((&raw mut (txn))) as *mut qmi_txn), (((&raw mut (wfds_gen_resp_msg_v01_ei))) as *mut qmi_elem_info), ((resp) as *mut core::ffi::c_void));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((72 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: QMI txn for WFDS misc request failed %d\0".as_ptr()) as *const u8), ((b"os_if_qmi_wfds_send_misc_req_msg\0".as_ptr()) as *const u8), status);
            break '__lbl_out;
        }
        status = os_if_qmi_send_request((((&raw mut (qmi_wfds))) as *mut qmi_handle), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sockaddr_qrtr), (((&raw mut (txn))) as *mut qmi_txn), (4 as i32), (((7 as i32)) as u32), (((&raw mut (wfds_misc_req_msg_v01_ei))) as *mut qmi_elem_info), ((req) as *const core::ffi::c_void));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((72 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: QMI WFDS misc request send failed %d\0".as_ptr()) as *const u8), ((b"os_if_qmi_wfds_send_misc_req_msg\0".as_ptr()) as *const u8), status);
            os_if_qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
            break '__lbl_out;
        }
        status = os_if_qmi_txn_wait((((&raw mut (txn))) as *mut qmi_txn), qdf_system_msecs_to_ticks((((10000 as i32)) as u32)));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((72 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Failed to wait for WFDS misc response %d\0".as_ptr()) as *const u8), ((b"os_if_qmi_wfds_send_misc_req_msg\0".as_ptr()) as *const u8), status);
            break '__lbl_out;
        }
    } // label: out
    __qdf_mem_free(((resp) as *mut core::ffi::c_void));
    __qdf_mem_free(((req) as *mut core::ffi::c_void));
    return status;
    0 as u32
}

// source line 357
unsafe extern "C" fn os_if_status_qmi_to_wfds_type(mut status: u32) -> u8 {
    match ((status) as i128) {
        0 => '__kf_sw_1: {
            return (0 as u8);
        },
        _ => '__kf_sw_1: {
            return (((1 as i32)) as u8);
        },
    }
    0 as u8
}

// source line 376
unsafe extern "C" fn os_if_qmi_wfds_ipcc_map_n_cfg_msg(mut src_info: *mut wlan_qmi_wfds_ipcc_map_n_cfg_req_msg) -> u32 {
    let mut req: *mut wfds_ipcc_map_n_cfg_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wfds_ipcc_map_n_cfg_req_msg_v01);
    let mut resp: *mut wfds_gen_resp_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wfds_gen_resp_msg_v01);
    let mut txn: qmi_txn = core::mem::zeroed::<qmi_txn>();
    let mut status: u32 = 0 as u32;
    '__lbl_out: {
        req = ((__qdf_mem_malloc((1u64), ((b"os_if_qmi_wfds_ipcc_map_n_cfg_msg\0".as_ptr()) as *const u8), (((383 as i32)) as u32))) as *mut wfds_ipcc_map_n_cfg_req_msg_v01);
        if (!(!(req).is_null())) {
            return (((2 as i32)) as u32);
        }
        resp = ((__qdf_mem_malloc((4u64), ((b"os_if_qmi_wfds_ipcc_map_n_cfg_msg\0".as_ptr()) as *const u8), (((387 as i32)) as u32))) as *mut wfds_gen_resp_msg_v01);
        if (!(!(resp).is_null())) {
            __qdf_mem_free(((req) as *mut core::ffi::c_void));
            return (((2 as i32)) as u32);
        }
        (*(req)).status = os_if_status_qmi_to_wfds_type((*(src_info)).status);
        status = os_if_qmi_txn_init((((&raw mut (qmi_wfds))) as *mut qmi_handle), (((&raw mut (txn))) as *mut qmi_txn), (((&raw mut (wfds_gen_resp_msg_v01_ei))) as *mut qmi_elem_info), ((resp) as *mut core::ffi::c_void));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((72 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: QMI txn init failed for WFDS ipcc cfg req message %d\0".as_ptr()) as *const u8), ((b"os_if_qmi_wfds_ipcc_map_n_cfg_msg\0".as_ptr()) as *const u8), status);
            break '__lbl_out;
        }
        status = os_if_qmi_send_request((((&raw mut (qmi_wfds))) as *mut qmi_handle), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sockaddr_qrtr), (((&raw mut (txn))) as *mut qmi_txn), (3 as i32), (((4 as i32)) as u32), (((&raw mut (wfds_ipcc_map_n_cfg_req_msg_v01_ei))) as *mut qmi_elem_info), ((req) as *const core::ffi::c_void));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((72 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: QMI WFDS IPCC cfg request send failed %d\0".as_ptr()) as *const u8), ((b"os_if_qmi_wfds_ipcc_map_n_cfg_msg\0".as_ptr()) as *const u8), status);
            os_if_qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
            break '__lbl_out;
        }
        status = os_if_qmi_txn_wait((((&raw mut (txn))) as *mut qmi_txn), qdf_system_msecs_to_ticks((((10000 as i32)) as u32)));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((72 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Wait for QMI WFDS IPCC response timed out %d\0".as_ptr()) as *const u8), ((b"os_if_qmi_wfds_ipcc_map_n_cfg_msg\0".as_ptr()) as *const u8), status);
            break '__lbl_out;
        }
    } // label: out
    __qdf_mem_free(((resp) as *mut core::ffi::c_void));
    __qdf_mem_free(((req) as *mut core::ffi::c_void));
    return status;
    0 as u32
}

// source line 439
unsafe extern "C" fn os_if_qmi_wfds_request_mem_ind_cb(mut qmi_hdl: *mut qmi_handle, mut sq: *mut sockaddr_qrtr, mut qmi_txn: *mut qmi_txn, mut data: *const core::ffi::c_void) {
    let mut src_info: *mut wfds_mem_ind_msg_v01 = ((data) as *mut wfds_mem_ind_msg_v01);
    let mut mem_ind_msg: wlan_qmi_wfds_mem_ind_msg = { let mut __init: wlan_qmi_wfds_mem_ind_msg = core::mem::zeroed();
__init.mem_arena_info_len = (0 as u32);
__init };
    let mut i: u8 = 0 as u8;
    if (((!(!(qmi_hdl).is_null()))) || ((!(!(qmi_txn).is_null())))) {
        return;
    }
    if (((*(src_info)).mem_arena_info_len) > ((((8 as i32)) as u32))) {
        qdf_trace_msg((((72 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Memory arena information array size %d exceeds max length\0".as_ptr()) as *const u8), ((b"os_if_qmi_wfds_request_mem_ind_cb\0".as_ptr()) as *const u8), (*(src_info)).mem_arena_info_len);
        return;
    }
    (mem_ind_msg).mem_arena_info_len = (*(src_info)).mem_arena_info_len;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(src_info)).mem_arena_info_len))) { break '__kf_loop_1; }
            ((*((((&raw mut (mem_ind_msg).mem_arena_info)) as *mut wlan_qmi_wfds_mem_arena_info)).wrapping_offset((i) as isize))).entry_size = ((*((((&raw mut (*(src_info)).mem_arena_info)) as *mut wifi_drv_qmi_mem_arena_information_v01)).wrapping_offset((i) as isize))).entry_size;
            ((*((((&raw mut (mem_ind_msg).mem_arena_info)) as *mut wlan_qmi_wfds_mem_arena_info)).wrapping_offset((i) as isize))).num_entries = ((*((((&raw mut (*(src_info)).mem_arena_info)) as *mut wifi_drv_qmi_mem_arena_information_v01)).wrapping_offset((i) as isize))).num_entries;
        }
    }
    ucfg_dp_wfds_handle_request_mem_ind((((&raw mut (mem_ind_msg))) as *mut wlan_qmi_wfds_mem_ind_msg));
}

// source line 479
unsafe extern "C" fn os_if_wfds_ipcc_map_n_cfg_ind_cb(mut qmi_hdl: *mut qmi_handle, mut sq: *mut sockaddr_qrtr, mut qmi_txn: *mut qmi_txn, mut data: *const core::ffi::c_void) {
    let mut src_info: *mut wfds_ipcc_map_n_cfg_ind_msg_v01 = ((data) as *mut wfds_ipcc_map_n_cfg_ind_msg_v01);
    let mut ipcc_ind_msg: wlan_qmi_wfds_ipcc_map_n_cfg_ind_msg = { let mut __init: wlan_qmi_wfds_ipcc_map_n_cfg_ind_msg = core::mem::zeroed();
__init.ipcc_ce_info_len = (0 as u32);
__init };
    let mut i: u8 = 0 as u8;
    if (((!(!(qmi_hdl).is_null()))) || ((!(!(qmi_txn).is_null())))) {
        return;
    }
    if (((*(src_info)).ipcc_ce_info_len) > ((((3 as i32)) as u32))) {
        qdf_trace_msg((((72 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: IPCC CE information array size %d exceeds max length\0".as_ptr()) as *const u8), ((b"os_if_wfds_ipcc_map_n_cfg_ind_cb\0".as_ptr()) as *const u8), (*(src_info)).ipcc_ce_info_len);
        return;
    }
    (ipcc_ind_msg).ipcc_ce_info_len = (*(src_info)).ipcc_ce_info_len;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(src_info)).ipcc_ce_info_len))) { break '__kf_loop_1; }
            ((*((((&raw mut (ipcc_ind_msg).ipcc_ce_info)) as *mut wlan_qmi_wfds_ipcc_info)).wrapping_offset((i) as isize))).ce_id = ((*((((&raw mut (*(src_info)).ipcc_ce_info)) as *mut wifi_drv_qmi_ipcc_information_v01)).wrapping_offset((i) as isize))).ce_id;
            ((*((((&raw mut (ipcc_ind_msg).ipcc_ce_info)) as *mut wlan_qmi_wfds_ipcc_info)).wrapping_offset((i) as isize))).ipcc_trig_addr = ((*((((&raw mut (*(src_info)).ipcc_ce_info)) as *mut wifi_drv_qmi_ipcc_information_v01)).wrapping_offset((i) as isize))).ipcc_trig_addr;
            ((*((((&raw mut (ipcc_ind_msg).ipcc_ce_info)) as *mut wlan_qmi_wfds_ipcc_info)).wrapping_offset((i) as isize))).ipcc_trig_data = ((*((((&raw mut (*(src_info)).ipcc_ce_info)) as *mut wifi_drv_qmi_ipcc_information_v01)).wrapping_offset((i) as isize))).ipcc_trig_data;
        }
    }
    ucfg_dp_wfds_handle_ipcc_map_n_cfg_ind((((&raw mut (ipcc_ind_msg))) as *mut wlan_qmi_wfds_ipcc_map_n_cfg_ind_msg));
}

// source line 512
#[unsafe(no_mangle)]
pub unsafe extern "C" fn os_if_qmi_wfds_send_ut_cmd_req_msg(mut cmd_info: *mut os_if_qmi_wfds_ut_cmd_info) -> u32 {
    let mut req: *mut wfds_ut_cmd_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wfds_ut_cmd_req_msg_v01);
    let mut resp: *mut wfds_gen_resp_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wfds_gen_resp_msg_v01);
    let mut txn: qmi_txn = core::mem::zeroed::<qmi_txn>();
    let mut status: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    '__lbl_out: {
        req = ((__qdf_mem_malloc((328u64), ((b"os_if_qmi_wfds_send_ut_cmd_req_msg\0".as_ptr()) as *const u8), (((520 as i32)) as u32))) as *mut wfds_ut_cmd_req_msg_v01);
        if (!(!(req).is_null())) {
            return (((2 as i32)) as u32);
        }
        resp = ((__qdf_mem_malloc((4u64), ((b"os_if_qmi_wfds_send_ut_cmd_req_msg\0".as_ptr()) as *const u8), (((524 as i32)) as u32))) as *mut wfds_gen_resp_msg_v01);
        if (!(!(resp).is_null())) {
            __qdf_mem_free(((req) as *mut core::ffi::c_void));
            return (((2 as i32)) as u32);
        }
        (*(req)).cmd = (((*(cmd_info)).cmd) as i32);
        (*(req)).duration = (*(cmd_info)).duration;
        (*(req)).flush_period = (*(cmd_info)).flush_period;
        (*(req)).num_pkts = (*(cmd_info)).num_pkts;
        (*(req)).buf_size = (*(cmd_info)).buf_size;
        (*(req)).ether_type = (*(cmd_info)).ether_type;
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((6 as i32)))) { break '__kf_loop_1; }
                (*((((&raw mut (*(req)).src_mac)) as *mut u8)).wrapping_offset((i) as isize)) = (*((((&raw mut ((*(cmd_info)).src_mac).bytes)) as *mut u8)).wrapping_offset((i) as isize));
                (*((((&raw mut (*(req)).dest_mac)) as *mut u8)).wrapping_offset((i) as isize)) = (*((((&raw mut ((*(cmd_info)).dest_mac).bytes)) as *mut u8)).wrapping_offset((i) as isize));
            }
        }
        if (((*(cmd_info)).cmd) == ((((3 as i32)) as u32))) {
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((4 as i32)))) { break '__kf_loop_2; }
                    (*((((&raw mut (*(req)).src_ip_addr)) as *mut u8)).wrapping_offset((i) as isize)) = (*((((&raw mut ((*(cmd_info)).src_ip).bytes)) as *mut u8)).wrapping_offset((i) as isize));
                    (*((((&raw mut (*(req)).dest_ip_addr)) as *mut u8)).wrapping_offset((i) as isize)) = (*((((&raw mut ((*(cmd_info)).dest_ip).bytes)) as *mut u8)).wrapping_offset((i) as isize));
                }
            }
            (*(req)).dest_port = (*(cmd_info)).dest_port;
        }
        __qdf_trace_noop((((72 as i32)) as u32), ((b"cmd: %u for duration: %u s, flush period: %u ms\0".as_ptr()) as *const u8), (*(req)).cmd, (*(req)).duration, (*(req)).flush_period);
        status = os_if_qmi_txn_init((((&raw mut (qmi_wfds))) as *mut qmi_handle), (((&raw mut (txn))) as *mut qmi_txn), (((&raw mut (wfds_gen_resp_msg_v01_ei))) as *mut qmi_elem_info), ((resp) as *mut core::ffi::c_void));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((72 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: QMI txn for WFDS unit test cmd init failed %d\0".as_ptr()) as *const u8), ((b"os_if_qmi_wfds_send_ut_cmd_req_msg\0".as_ptr()) as *const u8), status);
            break '__lbl_out;
        }
        status = os_if_qmi_send_request((((&raw mut (qmi_wfds))) as *mut qmi_handle), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sockaddr_qrtr), (((&raw mut (txn))) as *mut qmi_txn), (5 as i32), (((364 as i32)) as u32), (((&raw mut (wfds_ut_cmd_req_msg_v01_ei))) as *mut qmi_elem_info), ((req) as *const core::ffi::c_void));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((72 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: QMI WFDS UT command request send failed %d\0".as_ptr()) as *const u8), ((b"os_if_qmi_wfds_send_ut_cmd_req_msg\0".as_ptr()) as *const u8), status);
            os_if_qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
            break '__lbl_out;
        }
        status = os_if_qmi_txn_wait((((&raw mut (txn))) as *mut qmi_txn), qdf_system_msecs_to_ticks((((10000 as i32)) as u32)));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((72 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Wait for unit test cmd response timed out %d\0".as_ptr()) as *const u8), ((b"os_if_qmi_wfds_send_ut_cmd_req_msg\0".as_ptr()) as *const u8), status);
            break '__lbl_out;
        }
    } // label: out
    __qdf_mem_free(((resp) as *mut core::ffi::c_void));
    __qdf_mem_free(((req) as *mut core::ffi::c_void));
    return status;
    0 as u32
}

// source line 597
unsafe extern "C" fn os_if_qmi_wfds_new_server(mut qmi_hdl: *mut qmi_handle, mut qmi_svc: *mut qmi_service) -> i32 {
    let mut status: u32 = os_if_qmi_connect_to_svc(qmi_hdl, qmi_svc);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to connect to WFDS QMI service port\0".as_ptr()) as *const u8), ((b"os_if_qmi_wfds_new_server\0".as_ptr()) as *const u8));
        return qdf_status_to_os_return(status);
    }
    status = ucfg_dp_wfds_new_server();
    return qdf_status_to_os_return(status);
}

// source line 622
unsafe extern "C" fn os_if_qmi_wfds_del_server(mut qmi_hdl: *mut qmi_handle, mut qmi_svc: *mut qmi_service) {
    ucfg_dp_wfds_del_server();
}

// source line 655
unsafe extern "C" fn os_if_qmi_wfds_init() -> u32 {
    let mut status: u32 = os_if_qmi_handle_init((((&raw mut (qmi_wfds))) as *mut qmi_handle), (((4096 as i32)) as u64), (((((&raw mut (qmi_wfds_ops))) as *mut qmi_ops)) as *const qmi_ops), (((((&raw mut (qmi_wfds_msg_handler))) as *mut qmi_msg_handler)) as *const qmi_msg_handler));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: WFDS QMI handle init failed\0".as_ptr()) as *const u8), ((b"os_if_qmi_wfds_init\0".as_ptr()) as *const u8));
        return status;
    }
    status = os_if_qmi_add_lookup((((&raw mut (qmi_wfds))) as *mut qmi_handle), (((1084 as i32)) as u32), (((1 as i32)) as u32), (0 as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: WFDS QMI add lookup failed\0".as_ptr()) as *const u8), ((b"os_if_qmi_wfds_init\0".as_ptr()) as *const u8));
        os_if_qmi_handle_release((((&raw mut (qmi_wfds))) as *mut qmi_handle));
        return status;
    }
    return status;
}

// source line 683
unsafe extern "C" fn os_if_qmi_wfds_deinit() {
    os_if_qmi_handle_release((((&raw mut (qmi_wfds))) as *mut qmi_handle));
}

// source line 688
#[unsafe(no_mangle)]
pub unsafe extern "C" fn os_if_qmi_wfds_register_callbacks(mut cb_obj: *mut wlan_qmi_psoc_callbacks) {
    (*(cb_obj)).qmi_wfds_init = Some(os_if_qmi_wfds_init);
    (*(cb_obj)).qmi_wfds_deinit = Some(os_if_qmi_wfds_deinit);
    (*(cb_obj)).qmi_wfds_send_config_msg = Some(os_if_qmi_wfds_send_config_msg);
    (*(cb_obj)).qmi_wfds_send_req_mem_msg = Some(os_if_qmi_wfds_send_req_mem_msg);
    (*(cb_obj)).qmi_wfds_send_ipcc_map_n_cfg_msg = Some(os_if_qmi_wfds_ipcc_map_n_cfg_msg);
    (*(cb_obj)).qmi_wfds_send_misc_req_msg = Some(os_if_qmi_wfds_send_misc_req_msg);
}

