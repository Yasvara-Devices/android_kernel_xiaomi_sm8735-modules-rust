// ===========================================================================
// LAYER 1: Module Core Logic — dfc_qmi
// Source: qcom/opensource/datarmnet/core/dfc_qmi.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_rmnet_core_t12_trace_dfc_adjust_grant"]
    fn trace_dfc_adjust_grant(mux_id: u8, bearer_id: u8, grant: u32, rx_bytes: u32, inflight: u32, a_grant: u32);
    #[link_name = "__kabi_wrap_rmnet_core_t12_trace_dfc_client_state_down"]
    fn trace_dfc_client_state_down(idx: i32, from_cb: i32);
    #[link_name = "__kabi_wrap_rmnet_core_t12_trace_dfc_client_state_up"]
    fn trace_dfc_client_state_up(idx: i32, instance: u32, ep_type: u32, iface: u32);
    #[link_name = "__kabi_wrap_rmnet_core_t12_trace_dfc_flow_check"]
    fn trace_dfc_flow_check(name: *const u8, bearer_id: u8, len: u32, mark: u32, grant: u32);
    #[link_name = "__kabi_wrap_rmnet_core_t12_trace_dfc_flow_ind"]
    fn trace_dfc_flow_ind(src: i32, idx: i32, mux_id: u8, bearer_id: u8, grant: u32, seq_num: u16, ack_req: u8, ancillary: u32);
    #[link_name = "__kabi_wrap_rmnet_core_t12_trace_dfc_qmap_cmd"]
    fn trace_dfc_qmap_cmd(mux_id: u8, bearer_id: u8, seq_num: u16, r#type: u8, tran: u32);
    #[link_name = "__kabi_wrap_rmnet_core_t12_trace_dfc_tx_link_status_ind"]
    fn trace_dfc_tx_link_status_ind(src: i32, idx: i32, status: u8, mux_id: u8, bearer_id: u8);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut dfc_qos_id_type_v01_ei: [qmi_elem_info; 3] = unsafe { { let mut __init: [qmi_elem_info; 3] = core::mem::zeroed();
__init[0].data_type = (((5 as i32)) as u32);
__init[0].elem_len = (((1 as i32)) as u32);
__init[0].elem_size = (((4u64)) as u32);
__init[0].array_type = (0 as u32);
__init[0].tlv_type = (0 as u8);
__init[0].offset = (0 as u32);
__init[0].ei_array = (core::ptr::null_mut::<core::ffi::c_void>() as *const qmi_elem_info);
__init[1].data_type = (((8 as i32)) as u32);
__init[1].elem_len = (((1 as i32)) as u32);
__init[1].elem_size = (((4u64)) as u32);
__init[1].array_type = (0 as u32);
__init[1].tlv_type = (0 as u8);
__init[1].offset = (((4 as u64)) as u32);
__init[1].ei_array = (core::ptr::null_mut::<core::ffi::c_void>() as *const qmi_elem_info);
__init[2].data_type = (0 as u32);
__init[2].array_type = (0 as u32);
__init[2].tlv_type = (0 as u8);
__init } };
    pub static mut dfc_flow_status_info_type_v01_ei: [qmi_elem_info; 8] = unsafe { { let mut __init: [qmi_elem_info; 8] = core::mem::zeroed();
__init[0].data_type = (((3 as i32)) as u32);
__init[0].elem_len = (((1 as i32)) as u32);
__init[0].elem_size = (((1u64)) as u32);
__init[0].array_type = (0 as u32);
__init[0].tlv_type = (0 as u8);
__init[0].offset = (0 as u32);
__init[0].ei_array = (core::ptr::null_mut::<core::ffi::c_void>() as *const qmi_elem_info);
__init[1].data_type = (((3 as i32)) as u32);
__init[1].elem_len = (((1 as i32)) as u32);
__init[1].elem_size = (((1u64)) as u32);
__init[1].array_type = (0 as u32);
__init[1].tlv_type = (0 as u8);
__init[1].offset = (((1 as u64)) as u32);
__init[1].ei_array = (core::ptr::null_mut::<core::ffi::c_void>() as *const qmi_elem_info);
__init[2].data_type = (((3 as i32)) as u32);
__init[2].elem_len = (((1 as i32)) as u32);
__init[2].elem_size = (((1u64)) as u32);
__init[2].array_type = (0 as u32);
__init[2].tlv_type = (0 as u8);
__init[2].offset = (((2 as u64)) as u32);
__init[2].ei_array = (core::ptr::null_mut::<core::ffi::c_void>() as *const qmi_elem_info);
__init[3].data_type = (((5 as i32)) as u32);
__init[3].elem_len = (((1 as i32)) as u32);
__init[3].elem_size = (((4u64)) as u32);
__init[3].array_type = (0 as u32);
__init[3].tlv_type = (0 as u8);
__init[3].offset = (((4 as u64)) as u32);
__init[3].ei_array = (core::ptr::null_mut::<core::ffi::c_void>() as *const qmi_elem_info);
__init[4].data_type = (((4 as i32)) as u32);
__init[4].elem_len = (((1 as i32)) as u32);
__init[4].elem_size = (((2u64)) as u32);
__init[4].array_type = (0 as u32);
__init[4].tlv_type = (0 as u8);
__init[4].offset = (((8 as u64)) as u32);
__init[4].ei_array = (core::ptr::null_mut::<core::ffi::c_void>() as *const qmi_elem_info);
__init[5].data_type = (((2 as i32)) as u32);
__init[5].elem_len = (((1 as i32)) as u32);
__init[5].elem_size = (((1u64)) as u32);
__init[5].array_type = (0 as u32);
__init[5].tlv_type = (0 as u8);
__init[5].offset = (((10 as u64)) as u32);
__init[5].ei_array = (core::ptr::null_mut::<core::ffi::c_void>() as *const qmi_elem_info);
__init[6].data_type = (((9 as i32)) as u32);
__init[6].elem_len = (((2 as i32)) as u32);
__init[6].elem_size = (((8u64)) as u32);
__init[6].array_type = (((2 as i32)) as u32);
__init[6].tlv_type = (((16 as i32)) as u8);
__init[6].offset = (((12 as u64)) as u32);
__init[6].ei_array = (((((&raw mut (dfc_qos_id_type_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info);
__init[7].data_type = (0 as u32);
__init[7].array_type = (0 as u32);
__init[7].tlv_type = (0 as u8);
__init } };
    pub static mut dfc_ancillary_info_type_v01_ei: [qmi_elem_info; 5] = unsafe { { let mut __init: [qmi_elem_info; 5] = core::mem::zeroed();
__init[0].data_type = (((3 as i32)) as u32);
__init[0].elem_len = (((1 as i32)) as u32);
__init[0].elem_size = (((1u64)) as u32);
__init[0].array_type = (0 as u32);
__init[0].tlv_type = (0 as u8);
__init[0].offset = (0 as u32);
__init[0].ei_array = (core::ptr::null_mut::<core::ffi::c_void>() as *const qmi_elem_info);
__init[1].data_type = (((3 as i32)) as u32);
__init[1].elem_len = (((1 as i32)) as u32);
__init[1].elem_size = (((1u64)) as u32);
__init[1].array_type = (0 as u32);
__init[1].tlv_type = (0 as u8);
__init[1].offset = (((1 as u64)) as u32);
__init[1].ei_array = (core::ptr::null_mut::<core::ffi::c_void>() as *const qmi_elem_info);
__init[2].data_type = (((3 as i32)) as u32);
__init[2].elem_len = (((1 as i32)) as u32);
__init[2].elem_size = (((1u64)) as u32);
__init[2].array_type = (0 as u32);
__init[2].tlv_type = (0 as u8);
__init[2].offset = (((2 as u64)) as u32);
__init[2].ei_array = (core::ptr::null_mut::<core::ffi::c_void>() as *const qmi_elem_info);
__init[3].data_type = (((5 as i32)) as u32);
__init[3].elem_len = (((1 as i32)) as u32);
__init[3].elem_size = (((4u64)) as u32);
__init[3].array_type = (0 as u32);
__init[3].tlv_type = (0 as u8);
__init[3].offset = (((4 as u64)) as u32);
__init[3].ei_array = (core::ptr::null_mut::<core::ffi::c_void>() as *const qmi_elem_info);
__init[4].data_type = (0 as u32);
__init[4].array_type = (0 as u32);
__init[4].tlv_type = (0 as u8);
__init } };
    pub static mut dfc_bind_client_req_msg_v01_ei: [qmi_elem_info; 3] = unsafe { { let mut __init: [qmi_elem_info; 3] = core::mem::zeroed();
__init[0].data_type = (((1 as i32)) as u32);
__init[0].elem_len = (((1 as i32)) as u32);
__init[0].elem_size = (((1u64)) as u32);
__init[0].array_type = (0 as u32);
__init[0].tlv_type = (((16 as i32)) as u8);
__init[0].offset = (0 as u32);
__init[0].ei_array = (core::ptr::null_mut::<core::ffi::c_void>() as *const qmi_elem_info);
__init[1].data_type = (((9 as i32)) as u32);
__init[1].elem_len = (((1 as i32)) as u32);
__init[1].elem_size = (((8u64)) as u32);
__init[1].array_type = (0 as u32);
__init[1].tlv_type = (((16 as i32)) as u8);
__init[1].offset = (((4 as u64)) as u32);
__init[1].ei_array = (((((&raw mut (data_ep_id_type_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info);
__init[2].data_type = (0 as u32);
__init[2].array_type = (0 as u32);
__init[2].tlv_type = (0 as u8);
__init } };
    pub static mut dfc_bind_client_resp_msg_v01_ei: [qmi_elem_info; 2] = unsafe { { let mut __init: [qmi_elem_info; 2] = core::mem::zeroed();
__init[0].data_type = (((9 as i32)) as u32);
__init[0].elem_len = (((1 as i32)) as u32);
__init[0].elem_size = (((4u64)) as u32);
__init[0].array_type = (0 as u32);
__init[0].tlv_type = (((2 as i32)) as u8);
__init[0].offset = (0 as u32);
__init[0].ei_array = (((&raw const (qmi_response_type_v01_ei))) as *const qmi_elem_info);
__init[1].data_type = (0 as u32);
__init[1].array_type = (0 as u32);
__init[1].tlv_type = (0 as u8);
__init } };
    pub static mut dfc_indication_register_req_msg_v01_ei: [qmi_elem_info; 5] = unsafe { { let mut __init: [qmi_elem_info; 5] = core::mem::zeroed();
__init[0].data_type = (((1 as i32)) as u32);
__init[0].elem_len = (((1 as i32)) as u32);
__init[0].elem_size = (((1u64)) as u32);
__init[0].array_type = (0 as u32);
__init[0].tlv_type = (((16 as i32)) as u8);
__init[0].offset = (0 as u32);
__init[0].ei_array = (core::ptr::null_mut::<core::ffi::c_void>() as *const qmi_elem_info);
__init[1].data_type = (((3 as i32)) as u32);
__init[1].elem_len = (((1 as i32)) as u32);
__init[1].elem_size = (((1u64)) as u32);
__init[1].array_type = (0 as u32);
__init[1].tlv_type = (((16 as i32)) as u8);
__init[1].offset = (((1 as u64)) as u32);
__init[1].ei_array = (core::ptr::null_mut::<core::ffi::c_void>() as *const qmi_elem_info);
__init[2].data_type = (((1 as i32)) as u32);
__init[2].elem_len = (((1 as i32)) as u32);
__init[2].elem_size = (((1u64)) as u32);
__init[2].array_type = (0 as u32);
__init[2].tlv_type = (((17 as i32)) as u8);
__init[2].offset = (((2 as u64)) as u32);
__init[2].ei_array = (core::ptr::null_mut::<core::ffi::c_void>() as *const qmi_elem_info);
__init[3].data_type = (((3 as i32)) as u32);
__init[3].elem_len = (((1 as i32)) as u32);
__init[3].elem_size = (((1u64)) as u32);
__init[3].array_type = (0 as u32);
__init[3].tlv_type = (((17 as i32)) as u8);
__init[3].offset = (((3 as u64)) as u32);
__init[3].ei_array = (core::ptr::null_mut::<core::ffi::c_void>() as *const qmi_elem_info);
__init[4].data_type = (0 as u32);
__init[4].array_type = (0 as u32);
__init[4].tlv_type = (0 as u8);
__init } };
    pub static mut dfc_indication_register_resp_msg_v01_ei: [qmi_elem_info; 2] = unsafe { { let mut __init: [qmi_elem_info; 2] = core::mem::zeroed();
__init[0].data_type = (((9 as i32)) as u32);
__init[0].elem_len = (((1 as i32)) as u32);
__init[0].elem_size = (((4u64)) as u32);
__init[0].array_type = (0 as u32);
__init[0].tlv_type = (((2 as i32)) as u8);
__init[0].offset = (0 as u32);
__init[0].ei_array = (((&raw const (qmi_response_type_v01_ei))) as *const qmi_elem_info);
__init[1].data_type = (0 as u32);
__init[1].array_type = (0 as u32);
__init[1].tlv_type = (0 as u8);
__init } };
    pub static mut dfc_flow_status_ind_v01_ei: [qmi_elem_info; 9] = unsafe { { let mut __init: [qmi_elem_info; 9] = core::mem::zeroed();
__init[0].data_type = (((1 as i32)) as u32);
__init[0].elem_len = (((1 as i32)) as u32);
__init[0].elem_size = (((1u64)) as u32);
__init[0].array_type = (0 as u32);
__init[0].tlv_type = (((16 as i32)) as u8);
__init[0].offset = (0 as u32);
__init[0].ei_array = (core::ptr::null_mut::<core::ffi::c_void>() as *const qmi_elem_info);
__init[1].data_type = (((2 as i32)) as u32);
__init[1].elem_len = (((1 as i32)) as u32);
__init[1].elem_size = (((1u64)) as u32);
__init[1].array_type = (0 as u32);
__init[1].tlv_type = (((16 as i32)) as u8);
__init[1].offset = (((1 as u64)) as u32);
__init[1].ei_array = (core::ptr::null_mut::<core::ffi::c_void>() as *const qmi_elem_info);
__init[2].data_type = (((9 as i32)) as u32);
__init[2].elem_len = (((16 as i32)) as u32);
__init[2].elem_size = (((40u64)) as u32);
__init[2].array_type = (((2 as i32)) as u32);
__init[2].tlv_type = (((16 as i32)) as u8);
__init[2].offset = (((4 as u64)) as u32);
__init[2].ei_array = (((((&raw mut (dfc_flow_status_info_type_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info);
__init[3].data_type = (((1 as i32)) as u32);
__init[3].elem_len = (((1 as i32)) as u32);
__init[3].elem_size = (((1u64)) as u32);
__init[3].array_type = (0 as u32);
__init[3].tlv_type = (((17 as i32)) as u8);
__init[3].offset = (((644 as u64)) as u32);
__init[3].ei_array = (core::ptr::null_mut::<core::ffi::c_void>() as *const qmi_elem_info);
__init[4].data_type = (((3 as i32)) as u32);
__init[4].elem_len = (((1 as i32)) as u32);
__init[4].elem_size = (((1u64)) as u32);
__init[4].array_type = (0 as u32);
__init[4].tlv_type = (((17 as i32)) as u8);
__init[4].offset = (((645 as u64)) as u32);
__init[4].ei_array = (core::ptr::null_mut::<core::ffi::c_void>() as *const qmi_elem_info);
__init[5].data_type = (((1 as i32)) as u32);
__init[5].elem_len = (((1 as i32)) as u32);
__init[5].elem_size = (((1u64)) as u32);
__init[5].array_type = (0 as u32);
__init[5].tlv_type = (((18 as i32)) as u8);
__init[5].offset = (((646 as u64)) as u32);
__init[5].ei_array = (core::ptr::null_mut::<core::ffi::c_void>() as *const qmi_elem_info);
__init[6].data_type = (((2 as i32)) as u32);
__init[6].elem_len = (((1 as i32)) as u32);
__init[6].elem_size = (((1u64)) as u32);
__init[6].array_type = (0 as u32);
__init[6].tlv_type = (((18 as i32)) as u8);
__init[6].offset = (((647 as u64)) as u32);
__init[6].ei_array = (core::ptr::null_mut::<core::ffi::c_void>() as *const qmi_elem_info);
__init[7].data_type = (((9 as i32)) as u32);
__init[7].elem_len = (((16 as i32)) as u32);
__init[7].elem_size = (((8u64)) as u32);
__init[7].array_type = (((2 as i32)) as u32);
__init[7].tlv_type = (((18 as i32)) as u8);
__init[7].offset = (((648 as u64)) as u32);
__init[7].ei_array = (((((&raw mut (dfc_ancillary_info_type_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info);
__init[8].data_type = (0 as u32);
__init[8].array_type = (0 as u32);
__init[8].tlv_type = (0 as u8);
__init } };
    pub static mut dfc_get_flow_status_req_msg_v01_ei: [qmi_elem_info; 4] = unsafe { { let mut __init: [qmi_elem_info; 4] = core::mem::zeroed();
__init[0].data_type = (((1 as i32)) as u32);
__init[0].elem_len = (((1 as i32)) as u32);
__init[0].elem_size = (((1u64)) as u32);
__init[0].array_type = (0 as u32);
__init[0].tlv_type = (((16 as i32)) as u8);
__init[0].offset = (0 as u32);
__init[0].ei_array = (core::ptr::null_mut::<core::ffi::c_void>() as *const qmi_elem_info);
__init[1].data_type = (((2 as i32)) as u32);
__init[1].elem_len = (((1 as i32)) as u32);
__init[1].elem_size = (((1u64)) as u32);
__init[1].array_type = (0 as u32);
__init[1].tlv_type = (((16 as i32)) as u8);
__init[1].offset = (((1 as u64)) as u32);
__init[1].ei_array = (core::ptr::null_mut::<core::ffi::c_void>() as *const qmi_elem_info);
__init[2].data_type = (((3 as i32)) as u32);
__init[2].elem_len = (((16 as i32)) as u32);
__init[2].elem_size = (((1u64)) as u32);
__init[2].array_type = (((2 as i32)) as u32);
__init[2].tlv_type = (((16 as i32)) as u8);
__init[2].offset = (((2 as u64)) as u32);
__init[2].ei_array = (core::ptr::null_mut::<core::ffi::c_void>() as *const qmi_elem_info);
__init[3].data_type = (0 as u32);
__init[3].array_type = (0 as u32);
__init[3].tlv_type = (0 as u8);
__init } };
    pub static mut dfc_get_flow_status_resp_msg_v01_ei: [qmi_elem_info; 5] = unsafe { { let mut __init: [qmi_elem_info; 5] = core::mem::zeroed();
__init[0].data_type = (((9 as i32)) as u32);
__init[0].elem_len = (((1 as i32)) as u32);
__init[0].elem_size = (((4u64)) as u32);
__init[0].array_type = (0 as u32);
__init[0].tlv_type = (((2 as i32)) as u8);
__init[0].offset = (0 as u32);
__init[0].ei_array = (((&raw const (qmi_response_type_v01_ei))) as *const qmi_elem_info);
__init[1].data_type = (((1 as i32)) as u32);
__init[1].elem_len = (((1 as i32)) as u32);
__init[1].elem_size = (((1u64)) as u32);
__init[1].array_type = (0 as u32);
__init[1].tlv_type = (((16 as i32)) as u8);
__init[1].offset = (((4 as u64)) as u32);
__init[1].ei_array = (core::ptr::null_mut::<core::ffi::c_void>() as *const qmi_elem_info);
__init[2].data_type = (((2 as i32)) as u32);
__init[2].elem_len = (((1 as i32)) as u32);
__init[2].elem_size = (((1u64)) as u32);
__init[2].array_type = (0 as u32);
__init[2].tlv_type = (((16 as i32)) as u8);
__init[2].offset = (((5 as u64)) as u32);
__init[2].ei_array = (core::ptr::null_mut::<core::ffi::c_void>() as *const qmi_elem_info);
__init[3].data_type = (((9 as i32)) as u32);
__init[3].elem_len = (((16 as i32)) as u32);
__init[3].elem_size = (((40u64)) as u32);
__init[3].array_type = (((2 as i32)) as u32);
__init[3].tlv_type = (((16 as i32)) as u8);
__init[3].offset = (((8 as u64)) as u32);
__init[3].ei_array = (((((&raw mut (dfc_flow_status_info_type_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info);
__init[4].data_type = (0 as u32);
__init[4].array_type = (0 as u32);
__init[4].tlv_type = (0 as u8);
__init } };
    pub static mut dfc_bearer_info_type_v01_ei: [qmi_elem_info; 5] = unsafe { { let mut __init: [qmi_elem_info; 5] = core::mem::zeroed();
__init[0].data_type = (((3 as i32)) as u32);
__init[0].elem_len = (((1 as i32)) as u32);
__init[0].elem_size = (((1u64)) as u32);
__init[0].array_type = (0 as u32);
__init[0].tlv_type = (0 as u8);
__init[0].offset = (0 as u32);
__init[0].ei_array = (core::ptr::null_mut::<core::ffi::c_void>() as *const qmi_elem_info);
__init[1].data_type = (((3 as i32)) as u32);
__init[1].elem_len = (((1 as i32)) as u32);
__init[1].elem_size = (((1u64)) as u32);
__init[1].array_type = (0 as u32);
__init[1].tlv_type = (0 as u8);
__init[1].offset = (((1 as u64)) as u32);
__init[1].ei_array = (core::ptr::null_mut::<core::ffi::c_void>() as *const qmi_elem_info);
__init[2].data_type = (((3 as i32)) as u32);
__init[2].elem_len = (((1 as i32)) as u32);
__init[2].elem_size = (((1u64)) as u32);
__init[2].array_type = (0 as u32);
__init[2].tlv_type = (0 as u8);
__init[2].offset = (((2 as u64)) as u32);
__init[2].ei_array = (core::ptr::null_mut::<core::ffi::c_void>() as *const qmi_elem_info);
__init[3].data_type = (((8 as i32)) as u32);
__init[3].elem_len = (((1 as i32)) as u32);
__init[3].elem_size = (((4u64)) as u32);
__init[3].array_type = (0 as u32);
__init[3].tlv_type = (0 as u8);
__init[3].offset = (((4 as u64)) as u32);
__init[3].ei_array = (core::ptr::null_mut::<core::ffi::c_void>() as *const qmi_elem_info);
__init[4].data_type = (0 as u32);
__init[4].array_type = (0 as u32);
__init[4].tlv_type = (0 as u8);
__init } };
    pub static mut dfc_tx_link_status_ind_v01_ei: [qmi_elem_info; 5] = unsafe { { let mut __init: [qmi_elem_info; 5] = core::mem::zeroed();
__init[0].data_type = (((3 as i32)) as u32);
__init[0].elem_len = (((1 as i32)) as u32);
__init[0].elem_size = (((1u64)) as u32);
__init[0].array_type = (0 as u32);
__init[0].tlv_type = (((1 as i32)) as u8);
__init[0].offset = (0 as u32);
__init[0].ei_array = (core::ptr::null_mut::<core::ffi::c_void>() as *const qmi_elem_info);
__init[1].data_type = (((1 as i32)) as u32);
__init[1].elem_len = (((1 as i32)) as u32);
__init[1].elem_size = (((1u64)) as u32);
__init[1].array_type = (0 as u32);
__init[1].tlv_type = (((16 as i32)) as u8);
__init[1].offset = (((1 as u64)) as u32);
__init[1].ei_array = (core::ptr::null_mut::<core::ffi::c_void>() as *const qmi_elem_info);
__init[2].data_type = (((2 as i32)) as u32);
__init[2].elem_len = (((1 as i32)) as u32);
__init[2].elem_size = (((1u64)) as u32);
__init[2].array_type = (0 as u32);
__init[2].tlv_type = (((16 as i32)) as u8);
__init[2].offset = (((2 as u64)) as u32);
__init[2].ei_array = (core::ptr::null_mut::<core::ffi::c_void>() as *const qmi_elem_info);
__init[3].data_type = (((9 as i32)) as u32);
__init[3].elem_len = (((16 as i32)) as u32);
__init[3].elem_size = (((8u64)) as u32);
__init[3].array_type = (((2 as i32)) as u32);
__init[3].tlv_type = (((16 as i32)) as u8);
__init[3].offset = (((4 as u64)) as u32);
__init[3].ei_array = (((((&raw mut (dfc_bearer_info_type_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info);
__init[4].data_type = (0 as u32);
__init[4].array_type = (0 as u32);
__init[4].tlv_type = (0 as u8);
__init } };
    pub static mut server_ops: qmi_ops = unsafe { { let mut __init: qmi_ops = core::mem::zeroed();
__init.new_server = Some(dfc_svc_arrive);
__init.del_server = Some(dfc_svc_exit);
__init } };
    pub static mut qmi_indication_handler: [qmi_msg_handler; 3] = unsafe { { let mut __init: [qmi_msg_handler; 3] = core::mem::zeroed();
__init[0].r#type = (((4 as i32)) as u32);
__init[0].msg_id = (((34 as i32)) as u32);
__init[0].ei = (((((&raw mut (dfc_flow_status_ind_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info);
__init[0].decoded_size = (776u64);
__init[0].r#fn = Some(dfc_clnt_ind_cb);
__init[1].r#type = (((4 as i32)) as u32);
__init[1].msg_id = (((36 as i32)) as u32);
__init[1].ei = (((((&raw mut (dfc_tx_link_status_ind_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info);
__init[1].decoded_size = (132u64);
__init[1].r#fn = Some(dfc_tx_link_status_ind_cb);
__init } };
}
use __globals::dfc_qos_id_type_v01_ei;
use __globals::dfc_flow_status_info_type_v01_ei;
use __globals::dfc_ancillary_info_type_v01_ei;
use __globals::dfc_bind_client_req_msg_v01_ei;
use __globals::dfc_bind_client_resp_msg_v01_ei;
use __globals::dfc_indication_register_req_msg_v01_ei;
use __globals::dfc_indication_register_resp_msg_v01_ei;
use __globals::dfc_flow_status_ind_v01_ei;
use __globals::dfc_get_flow_status_req_msg_v01_ei;
use __globals::dfc_get_flow_status_resp_msg_v01_ei;
use __globals::dfc_bearer_info_type_v01_ei;
use __globals::dfc_tx_link_status_ind_v01_ei;
use __globals::server_ops;
use __globals::qmi_indication_handler;

// source line 695
unsafe extern "C" fn dfc_bind_client_req(mut dfc_handle: *mut qmi_handle, mut ssctl: *mut sockaddr_qrtr, mut svc: *mut svc_info) -> i32 {
    let mut resp: *mut dfc_bind_client_resp_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dfc_bind_client_resp_msg_v01);
    let mut req: *mut dfc_bind_client_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dfc_bind_client_req_msg_v01);
    let mut txn: qmi_txn = core::mem::zeroed::<qmi_txn>();
    let mut ret: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        req = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((12u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((12u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut dfc_bind_client_req_msg_v01);
        if (!(!(req).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        resp = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((4u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((4u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut dfc_bind_client_resp_msg_v01);
        if (!(!(resp).is_null())) {
            kfree(((req) as *const core::ffi::c_void));
            return ((12 as i32)).wrapping_neg();
        }
        ret = qmi_txn_init(dfc_handle, (((&raw mut (txn))) as *mut qmi_txn), (((((&raw mut (dfc_bind_client_resp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((resp) as *mut core::ffi::c_void));
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013%s() Failed init for response, err: %d\n\0".as_ptr()) as *const u8), ((b"dfc_bind_client_req\0".as_ptr()) as *const u8), ret) };
            break '__lbl_out;
        }
        (*(req)).ep_id_valid = (((1 as i32)) as u8);
        ((*(req)).ep_id).ep_type = (((*(svc)).ep_type) as i32);
        ((*(req)).ep_id).iface_id = (*(svc)).iface_id;
        ret = ((qmi_send_request(dfc_handle, ssctl, (((&raw mut (txn))) as *mut qmi_txn), (32 as i32), (((11 as i32)) as u64), (((((&raw mut (dfc_bind_client_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((req) as *const core::ffi::c_void))) as i32);
        if ((ret) < ((0 as i32))) {
            qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
            { {
}
_printk(((b"\x013%s() Failed sending request, err: %d\n\0".as_ptr()) as *const u8), ((b"dfc_bind_client_req\0".as_ptr()) as *const u8), ret) };
            break '__lbl_out;
        }
        ret = qmi_txn_wait((((&raw mut (txn))) as *mut qmi_txn), msecs_to_jiffies((((1000 as i32)) as u32)));
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013%s() Response waiting failed, err: %d\n\0".as_ptr()) as *const u8), ((b"dfc_bind_client_req\0".as_ptr()) as *const u8), ret) };
        } else {
            if ((((((*(resp)).resp).result) as i32)) != ((0 as i32))) {
                { {
}
_printk(((b"\x013%s() Request rejected, result: %d, err: %d\n\0".as_ptr()) as *const u8), ((b"dfc_bind_client_req\0".as_ptr()) as *const u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32)) };
                ret = (((((*(resp)).resp).result) as i32)).wrapping_neg();
            }
        }
    } // label: out
    kfree(((resp) as *const core::ffi::c_void));
    kfree(((req) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 752
unsafe extern "C" fn dfc_indication_register_req(mut dfc_handle: *mut qmi_handle, mut ssctl: *mut sockaddr_qrtr, mut reg: u8) -> i32 {
    let mut resp: *mut dfc_indication_register_resp_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dfc_indication_register_resp_msg_v01);
    let mut req: *mut dfc_indication_register_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dfc_indication_register_req_msg_v01);
    let mut txn: qmi_txn = core::mem::zeroed::<qmi_txn>();
    let mut ret: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        req = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((4u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((4u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut dfc_indication_register_req_msg_v01);
        if (!(!(req).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        resp = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((4u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((4u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut dfc_indication_register_resp_msg_v01);
        if (!(!(resp).is_null())) {
            kfree(((req) as *const core::ffi::c_void));
            return ((12 as i32)).wrapping_neg();
        }
        ret = qmi_txn_init(dfc_handle, (((&raw mut (txn))) as *mut qmi_txn), (((((&raw mut (dfc_indication_register_resp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((resp) as *mut core::ffi::c_void));
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013%s() Failed init for response, err: %d\n\0".as_ptr()) as *const u8), ((b"dfc_indication_register_req\0".as_ptr()) as *const u8), ret) };
            break '__lbl_out;
        }
        (*(req)).report_flow_status_valid = (((1 as i32)) as u8);
        (*(req)).report_flow_status = reg;
        if (!((dfc_ps_ext) != 0)) {
            (*(req)).report_tx_link_status_valid = (((1 as i32)) as u8);
            (*(req)).report_tx_link_status = reg;
        }
        ret = ((qmi_send_request(dfc_handle, ssctl, (((&raw mut (txn))) as *mut qmi_txn), (1 as i32), (((8 as i32)) as u64), (((((&raw mut (dfc_indication_register_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((req) as *const core::ffi::c_void))) as i32);
        if ((ret) < ((0 as i32))) {
            qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
            { {
}
_printk(((b"\x013%s() Failed sending request, err: %d\n\0".as_ptr()) as *const u8), ((b"dfc_indication_register_req\0".as_ptr()) as *const u8), ret) };
            break '__lbl_out;
        }
        ret = qmi_txn_wait((((&raw mut (txn))) as *mut qmi_txn), msecs_to_jiffies((((1000 as i32)) as u32)));
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013%s() Response waiting failed, err: %d\n\0".as_ptr()) as *const u8), ((b"dfc_indication_register_req\0".as_ptr()) as *const u8), ret) };
        } else {
            if ((((((*(resp)).resp).result) as i32)) != ((0 as i32))) {
                { {
}
_printk(((b"\x013%s() Request rejected, result: %d, err: %d\n\0".as_ptr()) as *const u8), ((b"dfc_indication_register_req\0".as_ptr()) as *const u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32)) };
                ret = (((((*(resp)).resp).result) as i32)).wrapping_neg();
            }
        }
    } // label: out
    kfree(((resp) as *const core::ffi::c_void));
    kfree(((req) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 814
unsafe extern "C" fn dfc_get_flow_status_req(mut dfc_handle: *mut qmi_handle, mut ssctl: *mut sockaddr_qrtr, mut resp: *mut dfc_get_flow_status_resp_msg_v01) -> i32 {
    let mut req: *mut dfc_get_flow_status_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dfc_get_flow_status_req_msg_v01);
    let mut txn: *mut qmi_txn = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qmi_txn);
    let mut ret: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        req = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((18u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((18u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut dfc_get_flow_status_req_msg_v01);
        if (!(!(req).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        txn = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((72u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((72u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut qmi_txn);
        if (!(!(txn).is_null())) {
            kfree(((req) as *const core::ffi::c_void));
            return ((12 as i32)).wrapping_neg();
        }
        ret = qmi_txn_init(dfc_handle, txn, (((((&raw mut (dfc_get_flow_status_resp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((resp) as *mut core::ffi::c_void));
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013%s() Failed init for response, err: %d\n\0".as_ptr()) as *const u8), ((b"dfc_get_flow_status_req\0".as_ptr()) as *const u8), ret) };
            break '__lbl_out;
        }
        ret = ((qmi_send_request(dfc_handle, ssctl, txn, (35 as i32), (((20 as i32)) as u64), (((((&raw mut (dfc_get_flow_status_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((req) as *const core::ffi::c_void))) as i32);
        if ((ret) < ((0 as i32))) {
            qmi_txn_cancel(txn);
            { {
}
_printk(((b"\x013%s() Failed sending request, err: %d\n\0".as_ptr()) as *const u8), ((b"dfc_get_flow_status_req\0".as_ptr()) as *const u8), ret) };
            break '__lbl_out;
        }
        ret = qmi_txn_wait(txn, msecs_to_jiffies((((1000 as i32)) as u32)));
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013%s() Response waiting failed, err: %d\n\0".as_ptr()) as *const u8), ((b"dfc_get_flow_status_req\0".as_ptr()) as *const u8), ret) };
        } else {
            if ((((((*(resp)).resp).result) as i32)) != ((0 as i32))) {
                { {
}
_printk(((b"\x013%s() Request rejected, result: %d, err: %d\n\0".as_ptr()) as *const u8), ((b"dfc_get_flow_status_req\0".as_ptr()) as *const u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32)) };
                ret = (((((*(resp)).resp).result) as i32)).wrapping_neg();
            }
        }
    } // label: out
    kfree(((txn) as *const core::ffi::c_void));
    kfree(((req) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 867
unsafe extern "C" fn dfc_init_service(mut data: *mut dfc_qmi_data) -> i32 {
    let mut rc: i32 = dfc_bind_client_req((((&raw mut (*(data)).handle)) as *mut qmi_handle), (((&raw mut (*(data)).ssctl)) as *mut sockaddr_qrtr), (((&raw mut (*(data)).svc)) as *mut svc_info));
    if ((rc) < ((0 as i32))) {
        return rc;
    }
    return dfc_indication_register_req((((&raw mut (*(data)).handle)) as *mut qmi_handle), (((&raw mut (*(data)).ssctl)) as *mut sockaddr_qrtr), (((1 as i32)) as u8));
}

// source line 879
unsafe extern "C" fn dfc_send_ack(mut dev: *mut net_device, mut bearer_id: u8, mut seq: u16, mut mux_id: u8, mut r#type: u8) {
    let mut qos: *mut qos_info = ((rmnet_get_qos_pt(dev)) as *mut qos_info);
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut msg: *mut dfc_ack_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dfc_ack_cmd);
    let mut data_size: i32 = (((20u64)) as i32);
    let mut header_size: i32 = (((4u64)) as i32);
    if (!(!(qos).is_null())) {
        return;
    }
    if (dfc_qmap) != 0 {
        dfc_qmap_send_ack(qos, bearer_id, seq, r#type);
        return;
    }
    skb = alloc_skb(((data_size) as u32), (2080 as u32));
    if (!(!(skb).is_null())) {
        return;
    }
    msg = ((skb_put(skb, ((data_size) as u32))) as *mut dfc_ack_cmd);
    memset(((msg) as *mut core::ffi::c_void), (0 as i32), ((data_size) as u64));
    dfc_qmap_header::__bf_set_cd_bit((((&raw mut (*(msg)).header)) as *mut dfc_qmap_header), (((1 as i32)) as u8));
    ((*(msg)).header).mux_id = mux_id;
    ((*(msg)).header).pkt_len = ((((__fswab16(((((data_size).wrapping_sub(header_size))) as u16))) as i32)) as u16);
    (*(msg)).bearer_id = bearer_id;
    (*(msg)).command_name = (((4 as i32)) as u8);
    dfc_ack_cmd::__bf_set_cmd_type(((msg) as *mut dfc_ack_cmd), (0 as u8));
    (*(msg)).dfc_seq = ((((__fswab16(seq)) as i32)) as u16);
    dfc_ack_cmd::__bf_set_type(((msg) as *mut dfc_ack_cmd), r#type);
    dfc_ack_cmd::__bf_set_ver(((msg) as *mut dfc_ack_cmd), (((2 as i32)) as u8));
    (*(msg)).transaction_id = __fswab32((*(qos)).tran_num);
    (*(skb)).dev = (*(qos)).real_dev;
    (*(skb)).protocol = (((((((63744 as i32)) as u16)) as i32)) as u16);
    trace_dfc_qmap_cmd(mux_id, bearer_id, seq, r#type, (*(qos)).tran_num);
    { let __lp = ((&raw mut (*(qos)).tran_num)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    rmnet_map_tx_qmap_cmd(skb, (0 as u8), ((1 as i32)) != 0);
}

// source line 923
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfc_bearer_flow_ctl(mut dev: *mut net_device, mut bearer: *mut rmnet_bearer_map, mut qos: *mut qos_info) -> i32 {
    let mut enable: bool = ((if ((*(bearer)).grant_size) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
    if (((*(bearer)).ack_mq_idx) != ((((255 as i32)) as u32))) {
        qmi_rmnet_flow_control(dev, (*(bearer)).ack_mq_idx, (((((((enable) as i32)) != 0) || (((((*(bearer)).tcp_bidir) as i32)) != 0))) as i32));
    }
    qmi_rmnet_flow_control(dev, (*(bearer)).mq_idx, ((enable) as i32));
    if (((!(enable))) && (((((*(bearer)).ack_req) as i32)) != 0)) {
        dfc_send_ack(dev, (*(bearer)).bearer_id, (*(bearer)).seq, (*(qos)).mux_id, (((1 as i32)) as u8));
    }
    return (0 as i32);
}

// source line 952
unsafe extern "C" fn dfc_all_bearer_flow_ctl(mut dev: *mut net_device, mut qos: *mut qos_info, mut ack_req: u8, mut ancillary: u32, mut fc_info: *mut dfc_flow_status_info_type_v01) -> i32 {
    let mut bearer: *mut rmnet_bearer_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_bearer_map);
    {
        bearer = { {
}
((((((((*((((&raw mut (*(qos)).bearer_head)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_bearer_map) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut rmnet_bearer_map = { {
}
(((((((((*(bearer)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_bearer_map) }; bearer = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(bearer)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(qos)).bearer_head)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            (*(bearer)).grant_size = (*(fc_info)).num_bytes;
            (*(bearer)).grant_thresh = qmi_rmnet_grant_per((*(bearer)).grant_size);
            (*(bearer)).seq = (*(fc_info)).seq_num;
            (*(bearer)).ack_req = ack_req;
            (*(bearer)).tcp_bidir = (((ancillary) & ((((1 as i32)) as u32)))) != 0;
            (*(bearer)).last_grant = (*(fc_info)).num_bytes;
            (*(bearer)).last_seq = (*(fc_info)).seq_num;
            (*(bearer)).last_adjusted_grant = (*(fc_info)).num_bytes;
            dfc_bearer_flow_ctl(dev, bearer, qos);
        }
    }
    return (0 as i32);
}

// source line 975
unsafe extern "C" fn dfc_adjust_grant(mut bearer: *mut rmnet_bearer_map, mut fc_info: *mut dfc_flow_status_info_type_v01) -> u32 {
    let mut grant: u32 = 0 as u32;
    if (!(((*(fc_info)).rx_bytes_valid) != 0)) {
        return (*(fc_info)).num_bytes;
    }
    if (((*(bearer)).bytes_in_flight) > ((*(fc_info)).rx_bytes)) {
        { let __lp = ((&raw mut (*(bearer)).bytes_in_flight)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_sub((*(fc_info)).rx_bytes); *__lp = __nv; __nv };
    } else {
        (*(bearer)).bytes_in_flight = (0 as u32);
    }
    if (((*(fc_info)).num_bytes) > ((*(bearer)).bytes_in_flight)) {
        grant = (((*(fc_info)).num_bytes).wrapping_sub((*(bearer)).bytes_in_flight));
    } else {
        grant = (0 as u32);
    }
    trace_dfc_adjust_grant((*(fc_info)).mux_id, (*(fc_info)).bearer_id, (*(fc_info)).num_bytes, (*(fc_info)).rx_bytes, (*(bearer)).bytes_in_flight, grant);
    return grant;
}

// source line 1000
unsafe extern "C" fn dfc_update_fc_map(mut dev: *mut net_device, mut qos: *mut qos_info, mut ack_req: u8, mut ancillary: u32, mut fc_info: *mut dfc_flow_status_info_type_v01, mut is_query: bool) -> i32 {
    let mut itm: *mut rmnet_bearer_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_bearer_map);
    let mut rc: i32 = (0 as i32);
    let mut action: bool = ((0 as i32)) != 0;
    let mut adjusted_grant: u32 = 0 as u32;
    itm = qmi_rmnet_get_bearer_map(qos, (*(fc_info)).bearer_id);
    if core::hint::unlikely((((((!(!(itm).is_null()))) && ((!(is_query))))) && (((*(fc_info)).num_bytes) != 0))) {
        itm = qmi_rmnet_get_bearer_noref(qos, (*(fc_info)).bearer_id);
    }
    if !(itm).is_null() {
        if (((ancillary) & ((((2 as i32)) as u32)))) != 0 {
            (*(itm)).rat_switch = (!(((*(fc_info)).num_bytes) != 0));
        } else {
            if (*(itm)).rat_switch {
                return (0 as i32);
            }
        }
        if ((((((*(itm)).tx_off) as i32)) != 0) && ((((*(fc_info)).num_bytes) > ((0 as u32))))) {
            return (0 as i32);
        }
        if ((((((*(fc_info)).ll_status) as i32)) != 0) && (((((((*(itm)).ch_switch).current_ch) as i32)) != ((1 as i32))))) {
            ((*(itm)).ch_switch).current_ch = (((1 as i32)) as u8);
            ((*(itm)).ch_switch).auto_switched = ((1 as i32)) != 0;
            if (((*(itm)).mq_idx) < ((((16 as i32)) as u32))) {
                ((*((((&raw mut (*(qos)).mq)) as *mut mq_map)).wrapping_offset(((*(itm)).mq_idx) as isize))).is_ll_ch = ((1 as i32)) != 0;
            }
        }
        if (((dfc_qmap) != 0) && ((((is_query) as i32)) != 0)) {
            adjusted_grant = dfc_adjust_grant(itm, fc_info);
        } else {
            adjusted_grant = (*(fc_info)).num_bytes;
            (*(itm)).bytes_in_flight = (0 as u32);
        }
        if (((((((((*(itm)).grant_size) == ((0 as u32)))) && (((adjusted_grant) > ((0 as u32)))))) || ((((((*(itm)).grant_size) > ((0 as u32)))) && (((adjusted_grant) == ((0 as u32)))))))) || (((((((*(itm)).tcp_bidir) as i32)) ^ ((((((ancillary) & ((((1 as i32)) as u32)))) != 0) as i32)))) != 0)) {
            action = ((1 as i32)) != 0;
        }
        if (((((((dfc_qmap) != 0) && (((((*(itm)).ack_req) as i32)) != 0))) && ((!((ack_req) != 0))))) && (((*(itm)).grant_size) != 0)) {
            dfc_qmap_send_ack(qos, (*(itm)).bearer_id, (*(itm)).seq, (((1 as i32)) as u8));
        }
        (*(itm)).grant_size = adjusted_grant;
        if (((((dfc_qmap) != 0) && ((((is_query) as i32)) != 0))) && ((((*(itm)).grant_size) < ({ let __a: u32 = (*(fc_info)).num_bytes; let __b: u32 = (((5 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })))) {
            (*(itm)).grant_thresh = (*(itm)).grant_size;
            qmi_rmnet_watchdog_add(itm);
        } else {
            (*(itm)).grant_thresh = qmi_rmnet_grant_per((*(itm)).grant_size);
            qmi_rmnet_watchdog_remove(itm);
        }
        (*(itm)).seq = (*(fc_info)).seq_num;
        (*(itm)).ack_req = ack_req;
        (*(itm)).tcp_bidir = (((ancillary) & ((((1 as i32)) as u32)))) != 0;
        (*(itm)).last_grant = (*(fc_info)).num_bytes;
        (*(itm)).last_seq = (*(fc_info)).seq_num;
        (*(itm)).last_adjusted_grant = adjusted_grant;
        if action {
            rc = dfc_bearer_flow_ctl(dev, itm, qos);
        }
    }
    return rc;
}

// source line 1089
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfc_do_burst_flow_control(mut dfc: *mut dfc_qmi_data, mut ind: *mut dfc_flow_status_ind_msg_v01, mut is_query: bool) {
    let mut dev: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    let mut qos: *mut qos_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qos_info);
    let mut flow_status: *mut dfc_flow_status_info_type_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dfc_flow_status_info_type_v01);
    let mut ai: *mut dfc_ancillary_info_type_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dfc_ancillary_info_type_v01);
    let mut ack_req: u8 = 0 as u8;
    let mut ancillary: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    '__lbl_clean_out: {
        ack_req = (((if ((((*(ind)).eod_ack_reqd_valid) as i32)) != 0 { (((*(ind)).eod_ack_reqd) as i32) } else { (0 as i32) })) as u8);
        rcu_read_lock();
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((*(ind)).flow_status_len) as i32)))) { break '__kf_loop_1; }
                flow_status = (((((((&raw mut (*(ind)).flow_status)) as *mut dfc_flow_status_info_type_v01)).wrapping_offset((i) as isize))) as *mut dfc_flow_status_info_type_v01);
                ancillary = (0 as u32);
                if ((*(ind)).ancillary_info_valid) != 0 {
                    {
                        j = (0 as i32);
                        let mut __kf_first_2: bool = true;
                        '__kf_loop_2: loop {
                            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                            if !(((j) < ((((*(ind)).ancillary_info_len) as i32)))) { break '__kf_loop_2; }
                            ai = (((((((&raw mut (*(ind)).ancillary_info)) as *mut dfc_ancillary_info_type_v01)).wrapping_offset((j) as isize))) as *mut dfc_ancillary_info_type_v01);
                            if (((((((*(ai)).mux_id) as i32)) == ((((*(flow_status)).mux_id) as i32)))) && ((((((*(ai)).bearer_id) as i32)) == ((((*(flow_status)).bearer_id) as i32))))) {
                                ancillary = (*(ai)).reserved;
                                break '__kf_loop_2;
                            }
                        }
                    }
                }
                trace_dfc_flow_ind((*(dfc)).index, i, (*(flow_status)).mux_id, (*(flow_status)).bearer_id, (*(flow_status)).num_bytes, (*(flow_status)).seq_num, ack_req, ancillary);
                dev = rmnet_get_rmnet_dev((*(dfc)).rmnet_port, (*(flow_status)).mux_id);
                if (!(!(dev).is_null())) {
                    break '__lbl_clean_out;
                }
                qos = ((rmnet_get_qos_pt(dev)) as *mut qos_info);
                if (!(!(qos).is_null())) {
                    continue '__kf_loop_1;
                }
                spin_lock_bh((((&raw mut (*(qos)).qos_lock)) as *mut spinlock));
                if qmi_rmnet_ignore_grant((*(dfc)).rmnet_port) {
                    if ((*(flow_status)).num_bytes) != 0 {
                        (*(flow_status)).num_bytes = (((1 as i32)) as u32);
                        (*(flow_status)).seq_num = (0 as u16);
                        (*(flow_status)).rx_bytes_valid = (((1 as i32)) as u8);
                        (*(flow_status)).rx_bytes = (4294967295 as u32);
                    } else {
                        spin_unlock_bh((((&raw mut (*(qos)).qos_lock)) as *mut spinlock));
                        continue '__kf_loop_1;
                    }
                }
                if core::hint::unlikely((((((*(flow_status)).bearer_id) as i32)) == ((255 as i32)))) {
                    dfc_all_bearer_flow_ctl(dev, qos, ack_req, ancillary, flow_status);
                } else {
                    dfc_update_fc_map(dev, qos, ack_req, ancillary, flow_status, is_query);
                }
                spin_unlock_bh((((&raw mut (*(qos)).qos_lock)) as *mut spinlock));
            }
        }
    } // label: clean_out
    rcu_read_unlock();
}

// source line 1166
unsafe extern "C" fn dfc_update_tx_link_status(mut dev: *mut net_device, mut qos: *mut qos_info, mut tx_status: u8, mut binfo: *mut dfc_bearer_info_type_v01) {
    let mut itm: *mut rmnet_bearer_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_bearer_map);
    itm = qmi_rmnet_get_bearer_map(qos, (*(binfo)).bearer_id);
    if (!(!(itm).is_null())) {
        return;
    }
    if (((((*(itm)).tx_off) as i32)) == ((((!((tx_status) != 0))) as i32))) {
        return;
    }
    if ((((*(itm)).grant_size) != 0) && ((!((tx_status) != 0)))) {
        (*(itm)).grant_size = (0 as u32);
        (*(itm)).tcp_bidir = ((0 as i32)) != 0;
        (*(itm)).bytes_in_flight = (0 as u32);
        qmi_rmnet_watchdog_remove(itm);
        dfc_bearer_flow_ctl(dev, itm, qos);
    } else {
        if (((((((*(itm)).grant_size) == ((0 as u32)))) && ((((tx_status) as i32)) != 0))) && ((!((*(itm)).rat_switch)))) {
            (*(itm)).grant_size = (((1 as i32)) as u32);
            (*(itm)).grant_thresh = qmi_rmnet_grant_per((((1 as i32)) as u32));
            (*(itm)).seq = (0 as u16);
            (*(itm)).ack_req = (0 as u8);
            dfc_bearer_flow_ctl(dev, itm, qos);
        }
    }
    (*(itm)).tx_off = (!((tx_status) != 0));
}

// source line 1197
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfc_handle_tx_link_status_ind(mut dfc: *mut dfc_qmi_data, mut ind: *mut dfc_tx_link_status_ind_msg_v01) {
    let mut dev: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    let mut qos: *mut qos_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qos_info);
    let mut bearer_info: *mut dfc_bearer_info_type_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dfc_bearer_info_type_v01);
    let mut i: i32 = 0 as i32;
    '__lbl_clean_out: {
        rcu_read_lock();
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((*(ind)).bearer_info_len) as i32)))) { break '__kf_loop_1; }
                bearer_info = (((((((&raw mut (*(ind)).bearer_info)) as *mut dfc_bearer_info_type_v01)).wrapping_offset((i) as isize))) as *mut dfc_bearer_info_type_v01);
                trace_dfc_tx_link_status_ind((*(dfc)).index, i, (*(ind)).tx_status, (*(bearer_info)).mux_id, (*(bearer_info)).bearer_id);
                dev = rmnet_get_rmnet_dev((*(dfc)).rmnet_port, (*(bearer_info)).mux_id);
                if (!(!(dev).is_null())) {
                    break '__lbl_clean_out;
                }
                qos = ((rmnet_get_qos_pt(dev)) as *mut qos_info);
                if (!(!(qos).is_null())) {
                    continue '__kf_loop_1;
                }
                spin_lock_bh((((&raw mut (*(qos)).qos_lock)) as *mut spinlock));
                dfc_update_tx_link_status(dev, qos, (*(ind)).tx_status, bearer_info);
                spin_unlock_bh((((&raw mut (*(qos)).qos_lock)) as *mut spinlock));
            }
        }
    } // label: clean_out
    rcu_read_unlock();
}

// source line 1236
unsafe extern "C" fn dfc_qmi_ind_work(mut work: *mut work_struct) {
    let mut dfc: *mut dfc_qmi_data = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((336 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dfc_qmi_data) };
    let mut svc_ind: *mut dfc_svc_ind = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dfc_svc_ind);
    let mut flags: u64 = 0 as u64;
    if (!(!(dfc).is_null())) {
        return;
    }
    local_bh_disable();
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            {
                {
                    (1 as i32);
                    flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(dfc)).qmi_ind_lock)) as *mut spinlock)));
                }
                {
                }
                {
                }
            }
            svc_ind = { let mut head__: *mut list_head = (((&raw mut (*(dfc)).qmi_ind_q)) as *mut list_head);
let mut pos__: *mut list_head = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(head__)).next)) as *mut *mut list_head)) as *const *mut list_head)) as *const *mut list_head) };
(if ((pos__) != (head__)) { { {
}
(((((((pos__) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dfc_svc_ind) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut dfc_svc_ind) }) };
            if !(svc_ind).is_null() {
                list_del((((&raw mut (*(svc_ind)).list)) as *mut list_head));
            }
            spin_unlock_irqrestore((((&raw mut (*(dfc)).qmi_ind_lock)) as *mut spinlock), flags);
            if (!(!(svc_ind).is_null())) {
                break '__kf_loop_1;
            }
            if (!(((*(dfc)).restart_state) != 0)) {
                if (((((*(svc_ind)).msg_id) as i32)) == ((34 as i32))) {
                    dfc_do_burst_flow_control(dfc, (((&raw mut ((*(svc_ind)).d).dfc_info)) as *mut dfc_flow_status_ind_msg_v01), ((0 as i32)) != 0);
                } else {
                    if (((((*(svc_ind)).msg_id) as i32)) == ((36 as i32))) {
                        dfc_handle_tx_link_status_ind(dfc, (((&raw mut ((*(svc_ind)).d).tx_status)) as *mut dfc_tx_link_status_ind_msg_v01));
                    }
                }
            }
            kfree(((svc_ind) as *const core::ffi::c_void));
        }
        if !(((1 as i32)) != 0) { break '__kf_loop_1; }
    }
    local_bh_enable();
    qmi_rmnet_set_dl_msg_active((*(dfc)).rmnet_port);
}

// source line 1277
unsafe extern "C" fn dfc_clnt_ind_cb(mut qmi: *mut qmi_handle, mut sq: *mut sockaddr_qrtr, mut txn: *mut qmi_txn, mut data: *const core::ffi::c_void) {
    let mut dfc: *mut dfc_qmi_data = { {
}
(((((((qmi) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dfc_qmi_data) };
    let mut ind_msg: *mut dfc_flow_status_ind_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dfc_flow_status_ind_msg_v01);
    let mut svc_ind: *mut dfc_svc_ind = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dfc_svc_ind);
    let mut flags: u64 = 0 as u64;
    if ((qmi) != ((((&raw mut (*(dfc)).handle)) as *mut qmi_handle))) {
        return;
    }
    ind_msg = ((data) as *mut dfc_flow_status_ind_msg_v01);
    if ((*(ind_msg)).flow_status_valid) != 0 {
        if (((((*(ind_msg)).flow_status_len) as i32)) > ((16 as i32))) {
            { {
}
_printk(((b"\x013%s() Invalid fc info len: %d\n\0".as_ptr()) as *const u8), ((b"dfc_clnt_ind_cb\0".as_ptr()) as *const u8), (((*(ind_msg)).flow_status_len) as i32)) };
            return;
        }
        svc_ind = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((800u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((800u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut dfc_svc_ind);
        if (!(!(svc_ind).is_null())) {
            return;
        }
        (*(svc_ind)).msg_id = (((34 as i32)) as u16);
        memcpy((((((&raw mut ((*(svc_ind)).d).dfc_info)) as *mut dfc_flow_status_ind_msg_v01)) as *mut core::ffi::c_void), ((ind_msg) as *const core::ffi::c_void), (776u64));
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(dfc)).qmi_ind_lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        list_add_tail((((&raw mut (*(svc_ind)).list)) as *mut list_head), (((&raw mut (*(dfc)).qmi_ind_q)) as *mut list_head));
        spin_unlock_irqrestore((((&raw mut (*(dfc)).qmi_ind_lock)) as *mut spinlock), flags);
        queue_work((*(dfc)).dfc_wq, (((&raw mut (*(dfc)).qmi_ind_work)) as *mut work_struct));
    }
}

// source line 1312
unsafe extern "C" fn dfc_tx_link_status_ind_cb(mut qmi: *mut qmi_handle, mut sq: *mut sockaddr_qrtr, mut txn: *mut qmi_txn, mut data: *const core::ffi::c_void) {
    let mut dfc: *mut dfc_qmi_data = { {
}
(((((((qmi) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dfc_qmi_data) };
    let mut ind_msg: *mut dfc_tx_link_status_ind_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dfc_tx_link_status_ind_msg_v01);
    let mut svc_ind: *mut dfc_svc_ind = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dfc_svc_ind);
    let mut flags: u64 = 0 as u64;
    if ((qmi) != ((((&raw mut (*(dfc)).handle)) as *mut qmi_handle))) {
        return;
    }
    ind_msg = ((data) as *mut dfc_tx_link_status_ind_msg_v01);
    if ((*(ind_msg)).bearer_info_valid) != 0 {
        if (((((*(ind_msg)).bearer_info_len) as i32)) > ((16 as i32))) {
            { {
}
_printk(((b"\x013%s() Invalid bearer info len: %d\n\0".as_ptr()) as *const u8), ((b"dfc_tx_link_status_ind_cb\0".as_ptr()) as *const u8), (((*(ind_msg)).bearer_info_len) as i32)) };
            return;
        }
        svc_ind = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((800u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((800u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut dfc_svc_ind);
        if (!(!(svc_ind).is_null())) {
            return;
        }
        (*(svc_ind)).msg_id = (((36 as i32)) as u16);
        memcpy((((((&raw mut ((*(svc_ind)).d).tx_status)) as *mut dfc_tx_link_status_ind_msg_v01)) as *mut core::ffi::c_void), ((ind_msg) as *const core::ffi::c_void), (132u64));
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(dfc)).qmi_ind_lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        list_add_tail((((&raw mut (*(svc_ind)).list)) as *mut list_head), (((&raw mut (*(dfc)).qmi_ind_q)) as *mut list_head));
        spin_unlock_irqrestore((((&raw mut (*(dfc)).qmi_ind_lock)) as *mut spinlock), flags);
        queue_work((*(dfc)).dfc_wq, (((&raw mut (*(dfc)).qmi_ind_work)) as *mut work_struct));
    }
}

// source line 1348
unsafe extern "C" fn dfc_svc_init(mut work: *mut work_struct) {
    let mut rc: i32 = (0 as i32);
    let mut data: *mut dfc_qmi_data = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dfc_qmi_data) };
    let mut qmi: *mut qmi_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qmi_info);
    if (((*(data)).restart_state) == ((1 as i32))) {
        return;
    }
    rc = dfc_init_service(data);
    if ((rc) < ((0 as i32))) {
        { {
}
_printk(((b"\x013%s Failed to init service, err[%d]\n\0".as_ptr()) as *const u8), ((b"dfc_svc_init\0".as_ptr()) as *const u8), rc) };
        return;
    }
    if (((*(data)).restart_state) == ((1 as i32))) {
        return;
    }
    '__kf_loop_1: while (!((rtnl_trylock()) != 0)) {
        if (!(((*(data)).restart_state) != 0)) {
            { __might_resched(((b"dfc_qmi.c\0".as_ptr()) as *const u8), (1368 as i32), (0 as u32));
_cond_resched() };
        } else {
            return;
        }
    }
    qmi = ((rmnet_get_qmi_pt((*(data)).rmnet_port)) as *mut qmi_info);
    if (!(!(qmi).is_null())) {
        rtnl_unlock();
        return;
    }
    (*((((&raw mut (*(qmi)).dfc_pending)) as *mut *mut core::ffi::c_void)).wrapping_offset(((*(data)).index) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (*((((&raw mut (*(qmi)).dfc_clients)) as *mut *mut core::ffi::c_void)).wrapping_offset(((*(data)).index) as isize)) = ((data) as *mut core::ffi::c_void);
    trace_dfc_client_state_up((*(data)).index, ((*(data)).svc).instance, ((*(data)).svc).ep_type, ((*(data)).svc).iface_id);
    rtnl_unlock();
    { {
}
_printk(((b"\x016Connection established with the DFC Service\n\0".as_ptr()) as *const u8)) };
}

// source line 1390
unsafe extern "C" fn dfc_svc_arrive(mut qmi: *mut qmi_handle, mut svc: *mut qmi_service) -> i32 {
    let mut data: *mut dfc_qmi_data = { {
}
(((((((qmi) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dfc_qmi_data) };
    ((*(data)).ssctl).sq_family = (((42 as i32)) as u16);
    ((*(data)).ssctl).sq_node = (*(svc)).node;
    ((*(data)).ssctl).sq_port = (*(svc)).port;
    queue_work((*(data)).dfc_wq, (((&raw mut (*(data)).svc_arrive)) as *mut work_struct));
    return (0 as i32);
}

// source line 1404
unsafe extern "C" fn dfc_svc_exit(mut qmi: *mut qmi_handle, mut svc: *mut qmi_service) {
    let mut data: *mut dfc_qmi_data = { {
}
(((((((qmi) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dfc_qmi_data) };
    if (!(!(data).is_null())) {
        (0 as i32);
    }
}

// source line 1436
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfc_qmi_client_init(mut port: *mut core::ffi::c_void, mut index: i32, mut psvc: *mut svc_info, mut qmi: *mut qmi_info) -> i32 {
    let mut data: *mut dfc_qmi_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dfc_qmi_data);
    let mut rc: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__3: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_err0: {
        '__lbl_err1: {
            '__lbl_err2: {
                rc = ((12 as i32)).wrapping_neg();
                if (((!(!(port).is_null()))) || ((!(!(qmi).is_null())))) {
                    return ((22 as i32)).wrapping_neg();
                }
                data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((400u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((400u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut dfc_qmi_data);
                if (!(!(data).is_null())) {
                    return ((12 as i32)).wrapping_neg();
                }
                (*(data)).rmnet_port = port;
                (*(data)).index = index;
                (*(data)).restart_state = (0 as i32);
                memcpy((((((&raw mut (*(data)).svc)) as *mut svc_info)) as *mut core::ffi::c_void), ((psvc) as *const core::ffi::c_void), (12u64));
                {
                    {
                        __init_work((((&raw mut (*(data)).qmi_ind_work)) as *mut work_struct), (0 as i32));
                        (*((((&raw mut (*(data)).qmi_ind_work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                        INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(data)).qmi_ind_work)) as *mut work_struct))).entry)) as *mut list_head));
                        (*((((&raw mut (*(data)).qmi_ind_work)) as *mut work_struct))).func = Some(dfc_qmi_ind_work);
                    }
                }
                INIT_LIST_HEAD((((&raw mut (*(data)).qmi_ind_q)) as *mut list_head));
                {
                    spinlock_check((((&raw mut (*(data)).qmi_ind_lock)) as *mut spinlock));
                    (*((((&raw mut (*(data)).qmi_ind_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
                }
                (*(data)).dfc_wq = { { let mut _res__1: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = alloc_workqueue_noprof(((b"%s\0".as_ptr()) as *const u8), (((393226 as i32)) as u32), (1 as i32), ((b"dfc_wq\0".as_ptr()) as *mut u8));
    {
    }
} else {
    _res__1 = alloc_workqueue_noprof(((b"%s\0".as_ptr()) as *const u8), (((393226 as i32)) as u32), (1 as i32), ((b"dfc_wq\0".as_ptr()) as *mut u8));
}
_res__1 } };
                if (!(!((*(data)).dfc_wq).is_null())) {
                    { {
}
_printk(((b"\x013%s Could not create workqueue\n\0".as_ptr()) as *const u8), ((b"dfc_qmi_client_init\0".as_ptr()) as *const u8)) };
                    break '__lbl_err0;
                }
                {
                    {
                        __init_work((((&raw mut (*(data)).svc_arrive)) as *mut work_struct), (0 as i32));
                        (*((((&raw mut (*(data)).svc_arrive)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                        INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(data)).svc_arrive)) as *mut work_struct))).entry)) as *mut list_head));
                        (*((((&raw mut (*(data)).svc_arrive)) as *mut work_struct))).func = Some(dfc_svc_init);
                    }
                }
                rc = qmi_handle_init((((&raw mut (*(data)).handle)) as *mut qmi_handle), (((543 as i32)) as u64), (((((&raw mut (server_ops))) as *mut qmi_ops)) as *const qmi_ops), (((((&raw mut (qmi_indication_handler))) as *mut qmi_msg_handler)) as *const qmi_msg_handler));
                if ((rc) < ((0 as i32))) {
                    { {
}
_printk(((b"\x013%s: failed qmi_handle_init - rc[%d]\n\0".as_ptr()) as *const u8), ((b"dfc_qmi_client_init\0".as_ptr()) as *const u8), rc) };
                    break '__lbl_err1;
                }
                rc = qmi_add_lookup((((&raw mut (*(data)).handle)) as *mut qmi_handle), (((78 as i32)) as u32), (((1 as i32)) as u32), (*(psvc)).instance);
                if ((rc) < ((0 as i32))) {
                    { {
}
_printk(((b"\x013%s: failed qmi_add_lookup - rc[%d]\n\0".as_ptr()) as *const u8), ((b"dfc_qmi_client_init\0".as_ptr()) as *const u8), rc) };
                    break '__lbl_err2;
                }
                (*((((&raw mut (*(qmi)).dfc_pending)) as *mut *mut core::ffi::c_void)).wrapping_offset((index) as isize)) = ((data) as *mut core::ffi::c_void);
                return (0 as i32);
            } // label: err2
            qmi_handle_release((((&raw mut (*(data)).handle)) as *mut qmi_handle));
        } // label: err1
        destroy_workqueue((*(data)).dfc_wq);
    } // label: err0
    kfree(((data) as *const core::ffi::c_void));
    return rc;
    0 as i32
}

// source line 1494
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfc_qmi_client_exit(mut dfc_data: *mut core::ffi::c_void) {
    let mut data: *mut dfc_qmi_data = ((dfc_data) as *mut dfc_qmi_data);
    if (!(!(data).is_null())) {
        { {
}
_printk(((b"\x013%s() data is null\n\0".as_ptr()) as *const u8), ((b"dfc_qmi_client_exit\0".as_ptr()) as *const u8)) };
        return;
    }
    (*(data)).restart_state = (1 as i32);
    trace_dfc_client_state_down((*(data)).index, (0 as i32));
    qmi_handle_release((((&raw mut (*(data)).handle)) as *mut qmi_handle));
    drain_workqueue((*(data)).dfc_wq);
    destroy_workqueue((*(data)).dfc_wq);
    kfree(((data) as *const core::ffi::c_void));
}

// source line 1512
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfc_qmi_burst_check(mut dev: *mut net_device, mut qos: *mut qos_info, mut ip_type: i32, mut mark: u32, mut len: u32) {
    let mut bearer: *mut rmnet_bearer_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_bearer_map);
    let mut itm: *mut rmnet_flow_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_flow_map);
    let mut start_grant: u32 = 0 as u32;
    '__lbl_out: {
        bearer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_bearer_map);
        spin_lock_bh((((&raw mut (*(qos)).qos_lock)) as *mut spinlock));
        itm = qmi_rmnet_get_flow_map(qos, mark, ip_type);
        if core::hint::likely(!(itm).is_null()) {
            bearer = (*(itm)).bearer;
        }
        if core::hint::unlikely((!(!(bearer).is_null()))) {
            break '__lbl_out;
        }
        trace_dfc_flow_check((((((&raw mut (*(dev)).name)) as *mut u8)) as *const u8), (*(bearer)).bearer_id, len, mark, (*(bearer)).grant_size);
        { let __lp = ((&raw mut (*(bearer)).bytes_in_flight)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(len); *__lp = __nv; __nv };
        if (!(((*(bearer)).grant_size) != 0)) {
            break '__lbl_out;
        }
        start_grant = (*(bearer)).grant_size;
        if ((len) >= ((*(bearer)).grant_size)) {
            (*(bearer)).grant_size = (0 as u32);
        } else {
            { let __lp = ((&raw mut (*(bearer)).grant_size)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_sub(len); *__lp = __nv; __nv };
        }
        if ((((start_grant) > ((*(bearer)).grant_thresh))) && ((((*(bearer)).grant_size) <= ((*(bearer)).grant_thresh)))) {
            dfc_send_ack(dev, (*(bearer)).bearer_id, (*(bearer)).seq, (*(qos)).mux_id, (((2 as i32)) as u8));
        }
        if (!(((*(bearer)).grant_size) != 0)) {
            dfc_bearer_flow_ctl(dev, bearer, qos);
        }
    } // label: out
    spin_unlock_bh((((&raw mut (*(qos)).qos_lock)) as *mut spinlock));
}

// source line 1557
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfc_qmi_query_flow(mut dfc_data: *mut core::ffi::c_void) {
    let mut data: *mut dfc_qmi_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dfc_qmi_data);
    let mut resp: *mut dfc_get_flow_status_resp_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dfc_get_flow_status_resp_msg_v01);
    let mut svc_ind: *mut dfc_svc_ind = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dfc_svc_ind);
    let mut rc: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_done: {
        data = ((dfc_data) as *mut dfc_qmi_data);
        resp = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((648u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((648u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut dfc_get_flow_status_resp_msg_v01);
        if (!(!(resp).is_null())) {
            return;
        }
        svc_ind = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((800u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((800u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut dfc_svc_ind);
        if (!(!(svc_ind).is_null())) {
            kfree(((resp) as *const core::ffi::c_void));
            return;
        }
        if (!(!(data).is_null())) {
            break '__lbl_done;
        }
        rc = dfc_get_flow_status_req((((&raw mut (*(data)).handle)) as *mut qmi_handle), (((&raw mut (*(data)).ssctl)) as *mut sockaddr_qrtr), resp);
        if ((((((((rc) < ((0 as i32)))) || ((!(((*(resp)).flow_status_valid) != 0))))) || ((((((*(resp)).flow_status_len) as i32)) < ((1 as i32)))))) || ((((((*(resp)).flow_status_len) as i32)) > ((16 as i32))))) {
            break '__lbl_done;
        }
        (((*(svc_ind)).d).dfc_info).flow_status_valid = (*(resp)).flow_status_valid;
        (((*(svc_ind)).d).dfc_info).flow_status_len = (*(resp)).flow_status_len;
        memcpy((((((&raw mut (((*(svc_ind)).d).dfc_info).flow_status)) as *mut [dfc_flow_status_info_type_v01; 16])) as *mut core::ffi::c_void), (((((&raw mut (*(resp)).flow_status)) as *mut dfc_flow_status_info_type_v01)) as *const core::ffi::c_void), (((40u64)).wrapping_mul((((*(resp)).flow_status_len) as u64))));
        dfc_do_burst_flow_control(data, (((&raw mut ((*(svc_ind)).d).dfc_info)) as *mut dfc_flow_status_ind_msg_v01), ((1 as i32)) != 0);
    } // label: done
    kfree(((svc_ind) as *const core::ffi::c_void));
    kfree(((resp) as *const core::ffi::c_void));
}

