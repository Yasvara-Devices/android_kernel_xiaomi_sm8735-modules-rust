// ===========================================================================
// LAYER 1: Module Core Logic — qmi
// Source: qcom/opensource/wlan/platform/cnss2/qmi.c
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
    pub static mut qmi_wlfw_msg_handlers: [qmi_msg_handler; 14] = unsafe { { let mut __init: [qmi_msg_handler; 14] = core::mem::zeroed();
__init[0].r#type = (((4 as i32)) as u32);
__init[0].msg_id = (((53 as i32)) as u32);
__init[0].ei = (((((&raw mut (wlfw_request_mem_ind_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info);
__init[0].decoded_size = (2504u64);
__init[0].r#fn = Some(cnss_wlfw_request_mem_ind_cb);
__init[1].r#type = (((4 as i32)) as u32);
__init[1].msg_id = (((55 as i32)) as u32);
__init[1].ei = (((((&raw mut (wlfw_fw_mem_ready_ind_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info);
__init[1].decoded_size = (1u64);
__init[1].r#fn = Some(cnss_wlfw_fw_mem_ready_ind_cb);
__init[2].r#type = (((4 as i32)) as u32);
__init[2].msg_id = (((33 as i32)) as u32);
__init[2].ei = (((((&raw mut (wlfw_fw_ready_ind_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info);
__init[2].decoded_size = (1u64);
__init[2].r#fn = Some(cnss_wlfw_fw_ready_ind_cb);
__init[3].r#type = (((4 as i32)) as u32);
__init[3].msg_id = (((56 as i32)) as u32);
__init[3].ei = (((((&raw mut (wlfw_fw_init_done_ind_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info);
__init[3].decoded_size = (24u64);
__init[3].r#fn = Some(cnss_wlfw_fw_init_done_ind_cb);
__init[4].r#type = (((4 as i32)) as u32);
__init[4].msg_id = (((44 as i32)) as u32);
__init[4].ei = (((((&raw mut (wlfw_pin_connect_result_ind_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info);
__init[4].decoded_size = (24u64);
__init[4].r#fn = Some(cnss_wlfw_pin_result_ind_cb);
__init[5].r#type = (((4 as i32)) as u32);
__init[5].msg_id = (((62 as i32)) as u32);
__init[5].ei = (((((&raw mut (wlfw_cal_done_ind_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info);
__init[5].decoded_size = (16u64);
__init[5].r#fn = Some(cnss_wlfw_cal_done_ind_cb);
__init[6].r#type = (((4 as i32)) as u32);
__init[6].msg_id = (((63 as i32)) as u32);
__init[6].ei = (((((&raw mut (wlfw_qdss_trace_req_mem_ind_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info);
__init[6].decoded_size = (2504u64);
__init[6].r#fn = Some(cnss_wlfw_qdss_trace_req_mem_ind_cb);
__init[7].r#type = (((4 as i32)) as u32);
__init[7].msg_id = (((65 as i32)) as u32);
__init[7].ei = (((((&raw mut (wlfw_qdss_trace_save_ind_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info);
__init[7].decoded_size = (1288u64);
__init[7].r#fn = Some(cnss_wlfw_fw_mem_file_save_ind_cb);
__init[8].r#type = (((4 as i32)) as u32);
__init[8].msg_id = (((70 as i32)) as u32);
__init[8].ei = (((((&raw mut (wlfw_qdss_trace_free_ind_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info);
__init[8].decoded_size = (1256u64);
__init[8].r#fn = Some(cnss_wlfw_qdss_trace_free_ind_cb);
__init[9].r#type = (((4 as i32)) as u32);
__init[9].msg_id = (((75 as i32)) as u32);
__init[9].ei = (((((&raw mut (wlfw_respond_get_info_ind_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info);
__init[9].decoded_size = (6160u64);
__init[9].r#fn = Some(cnss_wlfw_respond_get_info_ind_cb);
__init[10].r#type = (((4 as i32)) as u32);
__init[10].msg_id = (((81 as i32)) as u32);
__init[10].ei = (((((&raw mut (wlfw_wfc_call_twt_config_ind_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info);
__init[10].decoded_size = (40u64);
__init[10].r#fn = Some(cnss_wlfw_process_twt_cfg_ind);
__init[11].r#type = (((4 as i32)) as u32);
__init[11].msg_id = (((97 as i32)) as u32);
__init[11].ei = (((((&raw mut (wlfw_driver_async_data_ind_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info);
__init[11].decoded_size = (6152u64);
__init[11].r#fn = Some(cnss_wlfw_driver_async_data_ind_cb);
__init[12].r#type = (((4 as i32)) as u32);
__init[12].msg_id = (((100 as i32)) as u32);
__init[12].ei = (((((&raw mut (wlfw_xo_trim_ind_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info);
__init[12].decoded_size = (1u64);
__init[12].r#fn = Some(cnss_wlfw_xo_trim_ind_cb);
__init } };
    pub static mut qmi_wlfw_ops: qmi_ops = unsafe { { let mut __init: qmi_ops = core::mem::zeroed();
__init.new_server = Some(wlfw_new_server);
__init.del_server = Some(wlfw_del_server);
__init } };
    pub static mut qmi_dms_ops: qmi_ops = unsafe { { let mut __init: qmi_ops = core::mem::zeroed();
__init.new_server = Some(dms_new_server);
__init.del_server = Some(dms_del_server);
__init } };
    pub static mut coex_qmi_ops: qmi_ops = unsafe { { let mut __init: qmi_ops = core::mem::zeroed();
__init.new_server = Some(coex_new_server);
__init.del_server = Some(coex_del_server);
__init } };
    pub static mut qmi_ims_msg_handlers: [qmi_msg_handler; 3] = unsafe { { let mut __init: [qmi_msg_handler; 3] = core::mem::zeroed();
__init[0].r#type = (((2 as i32)) as u32);
__init[0].msg_id = (((62 as i32)) as u32);
__init[0].ei = (((((&raw mut (ims_private_service_subscribe_ind_rsp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info);
__init[0].decoded_size = (4u64);
__init[0].r#fn = Some(ims_subscribe_for_indication_resp_cb);
__init[1].r#type = (((4 as i32)) as u32);
__init[1].msg_id = (((64 as i32)) as u32);
__init[1].ei = (((((&raw mut (ims_private_service_wfc_call_status_ind_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info);
__init[1].decoded_size = (32u64);
__init[1].r#fn = Some(cnss_ims_process_wfc_call_ind_cb);
__init } };
    pub static mut ims_qmi_ops: qmi_ops = unsafe { { let mut __init: qmi_ops = core::mem::zeroed();
__init.new_server = Some(ims_new_server);
__init.del_server = Some(ims_del_server);
__init } };
}
use __globals::qmi_wlfw_msg_handlers;
use __globals::qmi_wlfw_ops;
use __globals::qmi_dms_ops;
use __globals::coex_qmi_ops;
use __globals::qmi_ims_msg_handlers;
use __globals::ims_qmi_ops;

// source line 86
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_ignore_qmi_failure(mut ignore: bool) {
}

// source line 89
unsafe extern "C" fn cnss_qmi_mode_to_str(mut mode: u32) -> *mut u8 {
    match ((mode) as i128) {
        0 => '__kf_sw_1: {
            return ((b"MISSION\0".as_ptr()) as *mut u8);
        },
        1 => '__kf_sw_1: {
            return ((b"FTM\0".as_ptr()) as *mut u8);
        },
        2 => '__kf_sw_1: {
            return ((b"EPPING\0".as_ptr()) as *mut u8);
        },
        3 => '__kf_sw_1: {
            return ((b"WALTEST\0".as_ptr()) as *mut u8);
        },
        4 => '__kf_sw_1: {
            return ((b"OFF\0".as_ptr()) as *mut u8);
        },
        5 => '__kf_sw_1: {
            return ((b"CCPM\0".as_ptr()) as *mut u8);
        },
        6 => '__kf_sw_1: {
            return ((b"QVIT\0".as_ptr()) as *mut u8);
        },
        7 => '__kf_sw_1: {
            return ((b"CALIBRATION\0".as_ptr()) as *mut u8);
        },
        _ => '__kf_sw_1: {
            return ((b"UNKNOWN\0".as_ptr()) as *mut u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)
}

// source line 113
unsafe extern "C" fn qmi_send_wait(mut qmi: *mut qmi_handle, mut req: *mut core::ffi::c_void, mut rsp: *mut core::ffi::c_void, mut req_ei: *mut qmi_elem_info, mut rsp_ei: *mut qmi_elem_info, mut req_id: i32, mut req_len: u64, mut timeout: u64) -> i32 {
    let mut txn: qmi_txn = core::mem::zeroed::<qmi_txn>();
    let mut ret: i32 = 0 as i32;
    let mut err_msg: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut resp: *mut qmi_response_type_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qmi_response_type_v01);
    '__lbl_out: {
        resp = ((rsp) as *mut qmi_response_type_v01);
        ret = qmi_txn_init(qmi, (((&raw mut (txn))) as *mut qmi_txn), ((rsp_ei) as *const qmi_elem_info), rsp);
        if ((ret) < ((0 as i32))) {
            err_msg = ((b"Qmi fail: fail to init txn,\0".as_ptr()) as *mut u8);
            break '__lbl_out;
        }
        ret = ((qmi_send_request(qmi, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sockaddr_qrtr), (((&raw mut (txn))) as *mut qmi_txn), req_id, req_len, ((req_ei) as *const qmi_elem_info), ((req) as *const core::ffi::c_void))) as i32);
        if ((ret) < ((0 as i32))) {
            qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
            err_msg = ((b"Qmi fail: fail to send req,\0".as_ptr()) as *mut u8);
            break '__lbl_out;
        }
        ret = qmi_txn_wait((((&raw mut (txn))) as *mut qmi_txn), timeout);
        if ((ret) < ((0 as i32))) {
            err_msg = ((b"Qmi fail: wait timeout,\0".as_ptr()) as *mut u8);
            break '__lbl_out;
        } else {
            if (((((*(resp)).result) as i32)) != ((0 as i32))) {
                err_msg = ((b"Qmi fail: request rejected,\0".as_ptr()) as *mut u8);
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"qmi_send_wait\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Qmi fail: respons with error:%d\n\0".as_ptr()) as *mut u8), (((*(resp)).error) as i32));
                ret = ((((*(resp)).result) as i32)).wrapping_neg();
                break '__lbl_out;
            }
        }
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"qmi_send_wait\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"req %x success\n\0".as_ptr()) as *mut u8), req_id);
        return (0 as i32);
    } // label: out
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"qmi_send_wait\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"%s req %x, ret %d\n\0".as_ptr()) as *mut u8), err_msg, req_id, ret);
    return ret;
    0 as i32
}

// source line 157
unsafe extern "C" fn cnss_wlfw_ind_register_send_sync(mut plat_priv: *mut cnss_plat_data) -> i32 {
    let mut req: *mut wlfw_ind_register_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_ind_register_req_msg_v01);
    let mut resp: *mut wlfw_ind_register_resp_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_ind_register_resp_msg_v01);
    let mut txn: qmi_txn = core::mem::zeroed::<qmi_txn>();
    let mut ret: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_qmi_registered: {
        '__lbl_out: {
            ret = (0 as i32);
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_ind_register_send_sync\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Sending indication register message, state: 0x%lx\n\0".as_ptr()) as *mut u8), (*(plat_priv)).driver_state);
            req = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((60u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((60u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut wlfw_ind_register_req_msg_v01);
            if (!(!(req).is_null())) {
                return ((12 as i32)).wrapping_neg();
            }
            resp = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((16u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((16u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut wlfw_ind_register_resp_msg_v01);
            if (!(!(resp).is_null())) {
                kfree(((req) as *const core::ffi::c_void));
                return ((12 as i32)).wrapping_neg();
            }
            (*(req)).client_id_valid = (((1 as i32)) as u8);
            (*(req)).client_id = (((1263420748 as i32)) as u32);
            (*(req)).request_mem_enable_valid = (((1 as i32)) as u8);
            (*(req)).request_mem_enable = (((1 as i32)) as u8);
            (*(req)).fw_mem_ready_enable_valid = (((1 as i32)) as u8);
            (*(req)).fw_mem_ready_enable = (((1 as i32)) as u8);
            (*(req)).fw_init_done_enable_valid = (((1 as i32)) as u8);
            (*(req)).fw_init_done_enable = (((1 as i32)) as u8);
            (*(req)).pin_connect_result_enable_valid = (((1 as i32)) as u8);
            (*(req)).pin_connect_result_enable = (((1 as i32)) as u8);
            (*(req)).cal_done_enable_valid = (((1 as i32)) as u8);
            (*(req)).cal_done_enable = (((1 as i32)) as u8);
            (*(req)).qdss_trace_req_mem_enable_valid = (((1 as i32)) as u8);
            (*(req)).qdss_trace_req_mem_enable = (((1 as i32)) as u8);
            (*(req)).qdss_trace_save_enable_valid = (((1 as i32)) as u8);
            (*(req)).qdss_trace_save_enable = (((1 as i32)) as u8);
            (*(req)).qdss_trace_free_enable_valid = (((1 as i32)) as u8);
            (*(req)).qdss_trace_free_enable = (((1 as i32)) as u8);
            (*(req)).respond_get_info_enable_valid = (((1 as i32)) as u8);
            (*(req)).respond_get_info_enable = (((1 as i32)) as u8);
            (*(req)).wfc_call_twt_config_enable_valid = (((1 as i32)) as u8);
            (*(req)).wfc_call_twt_config_enable = (((1 as i32)) as u8);
            (*(req)).async_data_enable_valid = (((1 as i32)) as u8);
            (*(req)).async_data_enable = (((1 as i32)) as u8);
            if (((!(IS_ERR_OR_NULL(((((*(plat_priv)).xo_trim_conf).xo_calib_reg) as *const core::ffi::c_void))))) && ((!(IS_ERR_OR_NULL(((((*(plat_priv)).xo_trim_conf).wcal_pbs) as *const core::ffi::c_void)))))) {
                (*(req)).xo_trim_enable_valid = (((1 as i32)) as u8);
                (*(req)).xo_trim_enable = (((1 as i32)) as u8);
            }
            ret = qmi_txn_init((((&raw mut (*(plat_priv)).qmi_wlfw)) as *mut qmi_handle), (((&raw mut (txn))) as *mut qmi_txn), (((((&raw mut (wlfw_ind_register_resp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((resp) as *mut core::ffi::c_void));
            if ((ret) < ((0 as i32))) {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_ind_register_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to initialize txn for indication register request, err: %d\n\0".as_ptr()) as *mut u8), ret);
                break '__lbl_out;
            }
            ret = ((qmi_send_request((((&raw mut (*(plat_priv)).qmi_wlfw)) as *mut qmi_handle), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sockaddr_qrtr), (((&raw mut (txn))) as *mut qmi_txn), (32 as i32), (((106 as i32)) as u64), (((((&raw mut (wlfw_ind_register_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((req) as *const core::ffi::c_void))) as i32);
            if ((ret) < ((0 as i32))) {
                qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_ind_register_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to send indication register request, err: %d\n\0".as_ptr()) as *mut u8), ret);
                break '__lbl_out;
            }
            ret = qmi_txn_wait((((&raw mut (txn))) as *mut qmi_txn), msecs_to_jiffies(((*(plat_priv)).ctrl_params).qmi_timeout));
            if ((ret) < ((0 as i32))) {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_ind_register_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to wait for response of indication register request, err: %d\n\0".as_ptr()) as *mut u8), ret);
                break '__lbl_out;
            }
            if ((((((*(resp)).resp).result) as i32)) != ((0 as i32))) {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_ind_register_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Indication register request failed, result: %d, err: %d\n\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32));
                ret = (((((*(resp)).resp).result) as i32)).wrapping_neg();
                break '__lbl_out;
            }
            if ((*(resp)).fw_status_valid) != 0 {
                if ((((*(resp)).fw_status) & ((1 as u64)))) != 0 {
                    ret = ((114 as i32)).wrapping_neg();
                    break '__lbl_qmi_registered;
                }
            }
            kfree(((req) as *const core::ffi::c_void));
            kfree(((resp) as *const core::ffi::c_void));
            return (0 as i32);
        } // label: out
        {
        }
    } // label: qmi_registered
    kfree(((req) as *const core::ffi::c_void));
    kfree(((resp) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 263
unsafe extern "C" fn cnss_wlfw_host_cap_parse_mlo(mut plat_priv: *mut cnss_plat_data, mut req: *mut wlfw_host_cap_req_msg_v01) {
    if (((((((((*(plat_priv)).device_id) == ((((4359 as i32)) as u64)))) || ((((*(plat_priv)).device_id) == ((((4362 as i32)) as u64)))))) || ((((*(plat_priv)).device_id) == ((((4366 as i32)) as u64)))))) || ((((*(plat_priv)).device_id) == ((((4369 as i32)) as u64))))) {
        (*(req)).mlo_capable_valid = (((1 as i32)) as u8);
        (*(req)).mlo_capable = (((1 as i32)) as u8);
        (*(req)).mlo_chip_id_valid = (((1 as i32)) as u8);
        (*(req)).mlo_chip_id = (0 as u16);
        (*(req)).mlo_group_id_valid = (((1 as i32)) as u8);
        (*(req)).mlo_group_id = (0 as u8);
        (*(req)).max_mlo_peer_valid = (((1 as i32)) as u8);
        (*(req)).max_mlo_peer = (((32 as i32)) as u16);
        (*(req)).mlo_num_chips_valid = (((1 as i32)) as u8);
        (*(req)).mlo_num_chips = (((1 as i32)) as u8);
        (*(req)).mlo_chip_info_valid = (((1 as i32)) as u8);
        ((*((((&raw mut (*(req)).mlo_chip_info)) as *mut mlo_chip_info_s_v01)).wrapping_offset(((0 as i32)) as isize))).chip_id = (0 as u8);
        ((*((((&raw mut (*(req)).mlo_chip_info)) as *mut mlo_chip_info_s_v01)).wrapping_offset(((0 as i32)) as isize))).num_local_links = (((2 as i32)) as u8);
        (*((((&raw mut ((*((((&raw mut (*(req)).mlo_chip_info)) as *mut mlo_chip_info_s_v01)).wrapping_offset(((0 as i32)) as isize))).hw_link_id)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (0 as u8);
        (*((((&raw mut ((*((((&raw mut (*(req)).mlo_chip_info)) as *mut mlo_chip_info_s_v01)).wrapping_offset(((0 as i32)) as isize))).hw_link_id)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((1 as i32)) as u8);
        (*((((&raw mut ((*((((&raw mut (*(req)).mlo_chip_info)) as *mut mlo_chip_info_s_v01)).wrapping_offset(((0 as i32)) as isize))).valid_mlo_link_id)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((1 as i32)) as u8);
        (*((((&raw mut ((*((((&raw mut (*(req)).mlo_chip_info)) as *mut mlo_chip_info_s_v01)).wrapping_offset(((0 as i32)) as isize))).valid_mlo_link_id)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((1 as i32)) as u8);
    } else {
        if (((*(plat_priv)).device_id) == ((((4370 as i32)) as u64))) {
            (*(req)).mlo_capable_valid = (((1 as i32)) as u8);
            (*(req)).mlo_capable = (((1 as i32)) as u8);
            (*(req)).mlo_chip_id_valid = (((1 as i32)) as u8);
            (*(req)).mlo_chip_id = (0 as u16);
            (*(req)).mlo_group_id_valid = (((1 as i32)) as u8);
            (*(req)).mlo_group_id = (0 as u8);
            (*(req)).max_mlo_peer_valid = (((1 as i32)) as u8);
            (*(req)).max_mlo_peer = (((32 as i32)) as u16);
            (*(req)).mlo_num_chips_valid = (((1 as i32)) as u8);
            (*(req)).mlo_num_chips = (((1 as i32)) as u8);
            (*(req)).mlo_chip_info_valid = (((1 as i32)) as u8);
            ((*((((&raw mut (*(req)).mlo_chip_info)) as *mut mlo_chip_info_s_v01)).wrapping_offset(((0 as i32)) as isize))).chip_id = (0 as u8);
            ((*((((&raw mut (*(req)).mlo_chip_info)) as *mut mlo_chip_info_s_v01)).wrapping_offset(((0 as i32)) as isize))).num_local_links = (((1 as i32)) as u8);
            (*((((&raw mut ((*((((&raw mut (*(req)).mlo_chip_info)) as *mut mlo_chip_info_s_v01)).wrapping_offset(((0 as i32)) as isize))).hw_link_id)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (0 as u8);
            (*((((&raw mut ((*((((&raw mut (*(req)).mlo_chip_info)) as *mut mlo_chip_info_s_v01)).wrapping_offset(((0 as i32)) as isize))).valid_mlo_link_id)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((1 as i32)) as u8);
        }
    }
}

// source line 333
unsafe extern "C" fn cnss_update_build_info(mut req: *mut wlfw_host_cap_req_msg_v01) {
}

// source line 337
unsafe extern "C" fn cnss_add_ddr_range(mut arr: *mut wlfw_host_ddr_range_s_v01, mut arr_size: u32, mut count: *mut i32, mut start: u64, mut size: u64) -> i32 {
    let mut end: u64 = ((start).wrapping_add(size));
    let mut cur_start: u64 = 0 as u64;
    let mut cur_end: u64 = 0 as u64;
    let mut new_start: u64 = 0 as u64;
    let mut new_end: u64 = 0 as u64;
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(count))))) { break '__kf_loop_1; }
            cur_start = ((*(arr).wrapping_offset((i) as isize))).start;
            cur_end = ((((*(arr).wrapping_offset((i) as isize))).start).wrapping_add(((*(arr).wrapping_offset((i) as isize))).size));
            if ((((end) >= (cur_start))) && (((start) <= (cur_end)))) {
                new_start = { let mut __UNIQUE_ID_x__745: u64 = cur_start;
let mut __UNIQUE_ID_y__746: u64 = start;
{
    {
    }
}
(if ((__UNIQUE_ID_x__745) < (__UNIQUE_ID_y__746)) { __UNIQUE_ID_x__745 } else { __UNIQUE_ID_y__746 }) };
                new_end = { let mut __UNIQUE_ID_x__748: u64 = cur_end;
let mut __UNIQUE_ID_y__749: u64 = end;
{
    {
    }
}
(if ((__UNIQUE_ID_x__748) > (__UNIQUE_ID_y__749)) { __UNIQUE_ID_x__748 } else { __UNIQUE_ID_y__749 }) };
                if ((((new_start) == (cur_start))) && (((new_end) == (cur_end)))) {
                    return (0 as i32);
                }
                ((*(arr).wrapping_offset((i) as isize))).start = new_start;
                ((*(arr).wrapping_offset((i) as isize))).size = ((new_end).wrapping_sub(new_start));
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_add_ddr_range\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Update ddr range[%d]: start 0x%llx, size 0x%llx\n\0".as_ptr()) as *mut u8), i, ((*(arr).wrapping_offset((i) as isize))).start, ((*(arr).wrapping_offset((i) as isize))).size);
                return (0 as i32);
            }
        }
    }
    if (((((*(count))) as u32)) >= (arr_size)) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_add_ddr_range\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"No space for new item: cur %d, size %u\n\0".as_ptr()) as *mut u8), (*(count)), arr_size);
        return ((34 as i32)).wrapping_neg();
    }
    ((*(arr).wrapping_offset(((*(count))) as isize))).start = start;
    ((*(arr).wrapping_offset(((*(count))) as isize))).size = size;
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_add_ddr_range\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Add ddr range[%d]: start 0x%llx, size 0x%llx\n\0".as_ptr()) as *mut u8), (*(count)), start, size);
    { let __lp = (count) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    return (0 as i32);
}

// source line 376
unsafe extern "C" fn cnss_wlfw_host_cap_send_sync(mut plat_priv: *mut cnss_plat_data) -> i32 {
    let mut req: *mut wlfw_host_cap_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_host_cap_req_msg_v01);
    let mut resp: *mut wlfw_host_cap_resp_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_host_cap_resp_msg_v01);
    let mut txn: qmi_txn = core::mem::zeroed::<qmi_txn>();
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut iova_start: u64 = 0 as u64;
    let mut iova_size: u64 = 0 as u64;
    let mut iova_ipa_start: u64 = 0 as u64;
    let mut iova_ipa_size: u64 = 0 as u64;
    let mut feature_list: u64 = 0 as u64;
    let mut msi_addr: u64 = 0 as u64;
    let mut msi_size: u64 = 0 as u64;
    let mut msi_addr_low: u32 = 0 as u32;
    let mut msi_addr_high: u32 = 0 as u32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut __ret_warn_on: i32 = 0 as i32;
    '__lbl_out: {
        ret = (0 as i32);
        i = (0 as i32);
        iova_start = (0 as u64);
        iova_size = (0 as u64);
        iova_ipa_start = (0 as u64);
        iova_ipa_size = (0 as u64);
        feature_list = (0 as u64);
        msi_addr_low = (0 as u32);
        msi_addr_high = (0 as u32);
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_host_cap_send_sync\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Sending host capability message, state: 0x%lx\n\0".as_ptr()) as *mut u8), (*(plat_priv)).driver_state);
        req = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((1040u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((1040u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut wlfw_host_cap_req_msg_v01);
        if (!(!(req).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        resp = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut wlfw_host_cap_resp_msg_v01);
        if (!(!(resp).is_null())) {
            kfree(((req) as *const core::ffi::c_void));
            return ((12 as i32)).wrapping_neg();
        }
        (*(req)).num_clients_valid = (((1 as i32)) as u8);
        (*(req)).num_clients = (((1 as i32)) as u32);
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_host_cap_send_sync\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Number of clients is %d\n\0".as_ptr()) as *mut u8), (*(req)).num_clients);
        (*(req)).wake_msi = cnss_bus_get_wake_irq(plat_priv);
        if ((*(req)).wake_msi) != 0 {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_host_cap_send_sync\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"WAKE MSI base data is %d\n\0".as_ptr()) as *mut u8), (*(req)).wake_msi);
            (*(req)).wake_msi_valid = (((1 as i32)) as u8);
        }
        (*(req)).bdf_support_valid = (((1 as i32)) as u8);
        (*(req)).bdf_support = (((1 as i32)) as u8);
        (*(req)).m3_support_valid = (((1 as i32)) as u8);
        (*(req)).m3_support = (((1 as i32)) as u8);
        (*(req)).m3_cache_support_valid = (((1 as i32)) as u8);
        (*(req)).m3_cache_support = (((1 as i32)) as u8);
        (*(req)).cal_done_valid = (((1 as i32)) as u8);
        (*(req)).cal_done = (*(plat_priv)).cal_done;
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_host_cap_send_sync\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Calibration done is %d\n\0".as_ptr()) as *mut u8), (((*(plat_priv)).cal_done) as i32));
        if (*(plat_priv)).sleep_clk {
            (*(req)).nm_modem_valid = (((1 as i32)) as u8);
            { let __lp = ((&raw mut (*(req)).nm_modem)) as *mut u8; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u8))); *__lp = __nv; __nv };
        }
        if ((*(plat_priv)).supported_link_speed) != 0 {
            (*(req)).pcie_link_info_valid = (((1 as i32)) as u8);
            ((*(req)).pcie_link_info).pci_link_speed = (*(plat_priv)).supported_link_speed;
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_host_cap_send_sync\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Supported link speed in Host Cap %d\n\0".as_ptr()) as *mut u8), (*(plat_priv)).supported_link_speed);
        }
        if (((((((cnss_bus_is_smmu_s1_enabled(plat_priv)) as i32)) != 0) && ((!((cnss_bus_get_iova(plat_priv, (((&raw mut (iova_start))) as *mut u64), (((&raw mut (iova_size))) as *mut u64))) != 0))))) && ((!((cnss_bus_get_iova_ipa(plat_priv, (((&raw mut (iova_ipa_start))) as *mut u64), (((&raw mut (iova_ipa_size))) as *mut u64))) != 0)))) {
            { let __old = iova_size; let __nv = __old.wrapping_add(iova_ipa_size); iova_size = __nv; __nv };
            (*(req)).ddr_range_valid = (((1 as i32)) as u8);
            ret = cnss_add_ddr_range((((&raw mut (*(req)).ddr_range)) as *mut wlfw_host_ddr_range_s_v01), (((3 as i32)) as u32), (((&raw mut (i))) as *mut i32), iova_start, iova_size);
            if (((!((ret) != 0))) && ((!((cnss_bus_get_msi_address(plat_priv, (((&raw mut (msi_addr_low))) as *mut u32), (((&raw mut (msi_addr_high))) as *mut u32))) != 0)))) {
                msi_addr = ((((((msi_addr_high) as u64)) << (((32 as i32)) as u32))) | (((((msi_addr_low) & ((4294963200 as u32)))) as u64)));
                msi_size = (((4096 as i32)) as u64);
                cnss_add_ddr_range((((&raw mut (*(req)).ddr_range)) as *mut wlfw_host_ddr_range_s_v01), (((3 as i32)) as u32), (((&raw mut (i))) as *mut i32), msi_addr, msi_size);
            }
        }
        (*(req)).host_build_type_valid = (((1 as i32)) as u8);
        (*(req)).host_build_type = ((cnss_get_host_build_type()) as i32);
        cnss_wlfw_host_cap_parse_mlo(plat_priv, req);
        cnss_get_caldb_rddm_reuse_info(plat_priv);
        ret = cnss_get_feature_list(plat_priv, (((&raw mut (feature_list))) as *mut u64));
        if (!((ret) != 0)) {
            (*(req)).feature_list_valid = (((1 as i32)) as u8);
            (*(req)).feature_list = feature_list;
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_host_cap_send_sync\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Sending feature list 0x%llx\n\0".as_ptr()) as *mut u8), (*(req)).feature_list);
        }
        if (cnss_get_platform_name(plat_priv, (((&raw mut (*(req)).platform_name)) as *mut u8), (((64 as i32)) as u64))) != 0 {
            (*(req)).platform_name_valid = (((1 as i32)) as u8);
            cnss_update_build_info(req);
        }
        if (((*(plat_priv)).device_id) == ((((4369 as i32)) as u64))) {
            (*(req)).target_attachment_valid = (((1 as i32)) as u8);
            match (((*(plat_priv)).cx_mode) as i128) {
                3 | 2 => '__kf_sw_1: {
                    (*(req)).target_attachment = (2 as i32);
                    break '__kf_sw_1;
                },
                _ => '__kf_sw_1: {
                    (*(req)).target_attachment = (0 as i32);
                    break '__kf_sw_1;
                },
            }
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_host_cap_send_sync\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"Sending target attachment info: %d\0".as_ptr()) as *mut u8), (*(req)).target_attachment);
            if ((*(req)).target_attachment) != 0 {
                (*(plat_priv)).direct_cx_data_pin_mode = (*(req)).target_attachment;
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_host_cap_send_sync\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"Host cap request direct cx data pin mode: %d\n\0".as_ptr()) as *mut u8), (*(plat_priv)).direct_cx_data_pin_mode);
                if ((*(plat_priv)).direct_cx_data_pin_mode) != 0 {
                    ret = cnss_set_cx_mode(plat_priv, (((1 as i32)) as u32));
                    if ((ret) < ((0 as i32))) {
                        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_host_cap_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to set to Data Pin Mode\n\0".as_ptr()) as *mut u8));
                        {
                            {
                                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_host_cap_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"ASSERT at line %d\n\0".as_ptr()) as *mut u8), (511 as i32));
                                { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_cnss2_qmi_20();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
                            }
                        }
                    }
                }
            }
        }
        ret = qmi_txn_init((((&raw mut (*(plat_priv)).qmi_wlfw)) as *mut qmi_handle), (((&raw mut (txn))) as *mut qmi_txn), (((((&raw mut (wlfw_host_cap_resp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((resp) as *mut core::ffi::c_void));
        if ((ret) < ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_host_cap_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to initialize txn for host capability request, err: %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        }
        ret = ((qmi_send_request((((&raw mut (*(plat_priv)).qmi_wlfw)) as *mut qmi_handle), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sockaddr_qrtr), (((&raw mut (txn))) as *mut qmi_txn), (52 as i32), (((1017 as i32)) as u64), (((((&raw mut (wlfw_host_cap_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((req) as *const core::ffi::c_void))) as i32);
        if ((ret) < ((0 as i32))) {
            qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_host_cap_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to send host capability request, err: %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        }
        ret = qmi_txn_wait((((&raw mut (txn))) as *mut qmi_txn), msecs_to_jiffies(((*(plat_priv)).ctrl_params).qmi_timeout));
        if ((ret) < ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_host_cap_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to wait for response of host capability request, err: %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        }
        if ((((((*(resp)).resp).result) as i32)) != ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_host_cap_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Host capability request failed, result: %d, err: %d\n\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32));
            ret = (((((*(resp)).resp).result) as i32)).wrapping_neg();
            break '__lbl_out;
        }
        kfree(((req) as *const core::ffi::c_void));
        kfree(((resp) as *const core::ffi::c_void));
        return (0 as i32);
    } // label: out
    {
    }
    kfree(((req) as *const core::ffi::c_void));
    kfree(((resp) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 561
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_wlfw_respond_mem_send_sync(mut plat_priv: *mut cnss_plat_data) -> i32 {
    let mut req: *mut wlfw_respond_mem_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_respond_mem_req_msg_v01);
    let mut resp: *mut wlfw_respond_mem_resp_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_respond_mem_resp_msg_v01);
    let mut txn: qmi_txn = core::mem::zeroed::<qmi_txn>();
    let mut fw_mem: *mut cnss_fw_mem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_fw_mem);
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        fw_mem = (((&raw mut (*(plat_priv)).fw_mem)) as *mut cnss_fw_mem);
        ret = (0 as i32);
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_respond_mem_send_sync\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Sending respond memory message, state: 0x%lx\n\0".as_ptr()) as *mut u8), (*(plat_priv)).driver_state);
        req = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((1256u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((1256u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut wlfw_respond_mem_req_msg_v01);
        if (!(!(req).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        resp = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((208u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((208u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut wlfw_respond_mem_resp_msg_v01);
        if (!(!(resp).is_null())) {
            kfree(((req) as *const core::ffi::c_void));
            return ((12 as i32)).wrapping_neg();
        }
        if (((*(plat_priv)).fw_mem_seg_len) > ((((52 as i32)) as u32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_respond_mem_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Invalid seg len %u\n\0".as_ptr()) as *mut u8), (*(plat_priv)).fw_mem_seg_len);
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        (*(req)).mem_seg_len = (*(plat_priv)).fw_mem_seg_len;
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(req)).mem_seg_len))) { break '__kf_loop_1; }
                if (((!((((*(fw_mem).wrapping_offset((i) as isize))).pa) != 0))) || ((!((((*(fw_mem).wrapping_offset((i) as isize))).size) != 0)))) {
                    if ((((*(fw_mem).wrapping_offset((i) as isize))).r#type) == ((0 as u32))) {
                        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_respond_mem_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Invalid memory for FW type, segment = %d\n\0".as_ptr()) as *mut u8), i);
                        ret = ((22 as i32)).wrapping_neg();
                        break '__lbl_out;
                    }
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_respond_mem_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Memory for FW is not available for type: %u\n\0".as_ptr()) as *mut u8), ((*(fw_mem).wrapping_offset((i) as isize))).r#type);
                    ret = ((12 as i32)).wrapping_neg();
                    break '__lbl_out;
                }
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_respond_mem_send_sync\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Memory for FW, va: 0x%pK, pa: %pa, size: 0x%zx, type: %u\n\0".as_ptr()) as *mut u8), ((*(fw_mem).wrapping_offset((i) as isize))).va, (((&raw mut ((*(fw_mem).wrapping_offset((i) as isize))).pa)) as *mut u64), ((*(fw_mem).wrapping_offset((i) as isize))).size, ((*(fw_mem).wrapping_offset((i) as isize))).r#type);
                ((*((((&raw mut (*(req)).mem_seg)) as *mut wlfw_mem_seg_resp_s_v01)).wrapping_offset((i) as isize))).addr = ((*(fw_mem).wrapping_offset((i) as isize))).pa;
                ((*((((&raw mut (*(req)).mem_seg)) as *mut wlfw_mem_seg_resp_s_v01)).wrapping_offset((i) as isize))).size = ((((*(fw_mem).wrapping_offset((i) as isize))).size) as u32);
                ((*((((&raw mut (*(req)).mem_seg)) as *mut wlfw_mem_seg_resp_s_v01)).wrapping_offset((i) as isize))).r#type = ((((*(fw_mem).wrapping_offset((i) as isize))).r#type) as i32);
            }
        }
        ret = qmi_txn_init((((&raw mut (*(plat_priv)).qmi_wlfw)) as *mut qmi_handle), (((&raw mut (txn))) as *mut qmi_txn), (((((&raw mut (wlfw_respond_mem_resp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((resp) as *mut core::ffi::c_void));
        if ((ret) < ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_respond_mem_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to initialize txn for respond memory request, err: %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        }
        ret = ((qmi_send_request((((&raw mut (*(plat_priv)).qmi_wlfw)) as *mut qmi_handle), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sockaddr_qrtr), (((&raw mut (txn))) as *mut qmi_txn), (54 as i32), (((888 as i32)) as u64), (((((&raw mut (wlfw_respond_mem_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((req) as *const core::ffi::c_void))) as i32);
        if ((ret) < ((0 as i32))) {
            qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_respond_mem_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to send respond memory request, err: %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        }
        ret = qmi_txn_wait((((&raw mut (txn))) as *mut qmi_txn), msecs_to_jiffies(((*(plat_priv)).ctrl_params).qmi_timeout));
        if ((ret) < ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_respond_mem_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to wait for response of respond memory request, err: %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        }
        if ((((((*(resp)).resp).result) as i32)) != ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_respond_mem_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Respond memory request failed, result: %d, err: %d\n\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32));
            ret = (((((*(resp)).resp).result) as i32)).wrapping_neg();
            break '__lbl_out;
        }
        kfree(((req) as *const core::ffi::c_void));
        kfree(((resp) as *const core::ffi::c_void));
        return (0 as i32);
    } // label: out
    {
    }
    kfree(((req) as *const core::ffi::c_void));
    kfree(((resp) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 656
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_wlfw_bmps_ctrl_send_sync(mut plat_priv: *mut cnss_plat_data, mut disable: bool) -> i32 {
    let mut req: *mut wlfw_bmps_ctrl_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_bmps_ctrl_req_msg_v01);
    let mut resp: *mut wlfw_bmps_ctrl_resp_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_bmps_ctrl_resp_msg_v01);
    let mut ret: i32 = 0 as i32;
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_bmps_ctrl_send_sync\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Sending BMPS ctrl: disable=%d, state: 0x%lx\n\0".as_ptr()) as *mut u8), ((disable) as i32), (*(plat_priv)).driver_state);
    req = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut wlfw_bmps_ctrl_req_msg_v01);
    if (!(!(req).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    resp = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut wlfw_bmps_ctrl_resp_msg_v01);
    if (!(!(resp).is_null())) {
        kfree(((req) as *const core::ffi::c_void));
        return ((12 as i32)).wrapping_neg();
    }
    (*(req)).bmps_state = (if (((disable) as i32)) != 0 { (1 as i32) } else { (0 as i32) });
    ret = qmi_send_wait((((&raw mut (*(plat_priv)).qmi_wlfw)) as *mut qmi_handle), ((req) as *mut core::ffi::c_void), ((resp) as *mut core::ffi::c_void), (((&raw mut (wlfw_bmps_ctrl_req_msg_v01_ei))) as *mut qmi_elem_info), (((&raw mut (wlfw_bmps_ctrl_resp_msg_v01_ei))) as *mut qmi_elem_info), (93 as i32), (((7 as i32)) as u64), ((((*(plat_priv)).ctrl_params).qmi_timeout) as u64));
    if ((ret) < ((0 as i32))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_bmps_ctrl_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to send BMPS ctrl req, err: %d\n\0".as_ptr()) as *mut u8), ret);
    }
    kfree(((resp) as *const core::ffi::c_void));
    kfree(((req) as *const core::ffi::c_void));
    return ret;
}

// source line 693
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_wlfw_tgt_cap_send_sync(mut plat_priv: *mut cnss_plat_data) -> i32 {
    let mut req: *mut wlfw_cap_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_cap_req_msg_v01);
    let mut resp: *mut wlfw_cap_resp_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_cap_resp_msg_v01);
    let mut txn: qmi_txn = core::mem::zeroed::<qmi_txn>();
    let mut fw_build_timestamp: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut bt_over_wl: u8 = 0 as u8;
    let mut wl_over_bt: u8 = 0 as u8;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut __ret_warn_on: i32 = 0 as i32;
    let mut buf: [u8; 64] = core::mem::zeroed::<[u8; 64]>();
    '__lbl_out: {
        ret = (0 as i32);
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_tgt_cap_send_sync\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Sending target capability message, state: 0x%lx\n\0".as_ptr()) as *mut u8), (*(plat_priv)).driver_state);
        req = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((1u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((1u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut wlfw_cap_req_msg_v01);
        if (!(!(req).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        resp = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((2352u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((2352u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut wlfw_cap_resp_msg_v01);
        if (!(!(resp).is_null())) {
            kfree(((req) as *const core::ffi::c_void));
            return ((12 as i32)).wrapping_neg();
        }
        ret = qmi_txn_init((((&raw mut (*(plat_priv)).qmi_wlfw)) as *mut qmi_handle), (((&raw mut (txn))) as *mut qmi_txn), (((((&raw mut (wlfw_cap_resp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((resp) as *mut core::ffi::c_void));
        if ((ret) < ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_tgt_cap_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to initialize txn for target capability request, err: %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        }
        ret = ((qmi_send_request((((&raw mut (*(plat_priv)).qmi_wlfw)) as *mut qmi_handle), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sockaddr_qrtr), (((&raw mut (txn))) as *mut qmi_txn), (36 as i32), (0 as u64), (((((&raw mut (wlfw_cap_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((req) as *const core::ffi::c_void))) as i32);
        if ((ret) < ((0 as i32))) {
            qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_tgt_cap_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to send respond target capability request, err: %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        }
        ret = qmi_txn_wait((((&raw mut (txn))) as *mut qmi_txn), msecs_to_jiffies(((*(plat_priv)).ctrl_params).qmi_timeout));
        if ((ret) < ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_tgt_cap_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to wait for response of target capability request, err: %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        }
        if ((((((*(resp)).resp).result) as i32)) != ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_tgt_cap_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Target capability request failed, result: %d, err: %d\n\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32));
            ret = (((((*(resp)).resp).result) as i32)).wrapping_neg();
            break '__lbl_out;
        }
        if ((*(resp)).chip_info_valid) != 0 {
            ((*(plat_priv)).chip_info).chip_id = ((*(resp)).chip_info).chip_id;
            ((*(plat_priv)).chip_info).chip_family = ((*(resp)).chip_info).chip_family;
        }
        if ((*(resp)).board_info_valid) != 0 {
            ((*(plat_priv)).board_info).board_id = ((*(resp)).board_info).board_id;
        } else {
            ((*(plat_priv)).board_info).board_id = (((255 as i32)) as u32);
        }
        if ((*(resp)).soc_info_valid) != 0 {
            ((*(plat_priv)).soc_info).soc_id = ((*(resp)).soc_info).soc_id;
        }
        if ((*(resp)).fw_version_info_valid) != 0 {
            ((*(plat_priv)).fw_version_info).fw_version = ((*(resp)).fw_version_info).fw_version;
            fw_build_timestamp = (((&raw mut ((*(resp)).fw_version_info).fw_build_timestamp)) as *mut u8);
            (*(fw_build_timestamp).wrapping_offset(((32 as i32)) as isize)) = (0 as u8);
            sized_strscpy((((&raw mut ((*(plat_priv)).fw_version_info).fw_build_timestamp)) as *mut u8), (((((&raw mut ((*(resp)).fw_version_info).fw_build_timestamp)) as *mut u8)) as *const u8), (((33 as i32)) as u64));
        }
        if ((*(resp)).fw_build_id_valid) != 0 {
            (*((((&raw mut (*(resp)).fw_build_id)) as *mut u8)).wrapping_offset(((128 as i32)) as isize)) = (0 as u8);
            sized_strscpy((((&raw mut (*(plat_priv)).fw_build_id)) as *mut u8), (((((&raw mut (*(resp)).fw_build_id)) as *mut u8)) as *const u8), (((129 as i32)) as u64));
        }
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_tgt_cap_send_sync\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"tgt cap response direct cx data pin mode status: %d\n\0".as_ptr()) as *mut u8), (((*(resp)).direct_cx_data_pin_mode) as i32));
        if (((*(plat_priv)).direct_cx_data_pin_mode) != ((((*(resp)).direct_cx_data_pin_mode) as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_tgt_cap_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Host and FW data pin mode status out of sync\n\0".as_ptr()) as *mut u8));
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_tgt_cap_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Host data pin mode: %d\n\0".as_ptr()) as *mut u8), (*(plat_priv)).direct_cx_data_pin_mode);
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_tgt_cap_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"FW data pin mode: %d\n\0".as_ptr()) as *mut u8), (((*(resp)).direct_cx_data_pin_mode) as i32));
            {
                {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_tgt_cap_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"ASSERT at line %d\n\0".as_ptr()) as *mut u8), (783 as i32));
                    { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_cnss2_qmi_21();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
                }
            }
        }
        if ((*(resp)).voltage_mv_valid) != 0 {
            ((*(plat_priv)).cpr_info).voltage = (*(resp)).voltage_mv;
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_tgt_cap_send_sync\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Voltage for CPR: %dmV\n\0".as_ptr()) as *mut u8), ((*(plat_priv)).cpr_info).voltage);
            cnss_update_cpr_info(plat_priv);
        }
        if ((*(resp)).time_freq_hz_valid) != 0 {
            (*(plat_priv)).device_freq_hz = (*(resp)).time_freq_hz;
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_tgt_cap_send_sync\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Device frequency is %d HZ\n\0".as_ptr()) as *mut u8), (*(plat_priv)).device_freq_hz);
        }
        if ((*(resp)).otp_version_valid) != 0 {
            (*(plat_priv)).otp_version = (*(resp)).otp_version;
        }
        if ((*(resp)).dev_mem_info_valid) != 0 {
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
                    ((*((((&raw mut (*(plat_priv)).dev_mem_info)) as *mut cnss_dev_mem_info)).wrapping_offset((i) as isize))).start = ((*((((&raw mut (*(resp)).dev_mem_info)) as *mut wlfw_dev_mem_info_s_v01)).wrapping_offset((i) as isize))).start;
                    ((*((((&raw mut (*(plat_priv)).dev_mem_info)) as *mut cnss_dev_mem_info)).wrapping_offset((i) as isize))).size = ((*((((&raw mut (*(resp)).dev_mem_info)) as *mut wlfw_dev_mem_info_s_v01)).wrapping_offset((i) as isize))).size;
                    cnss_debug_ipc_log_print(cnss_ipc_log_long_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_tgt_cap_send_sync\0".as_ptr()) as *const u8), (((8 as i32)) as u32), (((7 as i32)) as u32), ((b"Device memory info[%d]: start = 0x%llx, size = 0x%llx\n\0".as_ptr()) as *mut u8), i, ((*((((&raw mut (*(plat_priv)).dev_mem_info)) as *mut cnss_dev_mem_info)).wrapping_offset((i) as isize))).start, ((*((((&raw mut (*(plat_priv)).dev_mem_info)) as *mut cnss_dev_mem_info)).wrapping_offset((i) as isize))).size);
                }
            }
        }
        if ((*(resp)).fw_caps_valid) != 0 {
            (*(plat_priv)).fw_pcie_gen_switch = (!((!(((((*(resp)).fw_caps) & ((1 as u64)))) != 0))));
            (*(plat_priv)).fw_aux_uc_support = (!((!(((((*(resp)).fw_caps) & ((4 as u64)))) != 0))));
            wl_over_bt = (((!((!(((((*(resp)).fw_caps) & ((32 as u64)))) != 0))))) as u8);
            bt_over_wl = (((!((!(((((*(resp)).fw_caps) & ((64 as u64)))) != 0))))) as u8);
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_tgt_cap_send_sync\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"FW aux uc support capability: %d\n\0".as_ptr()) as *mut u8), (((*(plat_priv)).fw_aux_uc_support) as i32));
            cnss_xdump_update_wl_cap(plat_priv, wl_over_bt, bt_over_wl);
            (*(plat_priv)).fw_caps = (*(resp)).fw_caps;
        }
        if ((((((((*(resp)).hang_data_length_valid) as i32)) != 0) && (((((*(resp)).hang_data_length) as i32)) != 0))) && ((((((*(resp)).hang_data_length) as i32)) <= ((384 as i32))))) {
            (*(plat_priv)).hang_event_data_len = (*(resp)).hang_data_length;
        } else {
            (*(plat_priv)).hang_event_data_len = (0 as u16);
        }
        if ((*(resp)).hang_data_addr_offset_valid) != 0 {
            (*(plat_priv)).hang_data_addr_offset = (*(resp)).hang_data_addr_offset;
        } else {
            (*(plat_priv)).hang_data_addr_offset = (0 as u32);
        }
        if ((*(resp)).hwid_bitmap_valid) != 0 {
            (*(plat_priv)).hwid_bitmap = (*(resp)).hwid_bitmap;
        }
        if (((*(plat_priv)).device_id) == ((((4369 as i32)) as u64))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_tgt_cap_send_sync\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"ol_cpr_cfg_ext is: %d\n\0".as_ptr()) as *mut u8), (((*(resp)).ol_cpr_cfg_ext_valid) as i32));
            if ((((*(plat_priv)).direct_cx_data_pin_mode) != 0) && (((((*(resp)).ol_cpr_cfg_ext_valid) as i32)) != 0)) {
                cnss_ol_cpr_cfg_ext_setup(plat_priv, (((&raw mut (*(resp)).ol_cpr_cfg_ext)) as *mut wlfw_pmu_cfg_ext_v01));
            }
        } else {
            if ((*(resp)).ol_cpr_cfg_valid) != 0 {
                cnss_aop_ol_cpr_cfg_setup(plat_priv, (((&raw mut (*(resp)).ol_cpr_cfg)) as *mut wlfw_pmu_cfg_v01));
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(plat_priv)).on_chip_pmic_devices_count))) { break '__kf_loop_2; }
                if ((((*(plat_priv)).board_info).board_id) == ((*((*(plat_priv)).on_chip_pmic_board_ids).wrapping_offset((i) as isize)))) {
                    buf = [123u8, 99u8, 108u8, 97u8, 115u8, 115u8, 58u8, 32u8, 119u8, 108u8, 97u8, 110u8, 95u8, 112u8, 100u8, 99u8, 44u8, 32u8, 115u8, 115u8, 58u8, 32u8, 114u8, 102u8, 44u8, 32u8, 114u8, 101u8, 115u8, 58u8, 32u8, 112u8, 100u8, 99u8, 44u8, 32u8, 101u8, 110u8, 97u8, 98u8, 108u8, 101u8, 58u8, 32u8, 48u8, 125u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8];
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_tgt_cap_send_sync\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Disabling WLAN PDC for board_id: %02x\n\0".as_ptr()) as *mut u8), ((*(plat_priv)).board_info).board_id);
                    ret = cnss_aop_send_msg(plat_priv, (((&raw mut (buf))) as *mut u8));
                    if ((ret) < ((0 as i32))) {
                        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_tgt_cap_send_sync\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Failed to Send AOP Msg\0".as_ptr()) as *mut u8));
                    }
                    break '__kf_loop_2;
                }
            }
        }
        if ((*(resp)).serial_id_valid) != 0 {
            (*(plat_priv)).serial_id = (*(resp)).serial_id;
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_tgt_cap_send_sync\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"serial id  0x%x 0x%x\n\0".as_ptr()) as *mut u8), ((*(resp)).serial_id).serial_id_msb, ((*(resp)).serial_id).serial_id_lsb);
        }
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_tgt_cap_send_sync\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Target capability: chip_id: 0x%x, chip_family: 0x%x, board_id: 0x%x, soc_id: 0x%x, otp_version: 0x%x\n\0".as_ptr()) as *mut u8), ((*(plat_priv)).chip_info).chip_id, ((*(plat_priv)).chip_info).chip_family, ((*(plat_priv)).board_info).board_id, ((*(plat_priv)).soc_info).soc_id, (*(plat_priv)).otp_version);
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_tgt_cap_send_sync\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"fw_version: 0x%x, fw_build_timestamp: %s, fw_build_id: %s, hwid_bitmap:0x%x\n\0".as_ptr()) as *mut u8), ((*(plat_priv)).fw_version_info).fw_version, (((&raw mut ((*(plat_priv)).fw_version_info).fw_build_timestamp)) as *mut u8), (((&raw mut (*(plat_priv)).fw_build_id)) as *mut u8), (((*(plat_priv)).hwid_bitmap) as i32));
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_tgt_cap_send_sync\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Hang event params, Length: 0x%x, Offset Address: 0x%x\n\0".as_ptr()) as *mut u8), (((*(plat_priv)).hang_event_data_len) as i32), (*(plat_priv)).hang_data_addr_offset);
        kfree(((req) as *const core::ffi::c_void));
        kfree(((resp) as *const core::ffi::c_void));
        return (0 as i32);
    } // label: out
    {
    }
    kfree(((req) as *const core::ffi::c_void));
    kfree(((resp) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 904
unsafe extern "C" fn cnss_bdf_type_to_str(mut bdf_type: u32) -> *mut u8 {
    match ((bdf_type) as i128) {
        0 | 1 => '__kf_sw_1: {
            return ((b"BDF\0".as_ptr()) as *mut u8);
        },
        4 => '__kf_sw_1: {
            return ((b"REGDB\0".as_ptr()) as *mut u8);
        },
        6 => '__kf_sw_1: {
            return ((b"HDS\0".as_ptr()) as *mut u8);
        },
        _ => '__kf_sw_1: {
            return ((b"UNKNOWN\0".as_ptr()) as *mut u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)
}

// source line 919
unsafe extern "C" fn cnss_get_bdf_file_name(mut plat_priv: *mut cnss_plat_data, mut bdf_type: u32, mut filename: *mut u8, mut filename_len: u32) -> i32 {
    let mut filename_tmp: [u8; 40] = core::mem::zeroed::<[u8; 40]>();
    let mut ret: i32 = (0 as i32);
    match ((bdf_type) as i128) {
        1 => '__kf_sw_1: {
            if (((((*((((&raw mut (*(plat_priv)).bdfname_dt)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) != ((0 as i32))) {
                snprintf((((&raw mut (filename_tmp))) as *mut u8), ((filename_len) as u64), ((b"%s\0".as_ptr()) as *const u8), (((&raw mut (*(plat_priv)).bdfname_dt)) as *mut u8));
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_bdf_file_name\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"filename_tmp:%s len:%d\n\0".as_ptr()) as *mut u8), (((&raw mut (filename_tmp))) as *mut u8), filename_len);
            } else {
                if ((((*(plat_priv)).board_info).board_id) == ((((255 as i32)) as u32))) {
                    if (((((*(plat_priv)).chip_info).chip_id) & ((((16 as i32)) as u32)))) != 0 {
                        snprintf((((&raw mut (filename_tmp))) as *mut u8), ((filename_len) as u64), ((b"bdwlang.elf\0".as_ptr()) as *const u8));
                    } else {
                        snprintf((((&raw mut (filename_tmp))) as *mut u8), ((filename_len) as u64), ((b"bdwlan.elf\0".as_ptr()) as *const u8));
                    }
                } else {
                    if ((((*(plat_priv)).board_info).board_id) < ((((255 as i32)) as u32))) {
                        if (((((*(plat_priv)).chip_info).chip_id) & ((((16 as i32)) as u32)))) != 0 {
                            snprintf((((&raw mut (filename_tmp))) as *mut u8), ((filename_len) as u64), ((b"bdwlang.e%02x\0".as_ptr()) as *const u8), ((*(plat_priv)).board_info).board_id);
                        } else {
                            snprintf((((&raw mut (filename_tmp))) as *mut u8), ((filename_len) as u64), ((b"bdwlan.e%02x\0".as_ptr()) as *const u8), ((*(plat_priv)).board_info).board_id);
                        }
                    } else {
                        snprintf((((&raw mut (filename_tmp))) as *mut u8), ((filename_len) as u64), ((b"bdwlan%02x.e%02x\0".as_ptr()) as *const u8), ((((((*(plat_priv)).board_info).board_id) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32))), ((((*(plat_priv)).board_info).board_id) & ((((255 as i32)) as u32))));
                    }
                }
            }
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            if ((((*(plat_priv)).board_info).board_id) == ((((255 as i32)) as u32))) {
                if (((((*(plat_priv)).chip_info).chip_id) & ((((16 as i32)) as u32)))) != 0 {
                    snprintf((((&raw mut (filename_tmp))) as *mut u8), ((filename_len) as u64), ((b"bdwlang.bin\0".as_ptr()) as *const u8));
                } else {
                    snprintf((((&raw mut (filename_tmp))) as *mut u8), ((filename_len) as u64), ((b"bdwlan.bin\0".as_ptr()) as *const u8));
                }
            } else {
                if ((((*(plat_priv)).board_info).board_id) < ((((255 as i32)) as u32))) {
                    if (((((*(plat_priv)).chip_info).chip_id) & ((((16 as i32)) as u32)))) != 0 {
                        snprintf((((&raw mut (filename_tmp))) as *mut u8), ((filename_len) as u64), ((b"bdwlang.b%02x\0".as_ptr()) as *const u8), ((*(plat_priv)).board_info).board_id);
                    } else {
                        snprintf((((&raw mut (filename_tmp))) as *mut u8), ((filename_len) as u64), ((b"bdwlan.b%02x\0".as_ptr()) as *const u8), ((*(plat_priv)).board_info).board_id);
                    }
                } else {
                    snprintf((((&raw mut (filename_tmp))) as *mut u8), ((filename_len) as u64), ((b"bdwlan%02x.b%02x\0".as_ptr()) as *const u8), ((((((*(plat_priv)).board_info).board_id) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32))), ((((*(plat_priv)).board_info).board_id) & ((((255 as i32)) as u32))));
                }
            }
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            snprintf((((&raw mut (filename_tmp))) as *mut u8), ((filename_len) as u64), ((b"regdb.bin\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            snprintf((((&raw mut (filename_tmp))) as *mut u8), ((filename_len) as u64), ((b"hds.bin\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_bdf_file_name\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Invalid BDF type: %d\n\0".as_ptr()) as *mut u8), ((*(plat_priv)).ctrl_params).bdf_type);
            ret = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    if (!((ret) != 0)) {
        cnss_bus_add_fw_prefix_name(plat_priv, filename, (((&raw mut (filename_tmp))) as *mut u8));
    }
    return ret;
}

// source line 1076
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_wlfw_bdf_dnld_send_sync(mut plat_priv: *mut cnss_plat_data, mut bdf_type: u32) -> i32 {
    let mut req: *mut wlfw_bdf_download_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_bdf_download_req_msg_v01);
    let mut resp: *mut wlfw_bdf_download_resp_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_bdf_download_resp_msg_v01);
    let mut txn: qmi_txn = core::mem::zeroed::<qmi_txn>();
    let mut filename: [u8; 40] = core::mem::zeroed::<[u8; 40]>();
    let mut fw_entry: *const firmware = (core::ptr::null_mut::<core::ffi::c_void>() as *const firmware);
    let mut temp: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut remaining: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut xo_ret: i32 = 0 as i32;
    let mut seg_retry: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                fw_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *const firmware);
                ret = (0 as i32);
                xo_ret = (0 as i32);
                seg_retry = (0 as i32);
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_bdf_dnld_send_sync\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Sending QMI_WLFW_BDF_DOWNLOAD_REQ_V01 message for bdf_type: %d (%s), state: 0x%lx\n\0".as_ptr()) as *mut u8), bdf_type, cnss_bdf_type_to_str(bdf_type), (*(plat_priv)).driver_state);
                req = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = vzalloc_noprof((6180u64));
    {
    }
} else {
    _res = vzalloc_noprof((6180u64));
}
_res } }) as *mut wlfw_bdf_download_req_msg_v01);
                if (!(!(req).is_null())) {
                    return ((12 as i32)).wrapping_neg();
                }
                resp = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((24u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((24u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut wlfw_bdf_download_resp_msg_v01);
                if (!(!(resp).is_null())) {
                    vfree(((req) as *const core::ffi::c_void));
                    return ((12 as i32)).wrapping_neg();
                }
                ret = cnss_get_bdf_file_name(plat_priv, bdf_type, (((&raw mut (filename))) as *mut u8), (((40u64)) as u32));
                if (ret) != 0 {
                    __kforge_lbl = 6; continue '__kforge_sm;
                }
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_bdf_dnld_send_sync\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Invoke firmware_request_nowarn for %s\n\0".as_ptr()) as *mut u8), (((&raw mut (filename))) as *mut u8));
                if ((bdf_type) == ((((4 as i32)) as u32))) {
                    ret = cnss_request_firmware_direct(plat_priv, (((&raw mut (fw_entry))) as *mut *const firmware), (((((&raw mut (filename))) as *mut u8)) as *const u8));
                } else {
                    ret = cnss_request_firmware_update_timer(plat_priv, (((&raw mut (fw_entry))) as *mut *const firmware), (((((&raw mut (filename))) as *mut u8)) as *const u8));
                }
                if (ret) != 0 {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_bdf_dnld_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to load %s: %s, ret: %d\n\0".as_ptr()) as *mut u8), cnss_bdf_type_to_str(bdf_type), (((&raw mut (filename))) as *mut u8), ret);
                    __kforge_lbl = 6; continue '__kforge_sm;
                }
                temp = (*(fw_entry)).data;
                remaining = (((*(fw_entry)).size) as u32);
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_bdf_dnld_send_sync\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Downloading %s: %s, size: %u\n\0".as_ptr()) as *mut u8), cnss_bdf_type_to_str(bdf_type), (((&raw mut (filename))) as *mut u8), remaining);
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_wcond_0
            1 => {
                if (!((remaining) != 0)) {
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                (*(req)).valid = (((1 as i32)) as u8);
                (*(req)).file_id_valid = (((1 as i32)) as u8);
                (*(req)).file_id = ((((*(plat_priv)).board_info).board_id) as i32);
                (*(req)).total_size_valid = (((1 as i32)) as u8);
                (*(req)).total_size = remaining;
                (*(req)).seg_id_valid = (((1 as i32)) as u8);
                (*(req)).data_valid = (((1 as i32)) as u8);
                (*(req)).end_valid = (((1 as i32)) as u8);
                (*(req)).bdf_type_valid = (((1 as i32)) as u8);
                (*(req)).bdf_type = ((bdf_type) as u8);
                if ((remaining) > ((((6144 as i32)) as u32))) {
                    (*(req)).data_len = (((6144 as i32)) as u32);
                } else {
                    (*(req)).data_len = remaining;
                    (*(req)).end = (((1 as i32)) as u8);
                }
                memcpy((((((&raw mut (*(req)).data)) as *mut u8)) as *mut core::ffi::c_void), ((temp) as *const core::ffi::c_void), (((*(req)).data_len) as u64));
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: bdf_seg_send
            2 => {
                ret = qmi_txn_init((((&raw mut (*(plat_priv)).qmi_wlfw)) as *mut qmi_handle), (((&raw mut (txn))) as *mut qmi_txn), (((((&raw mut (wlfw_bdf_download_resp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((resp) as *mut core::ffi::c_void));
                if ((ret) < ((0 as i32))) {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_bdf_dnld_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to initialize txn for QMI_WLFW_BDF_DOWNLOAD_REQ_V01 request for %s, error: %d\n\0".as_ptr()) as *mut u8), cnss_bdf_type_to_str(bdf_type), ret);
                    __kforge_lbl = 5; continue '__kforge_sm;
                }
                ret = ((qmi_send_request((((&raw mut (*(plat_priv)).qmi_wlfw)) as *mut qmi_handle), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sockaddr_qrtr), (((&raw mut (txn))) as *mut qmi_txn), (37 as i32), (((6182 as i32)) as u64), (((((&raw mut (wlfw_bdf_download_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((req) as *const core::ffi::c_void))) as i32);
                if ((ret) < ((0 as i32))) {
                    qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_bdf_dnld_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to send QMI_WLFW_BDF_DOWNLOAD_REQ_V01 request for %s, error: %d\n\0".as_ptr()) as *mut u8), cnss_bdf_type_to_str(bdf_type), ret);
                    __kforge_lbl = 5; continue '__kforge_sm;
                }
                ret = qmi_txn_wait((((&raw mut (txn))) as *mut qmi_txn), msecs_to_jiffies(((*(plat_priv)).ctrl_params).qmi_timeout));
                if ((ret) < ((0 as i32))) {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_bdf_dnld_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Timeout while waiting for FW response for QMI_WLFW_BDF_DOWNLOAD_REQ_V01 request for %s, err: %d\n\0".as_ptr()) as *mut u8), cnss_bdf_type_to_str(bdf_type), ret);
                    qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                if ((((((*(resp)).resp).result) as i32)) != ((0 as i32))) {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_bdf_dnld_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"FW response for QMI_WLFW_BDF_DOWNLOAD_REQ_V01 request for %s failed, result: %d, err: %d\n\0".as_ptr()) as *mut u8), cnss_bdf_type_to_str(bdf_type), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32));
                    ret = (((((*(resp)).resp).result) as i32)).wrapping_neg();
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                seg_retry = (0 as i32);
                { let __old = remaining; let __nv = __old.wrapping_sub((*(req)).data_len); remaining = __nv; __nv };
                { let __old = temp; let __nv = __old.wrapping_offset(((*(req)).data_len) as isize); temp = __nv; __nv };
                { let __lp = ((&raw mut (*(req)).seg_id)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                __kforge_lbl = 1; continue '__kforge_sm;
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: err_bdf_retry
            3 => {
                __kforge_lbl = 5; continue '__kforge_sm;
                __kforge_lbl = 1; continue '__kforge_sm;
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: __kf_wend_0
            4 => {
                release_firmware(fw_entry);
                if ((*(resp)).host_bdf_data_valid) != 0 {
                    if ((((*(resp)).host_bdf_data) & ((4 as u64)))) != 0 {
                        set_bit((((32 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
                    }
                    if (!(((((*(resp)).host_bdf_data) & ((1 as u64)))) != 0)) {
                        cnss_enable_int_pow_amp_vreg(plat_priv);
                    }
                    (*(plat_priv)).cbc_file_download = ((((*(resp)).host_bdf_data) & ((2 as u64)))) != 0;
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_bdf_dnld_send_sync\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"Host BDF config: HW_XPA: %d CalDB: %d Radio OFF: %d\n\0".as_ptr()) as *mut u8), (((*(resp)).host_bdf_data) & ((1 as u64))), (((*(plat_priv)).cbc_file_download) as i32), (((*(resp)).host_bdf_data) & ((4 as u64))));
                }
                if ((*(resp)).xo_trim_val_valid) != 0 {
                    ((*(plat_priv)).xo_trim_conf).trim_val = (*(resp)).xo_trim_val;
                    ret = cnss_xo_trim_perform((((&raw mut (*(plat_priv)).xo_trim_conf)) as *mut cnss_xo_trim_config));
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_bdf_dnld_send_sync\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"XO\xe2\x80\x91trim: received %u, result %d (final %u)\n\0".as_ptr()) as *mut u8), (((*(resp)).xo_trim_val) as i32), ret, ((((*(plat_priv)).xo_trim_conf).trim_val) as i32));
                    xo_ret = cnss_wlfw_xo_trim_result_send_sync(plat_priv, ret);
                    if (xo_ret) != 0 {
                        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_bdf_dnld_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"XO\xe2\x80\x91trim result notify failed: %d\n\0".as_ptr()) as *mut u8), xo_ret);
                    }
                }
                vfree(((req) as *const core::ffi::c_void));
                kfree(((resp) as *const core::ffi::c_void));
                return (0 as i32);
                __kforge_lbl = 5;
                continue '__kforge_sm;
            }
            // label: err_send
            5 => {
                release_firmware(fw_entry);
                __kforge_lbl = 6;
                continue '__kforge_sm;
            }
            // label: err_req_fw
            6 => {
                if (!(((((((bdf_type) == ((((4 as i32)) as u32)))) || (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((16 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((16 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0))) || (((ret) == (((11 as i32)).wrapping_neg())))))) {
                    {
                        {
                        }
                    }
                }
                vfree(((req) as *const core::ffi::c_void));
                kfree(((resp) as *const core::ffi::c_void));
                return ret;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 1275
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_wlfw_soft_sku_dnld_send_sync(mut plat_priv: *mut cnss_plat_data) -> i32 {
    let mut req: *mut wlfw_soft_sku_info_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_soft_sku_info_req_msg_v01);
    let mut resp: *mut wlfw_soft_sku_info_resp_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_soft_sku_info_resp_msg_v01);
    let mut txn: qmi_txn = core::mem::zeroed::<qmi_txn>();
    let mut sku_license_mem: *mut cnss_fw_mem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_fw_mem);
    let mut ret: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        sku_license_mem = (((&raw mut (*(plat_priv)).sku_license_mem)) as *mut cnss_fw_mem);
        ret = (0 as i32);
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_soft_sku_dnld_send_sync\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Sending Soft SKU information message, state: 0x%lx\n\0".as_ptr()) as *mut u8), (*(plat_priv)).driver_state);
        if (((((*(plat_priv)).device_id) != ((((4366 as i32)) as u64)))) && ((((*(plat_priv)).device_id) != ((((4369 as i32)) as u64))))) {
            return (0 as i32);
        }
        req = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((16u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((16u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut wlfw_soft_sku_info_req_msg_v01);
        if (!(!(req).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        resp = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut wlfw_soft_sku_info_resp_msg_v01);
        if (!(!(resp).is_null())) {
            kfree(((req) as *const core::ffi::c_void));
            return ((12 as i32)).wrapping_neg();
        }
        if (((!(((*(sku_license_mem)).pa) != 0))) || ((!(((*(sku_license_mem)).size) != 0)))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_soft_sku_dnld_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Memory for Soft SKU is not available\n\0".as_ptr()) as *mut u8));
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_soft_sku_dnld_send_sync\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Soft SKU memory, va: 0x%pK, pa: %pa, size: 0x%zx\n\0".as_ptr()) as *mut u8), (*(sku_license_mem)).va, (((&raw mut (*(sku_license_mem)).pa)) as *mut u64), (*(sku_license_mem)).size);
        (*(req)).addr = (*(sku_license_mem)).pa;
        (*(req)).size = (((*(sku_license_mem)).size) as u32);
        ret = qmi_txn_init((((&raw mut (*(plat_priv)).qmi_wlfw)) as *mut qmi_handle), (((&raw mut (txn))) as *mut qmi_txn), (((((&raw mut (wlfw_soft_sku_info_resp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((resp) as *mut core::ffi::c_void));
        if ((ret) < ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_soft_sku_dnld_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to initialize txn for Soft SKU information request, err: %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        }
        ret = ((qmi_send_request((((&raw mut (*(plat_priv)).qmi_wlfw)) as *mut qmi_handle), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sockaddr_qrtr), (((&raw mut (txn))) as *mut qmi_txn), (96 as i32), (((18 as i32)) as u64), (((((&raw mut (wlfw_soft_sku_info_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((req) as *const core::ffi::c_void))) as i32);
        if ((ret) < ((0 as i32))) {
            qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_soft_sku_dnld_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to send Soft SKU information request, err: %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        }
        ret = qmi_txn_wait((((&raw mut (txn))) as *mut qmi_txn), msecs_to_jiffies(((*(plat_priv)).ctrl_params).qmi_timeout));
        if ((ret) < ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_soft_sku_dnld_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to wait for response of Soft SKU information request, err: %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        }
        if ((((((*(resp)).resp).result) as i32)) != ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_soft_sku_dnld_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Soft SKU information request failed, result: %d, err: %d\n\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32));
            ret = (((((*(resp)).resp).result) as i32)).wrapping_neg();
            break '__lbl_out;
        }
        kfree(((req) as *const core::ffi::c_void));
        kfree(((resp) as *const core::ffi::c_void));
        return (0 as i32);
    } // label: out
    kfree(((req) as *const core::ffi::c_void));
    kfree(((resp) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 1356
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_wlfw_tme_patch_dnld_send_sync(mut plat_priv: *mut cnss_plat_data, mut file: i32) -> i32 {
    let mut req: *mut wlfw_tme_lite_info_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_tme_lite_info_req_msg_v01);
    let mut resp: *mut wlfw_tme_lite_info_resp_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_tme_lite_info_resp_msg_v01);
    let mut txn: qmi_txn = core::mem::zeroed::<qmi_txn>();
    let mut tme_lite_mem: *mut cnss_fw_mem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_fw_mem);
    let mut ret: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        tme_lite_mem = (((&raw mut (*(plat_priv)).tme_lite_mem)) as *mut cnss_fw_mem);
        ret = (0 as i32);
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_tme_patch_dnld_send_sync\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Sending TME patch information message, state: 0x%lx\n\0".as_ptr()) as *mut u8), (*(plat_priv)).driver_state);
        if (((((*(plat_priv)).device_id) != ((((4366 as i32)) as u64)))) && ((((*(plat_priv)).device_id) != ((((4369 as i32)) as u64))))) {
            return (0 as i32);
        }
        req = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((24u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((24u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut wlfw_tme_lite_info_req_msg_v01);
        if (!(!(req).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        resp = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut wlfw_tme_lite_info_resp_msg_v01);
        if (!(!(resp).is_null())) {
            kfree(((req) as *const core::ffi::c_void));
            return ((12 as i32)).wrapping_neg();
        }
        if (((!(((*(tme_lite_mem)).pa) != 0))) || ((!(((*(tme_lite_mem)).size) != 0)))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_tme_patch_dnld_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Memory for TME patch is not available\n\0".as_ptr()) as *mut u8));
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_tme_patch_dnld_send_sync\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"TME-L patch memory, va: 0x%pK, pa: %pa, size: 0x%zx\n\0".as_ptr()) as *mut u8), (*(tme_lite_mem)).va, (((&raw mut (*(tme_lite_mem)).pa)) as *mut u64), (*(tme_lite_mem)).size);
        (*(req)).tme_file = file;
        (*(req)).addr = ((*(plat_priv)).tme_lite_mem).pa;
        (*(req)).size = ((((*(plat_priv)).tme_lite_mem).size) as u32);
        ret = qmi_txn_init((((&raw mut (*(plat_priv)).qmi_wlfw)) as *mut qmi_handle), (((&raw mut (txn))) as *mut qmi_txn), (((((&raw mut (wlfw_tme_lite_info_resp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((resp) as *mut core::ffi::c_void));
        if ((ret) < ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_tme_patch_dnld_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to initialize txn for TME patch information request, err: %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        }
        ret = ((qmi_send_request((((&raw mut (*(plat_priv)).qmi_wlfw)) as *mut qmi_handle), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sockaddr_qrtr), (((&raw mut (txn))) as *mut qmi_txn), (91 as i32), (((25 as i32)) as u64), (((((&raw mut (wlfw_tme_lite_info_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((req) as *const core::ffi::c_void))) as i32);
        if ((ret) < ((0 as i32))) {
            qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_tme_patch_dnld_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to send TME patch information request, err: %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        }
        ret = qmi_txn_wait((((&raw mut (txn))) as *mut qmi_txn), msecs_to_jiffies(((*(plat_priv)).ctrl_params).qmi_timeout));
        if ((ret) < ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_tme_patch_dnld_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to wait for response of TME patch information request, err: %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        }
        if ((((((*(resp)).resp).result) as i32)) != ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_tme_patch_dnld_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"TME patch information request failed, result: %d, err: %d\n\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32));
            ret = (((((*(resp)).resp).result) as i32)).wrapping_neg();
            break '__lbl_out;
        }
        kfree(((req) as *const core::ffi::c_void));
        kfree(((resp) as *const core::ffi::c_void));
        return (0 as i32);
    } // label: out
    kfree(((req) as *const core::ffi::c_void));
    kfree(((resp) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 1438
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_wlfw_tme_opt_file_dnld_send_sync(mut plat_priv: *mut cnss_plat_data, mut file: i32) -> i32 {
    let mut req: *mut wlfw_tme_lite_info_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_tme_lite_info_req_msg_v01);
    let mut resp: *mut wlfw_tme_lite_info_resp_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_tme_lite_info_resp_msg_v01);
    let mut txn: qmi_txn = core::mem::zeroed::<qmi_txn>();
    let mut tme_opt_file_mem: *mut cnss_fw_mem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_fw_mem);
    let mut file_name: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ret: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        tme_opt_file_mem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_fw_mem);
        file_name = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        ret = (0 as i32);
        if (((((((*(plat_priv)).device_id) != ((((4366 as i32)) as u64)))) && ((((*(plat_priv)).device_id) != ((((4369 as i32)) as u64)))))) && ((((*(plat_priv)).device_id) != ((((4370 as i32)) as u64))))) {
            return (0 as i32);
        }
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_tme_opt_file_dnld_send_sync\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Sending TME opt file information message, state: 0x%lx\n\0".as_ptr()) as *mut u8), (*(plat_priv)).driver_state);
        req = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((24u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((24u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut wlfw_tme_lite_info_req_msg_v01);
        if (!(!(req).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        resp = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut wlfw_tme_lite_info_resp_msg_v01);
        if (!(!(resp).is_null())) {
            kfree(((req) as *const core::ffi::c_void));
            return ((12 as i32)).wrapping_neg();
        }
        if ((file) == ((1 as i32))) {
            tme_opt_file_mem = (((((((&raw mut (*(plat_priv)).tme_opt_file_mem)) as *mut cnss_fw_mem)).wrapping_offset(((0 as i32)) as isize))) as *mut cnss_fw_mem);
            file_name = ((b"%s_sec.dat\0".as_ptr()) as *mut u8);
        } else {
            if ((file) == ((2 as i32))) {
                tme_opt_file_mem = (((((((&raw mut (*(plat_priv)).tme_opt_file_mem)) as *mut cnss_fw_mem)).wrapping_offset(((1 as i32)) as isize))) as *mut cnss_fw_mem);
                file_name = ((b"%s_rpr.bin\0".as_ptr()) as *mut u8);
            } else {
                if ((file) == ((3 as i32))) {
                    tme_opt_file_mem = (((((((&raw mut (*(plat_priv)).tme_opt_file_mem)) as *mut cnss_fw_mem)).wrapping_offset(((2 as i32)) as isize))) as *mut cnss_fw_mem);
                    file_name = ((b"%s_dpr.bin\0".as_ptr()) as *mut u8);
                }
            }
        }
        if (((((!(!(tme_opt_file_mem).is_null()))) || ((!(((*(tme_opt_file_mem)).pa) != 0))))) || ((!(((*(tme_opt_file_mem)).size) != 0)))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_tme_opt_file_dnld_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Memory for TME opt file is not available\n\0".as_ptr()) as *mut u8));
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_tme_opt_file_dnld_send_sync\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"TME opt file %s memory, va: 0x%pK, pa: %pa, size: 0x%zx\n\0".as_ptr()) as *mut u8), file_name, (*(tme_opt_file_mem)).va, (((&raw mut (*(tme_opt_file_mem)).pa)) as *mut u64), (*(tme_opt_file_mem)).size);
        (*(req)).tme_file = file;
        (*(req)).addr = (*(tme_opt_file_mem)).pa;
        (*(req)).size = (((*(tme_opt_file_mem)).size) as u32);
        ret = qmi_txn_init((((&raw mut (*(plat_priv)).qmi_wlfw)) as *mut qmi_handle), (((&raw mut (txn))) as *mut qmi_txn), (((((&raw mut (wlfw_tme_lite_info_resp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((resp) as *mut core::ffi::c_void));
        if ((ret) < ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_tme_opt_file_dnld_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to initialize txn for TME opt file information request, err: %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        }
        ret = ((qmi_send_request((((&raw mut (*(plat_priv)).qmi_wlfw)) as *mut qmi_handle), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sockaddr_qrtr), (((&raw mut (txn))) as *mut qmi_txn), (91 as i32), (((25 as i32)) as u64), (((((&raw mut (wlfw_tme_lite_info_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((req) as *const core::ffi::c_void))) as i32);
        if ((ret) < ((0 as i32))) {
            qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_tme_opt_file_dnld_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to send TME opt file information request, err: %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        }
        ret = qmi_txn_wait((((&raw mut (txn))) as *mut qmi_txn), msecs_to_jiffies(((*(plat_priv)).ctrl_params).qmi_timeout));
        if ((ret) < ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_tme_opt_file_dnld_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to wait for response of TME opt file information request, err: %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        }
        if ((((((*(resp)).resp).result) as i32)) != ((0 as i32))) {
            ret = (((((*(resp)).resp).result) as i32)).wrapping_neg();
            if ((((((*(resp)).resp).error) as i32)) == ((83 as i32))) {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_tme_opt_file_dnld_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"TME Power On failed\n\0".as_ptr()) as *mut u8));
                break '__lbl_out;
            } else {
                if ((((((*(resp)).resp).error) as i32)) == ((2 as i32))) {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_tme_opt_file_dnld_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"malloc SRAM failed\n\0".as_ptr()) as *mut u8));
                    break '__lbl_out;
                }
            }
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_tme_opt_file_dnld_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"TME opt file information request failed, result: %d, err: %d\n\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32));
            break '__lbl_out;
        }
        kfree(((req) as *const core::ffi::c_void));
        kfree(((resp) as *const core::ffi::c_void));
        return (0 as i32);
    } // label: out
    {
    }
    kfree(((req) as *const core::ffi::c_void));
    kfree(((resp) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 1542
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_wlfw_m3_dnld_send_sync(mut plat_priv: *mut cnss_plat_data) -> i32 {
    let mut req: *mut wlfw_m3_info_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_m3_info_req_msg_v01);
    let mut resp: *mut wlfw_m3_info_resp_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_m3_info_resp_msg_v01);
    let mut txn: qmi_txn = core::mem::zeroed::<qmi_txn>();
    let mut m3_mem: *mut cnss_fw_mem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_fw_mem);
    let mut ret: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        m3_mem = (((&raw mut (*(plat_priv)).m3_mem)) as *mut cnss_fw_mem);
        ret = (0 as i32);
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_m3_dnld_send_sync\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Sending M3 information message, state: 0x%lx\n\0".as_ptr()) as *mut u8), (*(plat_priv)).driver_state);
        req = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((16u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((16u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut wlfw_m3_info_req_msg_v01);
        if (!(!(req).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        resp = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut wlfw_m3_info_resp_msg_v01);
        if (!(!(resp).is_null())) {
            kfree(((req) as *const core::ffi::c_void));
            return ((12 as i32)).wrapping_neg();
        }
        if (((!(((*(m3_mem)).pa) != 0))) || ((!(((*(m3_mem)).size) != 0)))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_m3_dnld_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Memory for M3 is not available\n\0".as_ptr()) as *mut u8));
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_m3_dnld_send_sync\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"M3 memory, va: 0x%pK, pa: %pa, size: 0x%zx\n\0".as_ptr()) as *mut u8), (*(m3_mem)).va, (((&raw mut (*(m3_mem)).pa)) as *mut u64), (*(m3_mem)).size);
        (*(req)).addr = ((*(plat_priv)).m3_mem).pa;
        (*(req)).size = ((((*(plat_priv)).m3_mem).size) as u32);
        ret = qmi_txn_init((((&raw mut (*(plat_priv)).qmi_wlfw)) as *mut qmi_handle), (((&raw mut (txn))) as *mut qmi_txn), (((((&raw mut (wlfw_m3_info_resp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((resp) as *mut core::ffi::c_void));
        if ((ret) < ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_m3_dnld_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to initialize txn for M3 information request, err: %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        }
        ret = ((qmi_send_request((((&raw mut (*(plat_priv)).qmi_wlfw)) as *mut qmi_handle), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sockaddr_qrtr), (((&raw mut (txn))) as *mut qmi_txn), (60 as i32), (((18 as i32)) as u64), (((((&raw mut (wlfw_m3_info_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((req) as *const core::ffi::c_void))) as i32);
        if ((ret) < ((0 as i32))) {
            qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_m3_dnld_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to send M3 information request, err: %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        }
        ret = qmi_txn_wait((((&raw mut (txn))) as *mut qmi_txn), msecs_to_jiffies(((*(plat_priv)).ctrl_params).qmi_timeout));
        if ((ret) < ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_m3_dnld_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to wait for response of M3 information request, err: %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        }
        if ((((((*(resp)).resp).result) as i32)) != ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_m3_dnld_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"M3 information request failed, result: %d, err: %d\n\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32));
            ret = (((((*(resp)).resp).result) as i32)).wrapping_neg();
            break '__lbl_out;
        }
        kfree(((req) as *const core::ffi::c_void));
        kfree(((resp) as *const core::ffi::c_void));
        return (0 as i32);
    } // label: out
    {
    }
    kfree(((req) as *const core::ffi::c_void));
    kfree(((resp) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 1619
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_wlfw_aux_dnld_send_sync(mut plat_priv: *mut cnss_plat_data) -> i32 {
    let mut req: *mut wlfw_aux_uc_info_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_aux_uc_info_req_msg_v01);
    let mut resp: *mut wlfw_aux_uc_info_resp_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_aux_uc_info_resp_msg_v01);
    let mut txn: qmi_txn = core::mem::zeroed::<qmi_txn>();
    let mut aux_mem: *mut cnss_fw_mem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_fw_mem);
    let mut ret: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        aux_mem = (((&raw mut (*(plat_priv)).aux_mem)) as *mut cnss_fw_mem);
        ret = (0 as i32);
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_aux_dnld_send_sync\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Sending QMI_WLFW_AUX_UC_INFO_REQ_V01 message, state: 0x%lx\n\0".as_ptr()) as *mut u8), (*(plat_priv)).driver_state);
        req = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((16u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((16u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut wlfw_aux_uc_info_req_msg_v01);
        if (!(!(req).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        resp = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut wlfw_aux_uc_info_resp_msg_v01);
        if (!(!(resp).is_null())) {
            kfree(((req) as *const core::ffi::c_void));
            return ((12 as i32)).wrapping_neg();
        }
        if (((!(((*(aux_mem)).pa) != 0))) || ((!(((*(aux_mem)).size) != 0)))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_aux_dnld_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Memory for AUX is not available\n\0".as_ptr()) as *mut u8));
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_aux_dnld_send_sync\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"AUX memory, va: 0x%pK, pa: %pa, size: 0x%zx\n\0".as_ptr()) as *mut u8), (*(aux_mem)).va, (((&raw mut (*(aux_mem)).pa)) as *mut u64), (*(aux_mem)).size);
        (*(req)).addr = ((*(plat_priv)).aux_mem).pa;
        (*(req)).size = ((((*(plat_priv)).aux_mem).size) as u32);
        ret = qmi_txn_init((((&raw mut (*(plat_priv)).qmi_wlfw)) as *mut qmi_handle), (((&raw mut (txn))) as *mut qmi_txn), (((((&raw mut (wlfw_aux_uc_info_resp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((resp) as *mut core::ffi::c_void));
        if ((ret) < ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_aux_dnld_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to initialize txn for QMI_WLFW_AUX_UC_INFO_REQ_V01 request, err: %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        }
        ret = ((qmi_send_request((((&raw mut (*(plat_priv)).qmi_wlfw)) as *mut qmi_handle), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sockaddr_qrtr), (((&raw mut (txn))) as *mut qmi_txn), (90 as i32), (((18 as i32)) as u64), (((((&raw mut (wlfw_aux_uc_info_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((req) as *const core::ffi::c_void))) as i32);
        if ((ret) < ((0 as i32))) {
            qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_aux_dnld_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to send QMI_WLFW_AUX_UC_INFO_REQ_V01 request, err: %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        }
        ret = qmi_txn_wait((((&raw mut (txn))) as *mut qmi_txn), msecs_to_jiffies(((*(plat_priv)).ctrl_params).qmi_timeout));
        if ((ret) < ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_aux_dnld_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to wait for response of QMI_WLFW_AUX_UC_INFO_REQ_V01 request, err: %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        }
        if ((((((*(resp)).resp).result) as i32)) != ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_aux_dnld_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"QMI_WLFW_AUX_UC_INFO_REQ_V01 request failed, result: %d, err: %d\n\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32));
            ret = (((((*(resp)).resp).result) as i32)).wrapping_neg();
            break '__lbl_out;
        }
        kfree(((req) as *const core::ffi::c_void));
        kfree(((resp) as *const core::ffi::c_void));
        return (0 as i32);
    } // label: out
    {
    }
    kfree(((req) as *const core::ffi::c_void));
    kfree(((resp) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 1696
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_wlfw_wlan_mac_req_send_sync(mut plat_priv: *mut cnss_plat_data, mut mac: *mut u8, mut mac_len: u32) -> i32 {
    let mut req: wlfw_mac_addr_req_msg_v01 = core::mem::zeroed::<wlfw_mac_addr_req_msg_v01>();
    let mut resp: wlfw_mac_addr_resp_msg_v01 = core::mem::zeroed::<wlfw_mac_addr_resp_msg_v01>();
    let mut txn: qmi_txn = core::mem::zeroed::<qmi_txn>();
    let mut ret: i32 = 0 as i32;
    '__lbl_out: {
        resp = { let mut __init: wlfw_mac_addr_resp_msg_v01 = core::mem::zeroed();
__init };
        if (((((!(!(plat_priv).is_null()))) || ((!(!(mac).is_null()))))) || (((mac_len) != ((((6 as i32)) as u32))))) {
            return ((22 as i32)).wrapping_neg();
        }
        ret = qmi_txn_init((((&raw mut (*(plat_priv)).qmi_wlfw)) as *mut qmi_handle), (((&raw mut (txn))) as *mut qmi_txn), (((((&raw mut (wlfw_mac_addr_resp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), (((((&raw mut (resp))) as *mut wlfw_mac_addr_resp_msg_v01)) as *mut core::ffi::c_void));
        if ((ret) < ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_wlan_mac_req_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to initialize txn for mac req, err: %d\n\0".as_ptr()) as *mut u8), ret);
            ret = ((5 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_wlan_mac_req_send_sync\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Sending WLAN mac req [%pM], state: 0x%lx\n\0".as_ptr()) as *mut u8), mac, (*(plat_priv)).driver_state);
        memcpy((((((&raw mut (req).mac_addr)) as *mut u8)) as *mut core::ffi::c_void), ((mac) as *const core::ffi::c_void), ((mac_len) as u64));
        (req).mac_addr_valid = (((1 as i32)) as u8);
        ret = ((qmi_send_request((((&raw mut (*(plat_priv)).qmi_wlfw)) as *mut qmi_handle), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sockaddr_qrtr), (((&raw mut (txn))) as *mut qmi_txn), (51 as i32), (((9 as i32)) as u64), (((((&raw mut (wlfw_mac_addr_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), (((((&raw mut (req))) as *mut wlfw_mac_addr_req_msg_v01)) as *const core::ffi::c_void))) as i32);
        if ((ret) < ((0 as i32))) {
            qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_wlan_mac_req_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to send mac req, err: %d\n\0".as_ptr()) as *mut u8), ret);
            ret = ((5 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        ret = qmi_txn_wait((((&raw mut (txn))) as *mut qmi_txn), msecs_to_jiffies(((*(plat_priv)).ctrl_params).qmi_timeout));
        if ((ret) < ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_wlan_mac_req_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to wait for resp of mac req, err: %d\n\0".as_ptr()) as *mut u8), ret);
            ret = ((5 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        if ((((((resp).resp).result) as i32)) != ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_wlan_mac_req_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"WLAN mac req failed, result: %d, err: %d\n\0".as_ptr()) as *mut u8), ((((resp).resp).result) as i32));
            ret = (((((resp).resp).result) as i32)).wrapping_neg();
        }
    } // label: out
    return ret;
    0 as i32
}

// source line 1749
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_wlfw_qdss_data_send_sync(mut plat_priv: *mut cnss_plat_data, mut file_name: *mut u8, mut total_size: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut req: *mut wlfw_qdss_trace_data_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_qdss_trace_data_req_msg_v01);
    let mut resp: *mut wlfw_qdss_trace_data_resp_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_qdss_trace_data_resp_msg_v01);
    let mut p_qdss_trace_data_temp: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut p_qdss_trace_data: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut remaining: u32 = 0 as u32;
    let mut txn: qmi_txn = core::mem::zeroed::<qmi_txn>();
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_end: {
        '__lbl_fail: {
            ret = (0 as i32);
            p_qdss_trace_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_qdss_data_send_sync\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"%s\n\0".as_ptr()) as *mut u8), ((b"cnss_wlfw_qdss_data_send_sync\0".as_ptr()) as *const u8));
            req = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut wlfw_qdss_trace_data_req_msg_v01);
            if (!(!(req).is_null())) {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_qdss_data_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: failed to allocate req mem: %zu\n\0".as_ptr()) as *mut u8), ((b"cnss_wlfw_qdss_data_send_sync\0".as_ptr()) as *const u8), (4u64));
                return ((12 as i32)).wrapping_neg();
            }
            resp = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = vzalloc_noprof((6176u64));
    {
    }
} else {
    _res__1 = vzalloc_noprof((6176u64));
}
_res__1 } }) as *mut wlfw_qdss_trace_data_resp_msg_v01);
            if (!(!(resp).is_null())) {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_qdss_data_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: failed to allocate resp mem: %zu\n\0".as_ptr()) as *mut u8), ((b"cnss_wlfw_qdss_data_send_sync\0".as_ptr()) as *const u8), (6176u64));
                kfree(((req) as *const core::ffi::c_void));
                return ((12 as i32)).wrapping_neg();
            }
            p_qdss_trace_data = (({ { let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__3 = vzalloc_noprof(((total_size) as u64));
    {
    }
} else {
    _res__3 = vzalloc_noprof(((total_size) as u64));
}
_res__3 } }) as *mut u8);
            if (!(!(p_qdss_trace_data).is_null())) {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_qdss_data_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: failed to allocate qdss trace data: %zu\n\0".as_ptr()) as *mut u8), ((b"cnss_wlfw_qdss_data_send_sync\0".as_ptr()) as *const u8), total_size);
                ret = (12 as i32);
                break '__lbl_end;
            }
            remaining = total_size;
            p_qdss_trace_data_temp = p_qdss_trace_data;
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_qdss_data_send_sync\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"qdss trace data of total size %u and response end at %u\n\0".as_ptr()) as *mut u8), remaining, (((*(resp)).end) as i32));
            '__kf_loop_1: while (((remaining) != 0) && ((((((*(resp)).end) as i32)) == ((0 as i32))))) {
                ret = qmi_txn_init((((&raw mut (*(plat_priv)).qmi_wlfw)) as *mut qmi_handle), (((&raw mut (txn))) as *mut qmi_txn), (((((&raw mut (wlfw_qdss_trace_data_resp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((resp) as *mut core::ffi::c_void));
                if ((ret) < ((0 as i32))) {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_qdss_data_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Fail to init txn for QDSS trace resp %d\n\0".as_ptr()) as *mut u8), ret);
                    break '__lbl_fail;
                }
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_qdss_data_send_sync\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"sending qdss trace qmi data req\n\0".as_ptr()) as *mut u8));
                ret = ((qmi_send_request((((&raw mut (*(plat_priv)).qmi_wlfw)) as *mut qmi_handle), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sockaddr_qrtr), (((&raw mut (txn))) as *mut qmi_txn), (66 as i32), (((7 as i32)) as u64), (((((&raw mut (wlfw_qdss_trace_data_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((req) as *const core::ffi::c_void))) as i32);
                if ((ret) < ((0 as i32))) {
                    qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_qdss_data_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Fail to send QDSS trace data req %d\n\0".as_ptr()) as *mut u8), ret);
                    break '__lbl_fail;
                }
                ret = qmi_txn_wait((((&raw mut (txn))) as *mut qmi_txn), ((((*(plat_priv)).ctrl_params).qmi_timeout) as u64));
                if ((ret) < ((0 as i32))) {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_qdss_data_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"QDSS trace resp wait failed with rc %d\n\0".as_ptr()) as *mut u8), ret);
                    break '__lbl_fail;
                } else {
                    if ((((((*(resp)).resp).result) as i32)) != ((0 as i32))) {
                        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_qdss_data_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"QMI QDSS trace request rejected, result:%d error:%d\n\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32));
                        ret = (((((*(resp)).resp).result) as i32)).wrapping_neg();
                        break '__lbl_fail;
                    } else {
                        ret = (0 as i32);
                    }
                }
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_qdss_data_send_sync\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"%s: response total size  %d data len %d\0".as_ptr()) as *mut u8), ((b"cnss_wlfw_qdss_data_send_sync\0".as_ptr()) as *const u8), (*(resp)).total_size, (*(resp)).data_len);
                if (((((((((((((*(resp)).total_size_valid) as i32)) == ((1 as i32)))) && ((((*(resp)).total_size) == (total_size))))) && ((((((((*(resp)).seg_id_valid) as i32)) == ((1 as i32)))) && ((((*(resp)).seg_id) == ((*(req)).seg_id))))))) && ((((((((*(resp)).data_valid) as i32)) == ((1 as i32)))) && ((((*(resp)).data_len) <= ((((6144 as i32)) as u32)))))))) && ((((*(resp)).data_len) <= (remaining)))) {
                    memcpy(((p_qdss_trace_data_temp) as *mut core::ffi::c_void), (((((&raw mut (*(resp)).data)) as *mut u8)) as *const core::ffi::c_void), (((*(resp)).data_len) as u64));
                } else {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_qdss_data_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Unmatched qdss trace data, Expect total_size %u, seg_id %u, Recv total_size_valid %u, total_size %u, seg_id_valid %u, seg_id %u, data_len_valid %u, data_len %u\0".as_ptr()) as *mut u8), ((b"cnss_wlfw_qdss_data_send_sync\0".as_ptr()) as *const u8), total_size, (*(req)).seg_id, (((*(resp)).total_size_valid) as i32), (*(resp)).total_size, (((*(resp)).seg_id_valid) as i32), (*(resp)).seg_id, (((*(resp)).data_valid) as i32), (*(resp)).data_len);
                    ret = ((1 as i32)).wrapping_neg();
                    break '__lbl_fail;
                }
                { let __old = remaining; let __nv = __old.wrapping_sub((*(resp)).data_len); remaining = __nv; __nv };
                { let __old = p_qdss_trace_data_temp; let __nv = __old.wrapping_offset(((*(resp)).data_len) as isize); p_qdss_trace_data_temp = __nv; __nv };
                { let __lp = ((&raw mut (*(req)).seg_id)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            }
            if ((((remaining) == ((0 as u32)))) && (((((((*(resp)).end_valid) as i32)) != 0) && (((((*(resp)).end) as i32)) != 0)))) {
                ret = cnss_genl_send_msg(((p_qdss_trace_data) as *mut core::ffi::c_void), (((1 as i32)) as u8), file_name, total_size);
                if ((ret) < ((0 as i32))) {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_qdss_data_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Fail to save QDSS trace data: %d\n\0".as_ptr()) as *mut u8), ret);
                    ret = ((1 as i32)).wrapping_neg();
                    break '__lbl_fail;
                }
            } else {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_qdss_data_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: QDSS trace file corrupted: remaining %u, end_valid %u, end %u\0".as_ptr()) as *mut u8), ((b"cnss_wlfw_qdss_data_send_sync\0".as_ptr()) as *const u8), remaining, (((*(resp)).end_valid) as i32), (((*(resp)).end) as i32));
                ret = ((1 as i32)).wrapping_neg();
                break '__lbl_fail;
            }
        } // label: fail
        vfree(((p_qdss_trace_data) as *const core::ffi::c_void));
    } // label: end
    kfree(((req) as *const core::ffi::c_void));
    vfree(((resp) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 1886
unsafe extern "C" fn cnss_get_qdss_cfg_filename(mut plat_priv: *mut cnss_plat_data, mut filename: *mut u8, mut filename_len: u32, mut fallback_file: bool) {
    let mut filename_tmp: [u8; 40] = core::mem::zeroed::<[u8; 40]>();
    let mut build_str: *mut u8 = ((b"perf_\0".as_ptr()) as *mut u8);
    if fallback_file {
        build_str = ((b"\0".as_ptr()) as *mut u8);
    }
    if ((((*(plat_priv)).device_version).major_version) == ((((2 as i32)) as u32))) {
        snprintf((((&raw mut (filename_tmp))) as *mut u8), ((filename_len) as u64), ((b"qdss_trace_config_%s%s.cfg\0".as_ptr()) as *const u8), build_str, ((b"v2\0".as_ptr()) as *mut u8));
    } else {
        snprintf((((&raw mut (filename_tmp))) as *mut u8), ((filename_len) as u64), ((b"qdss_trace_config_%s%s.cfg\0".as_ptr()) as *const u8), build_str, ((b"v1\0".as_ptr()) as *mut u8));
    }
    cnss_bus_add_fw_prefix_name(plat_priv, filename, (((&raw mut (filename_tmp))) as *mut u8));
}

// source line 1906
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_wlfw_qdss_dnld_send_sync(mut plat_priv: *mut cnss_plat_data) -> i32 {
    let mut req: *mut wlfw_qdss_trace_config_download_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_qdss_trace_config_download_req_msg_v01);
    let mut resp: *mut wlfw_qdss_trace_config_download_resp_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_qdss_trace_config_download_resp_msg_v01);
    let mut txn: qmi_txn = core::mem::zeroed::<qmi_txn>();
    let mut fw_entry: *const firmware = (core::ptr::null_mut::<core::ffi::c_void>() as *const firmware);
    let mut temp: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut qdss_cfg_filename: [u8; 40] = core::mem::zeroed::<[u8; 40]>();
    let mut remaining: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_err_req_fw: {
        '__lbl_err_send: {
            fw_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *const firmware);
            ret = (0 as i32);
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_qdss_dnld_send_sync\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Sending QDSS config download message, state: 0x%lx\n\0".as_ptr()) as *mut u8), (*(plat_priv)).driver_state);
            req = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = vzalloc_noprof((6172u64));
    {
    }
} else {
    _res = vzalloc_noprof((6172u64));
}
_res } }) as *mut wlfw_qdss_trace_config_download_req_msg_v01);
            if (!(!(req).is_null())) {
                return ((12 as i32)).wrapping_neg();
            }
            resp = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut wlfw_qdss_trace_config_download_resp_msg_v01);
            if (!(!(resp).is_null())) {
                vfree(((req) as *const core::ffi::c_void));
                return ((12 as i32)).wrapping_neg();
            }
            cnss_get_qdss_cfg_filename(plat_priv, (((&raw mut (qdss_cfg_filename))) as *mut u8), (((40u64)) as u32), ((0 as i32)) != 0);
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_qdss_dnld_send_sync\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Invoke firmware_request_nowarn for %s\n\0".as_ptr()) as *mut u8), (((&raw mut (qdss_cfg_filename))) as *mut u8));
            ret = cnss_request_firmware_direct(plat_priv, (((&raw mut (fw_entry))) as *mut *const firmware), (((((&raw mut (qdss_cfg_filename))) as *mut u8)) as *const u8));
            if (ret) != 0 {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_qdss_dnld_send_sync\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Unable to load %s ret %d, try default file\n\0".as_ptr()) as *mut u8), (((&raw mut (qdss_cfg_filename))) as *mut u8), ret);
                cnss_get_qdss_cfg_filename(plat_priv, (((&raw mut (qdss_cfg_filename))) as *mut u8), (((40u64)) as u32), ((1 as i32)) != 0);
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_qdss_dnld_send_sync\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Invoke firmware_request_nowarn for %s\n\0".as_ptr()) as *mut u8), (((&raw mut (qdss_cfg_filename))) as *mut u8));
                ret = cnss_request_firmware_direct(plat_priv, (((&raw mut (fw_entry))) as *mut *const firmware), (((((&raw mut (qdss_cfg_filename))) as *mut u8)) as *const u8));
                if (ret) != 0 {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_qdss_dnld_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unable to load %s ret %d\n\0".as_ptr()) as *mut u8), (((&raw mut (qdss_cfg_filename))) as *mut u8), ret);
                    break '__lbl_err_req_fw;
                }
            }
            temp = (*(fw_entry)).data;
            remaining = (((*(fw_entry)).size) as u32);
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_qdss_dnld_send_sync\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Downloading QDSS: %s, size: %u\n\0".as_ptr()) as *mut u8), (((&raw mut (qdss_cfg_filename))) as *mut u8), remaining);
            '__kf_loop_1: while (remaining) != 0 {
                (*(req)).total_size_valid = (((1 as i32)) as u8);
                (*(req)).total_size = remaining;
                (*(req)).seg_id_valid = (((1 as i32)) as u8);
                (*(req)).data_valid = (((1 as i32)) as u8);
                (*(req)).end_valid = (((1 as i32)) as u8);
                if ((remaining) > ((((6144 as i32)) as u32))) {
                    (*(req)).data_len = (((6144 as i32)) as u32);
                } else {
                    (*(req)).data_len = remaining;
                    (*(req)).end = (((1 as i32)) as u8);
                }
                memcpy((((((&raw mut (*(req)).data)) as *mut u8)) as *mut core::ffi::c_void), ((temp) as *const core::ffi::c_void), (((*(req)).data_len) as u64));
                ret = qmi_txn_init((((&raw mut (*(plat_priv)).qmi_wlfw)) as *mut qmi_handle), (((&raw mut (txn))) as *mut qmi_txn), (((((&raw mut (wlfw_qdss_trace_config_download_resp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((resp) as *mut core::ffi::c_void));
                if ((ret) < ((0 as i32))) {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_qdss_dnld_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to initialize txn for QDSS download request, err: %d\n\0".as_ptr()) as *mut u8), ret);
                    break '__lbl_err_send;
                }
                ret = ((qmi_send_request((((&raw mut (*(plat_priv)).qmi_wlfw)) as *mut qmi_handle), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sockaddr_qrtr), (((&raw mut (txn))) as *mut qmi_txn), (68 as i32), (((6167 as i32)) as u64), (((((&raw mut (wlfw_qdss_trace_config_download_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((req) as *const core::ffi::c_void))) as i32);
                if ((ret) < ((0 as i32))) {
                    qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_qdss_dnld_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to send respond QDSS download request, err: %d\n\0".as_ptr()) as *mut u8), ret);
                    break '__lbl_err_send;
                }
                ret = qmi_txn_wait((((&raw mut (txn))) as *mut qmi_txn), ((((*(plat_priv)).ctrl_params).qmi_timeout) as u64));
                if ((ret) < ((0 as i32))) {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_qdss_dnld_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to wait for response of QDSS download request, err: %d\n\0".as_ptr()) as *mut u8), ret);
                    break '__lbl_err_send;
                }
                if ((((((*(resp)).resp).result) as i32)) != ((0 as i32))) {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_qdss_dnld_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"QDSS download request failed, result: %d, err: %d\n\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32));
                    ret = (((((*(resp)).resp).result) as i32)).wrapping_neg();
                    break '__lbl_err_send;
                }
                { let __old = remaining; let __nv = __old.wrapping_sub((*(req)).data_len); remaining = __nv; __nv };
                { let __old = temp; let __nv = __old.wrapping_offset(((*(req)).data_len) as isize); temp = __nv; __nv };
                { let __lp = ((&raw mut (*(req)).seg_id)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            }
            release_firmware(fw_entry);
            vfree(((req) as *const core::ffi::c_void));
            kfree(((resp) as *const core::ffi::c_void));
            return (0 as i32);
        } // label: err_send
        release_firmware(fw_entry);
    } // label: err_req_fw
    vfree(((req) as *const core::ffi::c_void));
    kfree(((resp) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 2031
unsafe extern "C" fn wlfw_send_qdss_trace_mode_req(mut plat_priv: *mut cnss_plat_data, mut mode: i32, mut option: u64) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut tmp: i32 = 0 as i32;
    let mut req: *mut wlfw_qdss_trace_mode_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_qdss_trace_mode_req_msg_v01);
    let mut resp: *mut wlfw_qdss_trace_mode_resp_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_qdss_trace_mode_resp_msg_v01);
    let mut txn: qmi_txn = core::mem::zeroed::<qmi_txn>();
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        rc = (0 as i32);
        tmp = (0 as i32);
        if (!(!(plat_priv).is_null())) {
            return ((19 as i32)).wrapping_neg();
        }
        req = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((32u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((32u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut wlfw_qdss_trace_mode_req_msg_v01);
        if (!(!(req).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        resp = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut wlfw_qdss_trace_mode_resp_msg_v01);
        if (!(!(resp).is_null())) {
            kfree(((req) as *const core::ffi::c_void));
            return ((12 as i32)).wrapping_neg();
        }
        (*(req)).mode_valid = (((1 as i32)) as u8);
        (*(req)).mode = mode;
        (*(req)).option_valid = (((1 as i32)) as u8);
        (*(req)).option = option;
        tmp = (((*(plat_priv)).hw_trc_override) as i32);
        (*(req)).hw_trc_disable_override_valid = (((1 as i32)) as u8);
        (*(req)).hw_trc_disable_override = (if ((tmp) > ((2 as i32))) { (2 as i32) } else { (if ((tmp) < ((0 as i32))) { (0 as i32) } else { tmp }) });
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"wlfw_send_qdss_trace_mode_req\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"%s: mode %u, option %llu, hw_trc_disable_override: %u\0".as_ptr()) as *mut u8), ((b"wlfw_send_qdss_trace_mode_req\0".as_ptr()) as *const u8), mode, option, (*(req)).hw_trc_disable_override);
        rc = qmi_txn_init((((&raw mut (*(plat_priv)).qmi_wlfw)) as *mut qmi_handle), (((&raw mut (txn))) as *mut qmi_txn), (((((&raw mut (wlfw_qdss_trace_mode_resp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((resp) as *mut core::ffi::c_void));
        if ((rc) < ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"wlfw_send_qdss_trace_mode_req\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Fail to init txn for QDSS Mode resp %d\n\0".as_ptr()) as *mut u8), rc);
            break '__lbl_out;
        }
        rc = ((qmi_send_request((((&raw mut (*(plat_priv)).qmi_wlfw)) as *mut qmi_handle), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sockaddr_qrtr), (((&raw mut (txn))) as *mut qmi_txn), (69 as i32), (((25 as i32)) as u64), (((((&raw mut (wlfw_qdss_trace_mode_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((req) as *const core::ffi::c_void))) as i32);
        if ((rc) < ((0 as i32))) {
            qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"wlfw_send_qdss_trace_mode_req\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Fail to send QDSS Mode req %d\n\0".as_ptr()) as *mut u8), rc);
            break '__lbl_out;
        }
        rc = qmi_txn_wait((((&raw mut (txn))) as *mut qmi_txn), ((((*(plat_priv)).ctrl_params).qmi_timeout) as u64));
        if ((rc) < ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"wlfw_send_qdss_trace_mode_req\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"QDSS Mode resp wait failed with rc %d\n\0".as_ptr()) as *mut u8), rc);
            break '__lbl_out;
        } else {
            if ((((((*(resp)).resp).result) as i32)) != ((0 as i32))) {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"wlfw_send_qdss_trace_mode_req\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"QMI QDSS Mode request rejected, result:%d error:%d\n\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32));
                rc = (((((*(resp)).resp).result) as i32)).wrapping_neg();
                break '__lbl_out;
            }
        }
        kfree(((resp) as *const core::ffi::c_void));
        kfree(((req) as *const core::ffi::c_void));
        return rc;
    } // label: out
    kfree(((resp) as *const core::ffi::c_void));
    kfree(((req) as *const core::ffi::c_void));
    {
    }
    return rc;
    0 as i32
}

// source line 2110
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlfw_qdss_trace_start(mut plat_priv: *mut cnss_plat_data) -> i32 {
    return wlfw_send_qdss_trace_mode_req(plat_priv, (1 as i32), (0 as u64));
}

// source line 2116
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlfw_qdss_trace_stop(mut plat_priv: *mut cnss_plat_data, mut option: u64) -> i32 {
    return wlfw_send_qdss_trace_mode_req(plat_priv, (0 as i32), option);
}

// source line 2129
unsafe extern "C" fn cnss_wlfw_misc_req_send_sync(mut plat_priv: *mut cnss_plat_data, mut r#type: i32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut req: *mut wlfw_misc_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_misc_req_msg_v01);
    let mut resp: *mut wlfw_misc_resp_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_misc_resp_msg_v01);
    let mut txn: qmi_txn = core::mem::zeroed::<qmi_txn>();
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_end: {
        ret = (0 as i32);
        if ((((r#type) <= (((-2147483648i128) as i32)))) || (((r#type) >= ((2147483647 as i32))))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_misc_req_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Invalid type[%d] for MISC_REQ\n\0".as_ptr()) as *mut u8), r#type);
            return ((22 as i32)).wrapping_neg();
        }
        req = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut wlfw_misc_req_msg_v01);
        if (!(!(req).is_null())) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_misc_req_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to allocate req for MISC_REQ[%d]\n\0".as_ptr()) as *mut u8), r#type);
            return ((12 as i32)).wrapping_neg();
        }
        resp = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut wlfw_misc_resp_msg_v01);
        if (!(!(resp).is_null())) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_misc_req_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to allocate resp for MISC_REQ[%d]\n\0".as_ptr()) as *mut u8), r#type);
            kfree(((req) as *const core::ffi::c_void));
            return ((12 as i32)).wrapping_neg();
        }
        ret = qmi_txn_init((((&raw mut (*(plat_priv)).qmi_wlfw)) as *mut qmi_handle), (((&raw mut (txn))) as *mut qmi_txn), (((((&raw mut (wlfw_misc_resp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((resp) as *mut core::ffi::c_void));
        if ((ret) < ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_misc_req_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Fail to init txn for MISC_REQ[%d]: %d\n\0".as_ptr()) as *mut u8), r#type, ret);
            break '__lbl_end;
        }
        (*(req)).r#type = r#type;
        ret = ((qmi_send_request((((&raw mut (*(plat_priv)).qmi_wlfw)) as *mut qmi_handle), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sockaddr_qrtr), (((&raw mut (txn))) as *mut qmi_txn), (99 as i32), (((7 as i32)) as u64), (((((&raw mut (wlfw_misc_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((req) as *const core::ffi::c_void))) as i32);
        if ((ret) < ((0 as i32))) {
            qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_misc_req_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Fail to send MISC_REQ[%d]: %d\n\0".as_ptr()) as *mut u8), r#type, ret);
            break '__lbl_end;
        }
        ret = qmi_txn_wait((((&raw mut (txn))) as *mut qmi_txn), ((((*(plat_priv)).ctrl_params).qmi_timeout) as u64));
        if ((ret) < ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_misc_req_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to wait for resp of MISC_REQ[%d]: %d\n\0".as_ptr()) as *mut u8), r#type, ret);
            break '__lbl_end;
        } else {
            if ((((((*(resp)).resp).result) as i32)) != ((0 as i32))) {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_misc_req_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"MISC_REQ[%d] failed, result:%d error:%d\n\0".as_ptr()) as *mut u8), r#type, ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32));
                ret = (((((*(resp)).resp).result) as i32)).wrapping_neg();
                break '__lbl_end;
            } else {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_misc_req_send_sync\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Sent MISC_REQ[%d] successfully\n\0".as_ptr()) as *mut u8), r#type);
                ret = (0 as i32);
            }
        }
    } // label: end
    kfree(((req) as *const core::ffi::c_void));
    kfree(((resp) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 2203
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_wlfw_req_bt_dump_send_sync(mut plat_priv: *mut cnss_plat_data) -> i32 {
    return cnss_wlfw_misc_req_send_sync(plat_priv, (0 as i32));
}

// source line 2208
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_wlfw_wlan_mode_send_sync(mut plat_priv: *mut cnss_plat_data, mut mode: u32) -> i32 {
    let mut req: *mut wlfw_wlan_mode_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_wlan_mode_req_msg_v01);
    let mut resp: *mut wlfw_wlan_mode_resp_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_wlan_mode_resp_msg_v01);
    let mut txn: qmi_txn = core::mem::zeroed::<qmi_txn>();
    let mut ret: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        ret = (0 as i32);
        if (!(!(plat_priv).is_null())) {
            return ((19 as i32)).wrapping_neg();
        }
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_wlan_mode_send_sync\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Sending mode message, mode: %s(%d), state: 0x%lx\n\0".as_ptr()) as *mut u8), cnss_qmi_mode_to_str(mode), mode, (*(plat_priv)).driver_state);
        if ((((mode) == ((((4 as i32)) as u32)))) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((9 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((9 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_wlan_mode_send_sync\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Recovery is in progress, ignore mode off request\n\0".as_ptr()) as *mut u8));
            return (0 as i32);
        }
        req = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((48u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((48u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut wlfw_wlan_mode_req_msg_v01);
        if (!(!(req).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        resp = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut wlfw_wlan_mode_resp_msg_v01);
        if (!(!(resp).is_null())) {
            kfree(((req) as *const core::ffi::c_void));
            return ((12 as i32)).wrapping_neg();
        }
        (*(req)).mode = ((mode) as i32);
        (*(req)).hw_debug_valid = (((1 as i32)) as u8);
        (*(req)).hw_debug = (0 as u8);
        if ((mode) == ((0 as u32))) {
            (*(req)).wlan_on_time_usec_valid = (((1 as i32)) as u8);
            (*(req)).wlan_on_time_usec = (*(plat_priv)).wlan_on_time_usec;
            (*(req)).wlan_off_time_usec_valid = (((1 as i32)) as u8);
            (*(req)).wlan_off_time_usec = (*(plat_priv)).wlan_off_time_usec;
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_wlan_mode_send_sync\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Populated wlan_on_time_usec: %llu, wlan_off_time_usec: %llu\n\0".as_ptr()) as *mut u8), (*(req)).wlan_on_time_usec, (*(req)).wlan_off_time_usec);
        }
        ret = qmi_txn_init((((&raw mut (*(plat_priv)).qmi_wlfw)) as *mut qmi_handle), (((&raw mut (txn))) as *mut qmi_txn), (((((&raw mut (wlfw_wlan_mode_resp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((resp) as *mut core::ffi::c_void));
        if ((ret) < ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_wlan_mode_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to initialize txn for mode request, mode: %s(%d), err: %d\n\0".as_ptr()) as *mut u8), cnss_qmi_mode_to_str(mode), mode, ret);
            break '__lbl_out;
        }
        ret = ((qmi_send_request((((&raw mut (*(plat_priv)).qmi_wlfw)) as *mut qmi_handle), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sockaddr_qrtr), (((&raw mut (txn))) as *mut qmi_txn), (34 as i32), (((48 as i32)) as u64), (((((&raw mut (wlfw_wlan_mode_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((req) as *const core::ffi::c_void))) as i32);
        if ((ret) < ((0 as i32))) {
            qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_wlan_mode_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to send mode request, mode: %s(%d), err: %d\n\0".as_ptr()) as *mut u8), cnss_qmi_mode_to_str(mode), mode, ret);
            break '__lbl_out;
        }
        ret = qmi_txn_wait((((&raw mut (txn))) as *mut qmi_txn), msecs_to_jiffies(((*(plat_priv)).ctrl_params).qmi_timeout));
        if ((ret) < ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_wlan_mode_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to wait for response of mode request, mode: %s(%d), err: %d\n\0".as_ptr()) as *mut u8), cnss_qmi_mode_to_str(mode), mode, ret);
            break '__lbl_out;
        }
        if ((((((*(resp)).resp).result) as i32)) != ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_wlan_mode_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Mode request failed, mode: %s(%d), result: %d, err: %d\n\0".as_ptr()) as *mut u8), cnss_qmi_mode_to_str(mode), mode, ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32));
            ret = (((((*(resp)).resp).result) as i32)).wrapping_neg();
            break '__lbl_out;
        }
        kfree(((req) as *const core::ffi::c_void));
        kfree(((resp) as *const core::ffi::c_void));
        return (0 as i32);
    } // label: out
    if ((mode) == ((((4 as i32)) as u32))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_wlan_mode_send_sync\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"WLFW service is disconnected while sending mode off request\n\0".as_ptr()) as *mut u8));
        ret = (0 as i32);
    } else {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_wlan_mode_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"WLAN mode request failed, trigger FW assert for dump collection\n\0".as_ptr()) as *mut u8));
        cnss_force_fw_assert((((&raw mut (*((*(plat_priv)).plat_dev)).dev)) as *mut device));
    }
    kfree(((req) as *const core::ffi::c_void));
    kfree(((resp) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 2303
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_wlfw_wlan_cfg_send_sync(mut plat_priv: *mut cnss_plat_data, mut config: *mut cnss_wlan_enable_cfg, mut host_version: *const u8) -> i32 {
    let mut req: *mut wlfw_wlan_cfg_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_wlan_cfg_req_msg_v01);
    let mut resp: *mut wlfw_wlan_cfg_resp_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_wlan_cfg_resp_msg_v01);
    let mut txn: qmi_txn = core::mem::zeroed::<qmi_txn>();
    let mut i: u32 = 0 as u32;
    let mut ce_id: u32 = 0 as u32;
    let mut num_vectors: u32 = 0 as u32;
    let mut user_base_data: u32 = 0 as u32;
    let mut base_vector: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        ret = (0 as i32);
        if (!(!(plat_priv).is_null())) {
            return ((19 as i32)).wrapping_neg();
        }
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_wlan_cfg_send_sync\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Sending WLAN config message, state: 0x%lx\n\0".as_ptr()) as *mut u8), (*(plat_priv)).driver_state);
        req = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((3396u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((3396u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut wlfw_wlan_cfg_req_msg_v01);
        if (!(!(req).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        resp = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut wlfw_wlan_cfg_resp_msg_v01);
        if (!(!(resp).is_null())) {
            kfree(((req) as *const core::ffi::c_void));
            return ((12 as i32)).wrapping_neg();
        }
        (*(req)).host_version_valid = (((1 as i32)) as u8);
        sized_strscpy((((&raw mut (*(req)).host_version)) as *mut u8), host_version, (((17 as i32)) as u64));
        (*(req)).tgt_cfg_valid = (((1 as i32)) as u8);
        if (((*(config)).num_ce_tgt_cfg) > ((((12 as i32)) as u32))) {
            (*(req)).tgt_cfg_len = (((12 as i32)) as u32);
        } else {
            (*(req)).tgt_cfg_len = (*(config)).num_ce_tgt_cfg;
        }
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(req)).tgt_cfg_len))) { break '__kf_loop_1; }
                ((*((((&raw mut (*(req)).tgt_cfg)) as *mut wlfw_ce_tgt_pipe_cfg_s_v01)).wrapping_offset((i) as isize))).pipe_num = ((*((*(config)).ce_tgt_cfg).wrapping_offset((i) as isize))).pipe_num;
                ((*((((&raw mut (*(req)).tgt_cfg)) as *mut wlfw_ce_tgt_pipe_cfg_s_v01)).wrapping_offset((i) as isize))).pipe_dir = ((((*((*(config)).ce_tgt_cfg).wrapping_offset((i) as isize))).pipe_dir) as i32);
                ((*((((&raw mut (*(req)).tgt_cfg)) as *mut wlfw_ce_tgt_pipe_cfg_s_v01)).wrapping_offset((i) as isize))).nentries = ((*((*(config)).ce_tgt_cfg).wrapping_offset((i) as isize))).nentries;
                ((*((((&raw mut (*(req)).tgt_cfg)) as *mut wlfw_ce_tgt_pipe_cfg_s_v01)).wrapping_offset((i) as isize))).nbytes_max = ((*((*(config)).ce_tgt_cfg).wrapping_offset((i) as isize))).nbytes_max;
                ((*((((&raw mut (*(req)).tgt_cfg)) as *mut wlfw_ce_tgt_pipe_cfg_s_v01)).wrapping_offset((i) as isize))).flags = ((*((*(config)).ce_tgt_cfg).wrapping_offset((i) as isize))).flags;
            }
        }
        (*(req)).svc_cfg_valid = (((1 as i32)) as u8);
        if (((*(config)).num_ce_svc_pipe_cfg) > ((((24 as i32)) as u32))) {
            (*(req)).svc_cfg_len = (((24 as i32)) as u32);
        } else {
            (*(req)).svc_cfg_len = (*(config)).num_ce_svc_pipe_cfg;
        }
        {
            i = (0 as u32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(req)).svc_cfg_len))) { break '__kf_loop_2; }
                ((*((((&raw mut (*(req)).svc_cfg)) as *mut wlfw_ce_svc_pipe_cfg_s_v01)).wrapping_offset((i) as isize))).service_id = ((*((*(config)).ce_svc_cfg).wrapping_offset((i) as isize))).service_id;
                ((*((((&raw mut (*(req)).svc_cfg)) as *mut wlfw_ce_svc_pipe_cfg_s_v01)).wrapping_offset((i) as isize))).pipe_dir = ((((*((*(config)).ce_svc_cfg).wrapping_offset((i) as isize))).pipe_dir) as i32);
                ((*((((&raw mut (*(req)).svc_cfg)) as *mut wlfw_ce_svc_pipe_cfg_s_v01)).wrapping_offset((i) as isize))).pipe_num = ((*((*(config)).ce_svc_cfg).wrapping_offset((i) as isize))).pipe_num;
            }
        }
        if (((((((((((*(plat_priv)).device_id) != ((((4359 as i32)) as u64)))) && ((((*(plat_priv)).device_id) != ((((4362 as i32)) as u64)))))) && ((((*(plat_priv)).device_id) != ((((4366 as i32)) as u64)))))) && ((((*(plat_priv)).device_id) != ((((4370 as i32)) as u64)))))) && ((((*(plat_priv)).device_id) != ((((4369 as i32)) as u64))))) {
            if (((((*(plat_priv)).device_id) == ((((4354 as i32)) as u64)))) && (((*(config)).num_shadow_reg_cfg) != 0)) {
                (*(req)).shadow_reg_valid = (((1 as i32)) as u8);
                if (((*(config)).num_shadow_reg_cfg) > ((((24 as i32)) as u32))) {
                    (*(req)).shadow_reg_len = (((24 as i32)) as u32);
                } else {
                    (*(req)).shadow_reg_len = (*(config)).num_shadow_reg_cfg;
                }
                memcpy((((((&raw mut (*(req)).shadow_reg)) as *mut wlfw_shadow_reg_cfg_s_v01)) as *mut core::ffi::c_void), (((*(config)).shadow_reg_cfg) as *const core::ffi::c_void), (((4u64)).wrapping_mul((((*(req)).shadow_reg_len) as u64))));
            } else {
                (*(req)).shadow_reg_v2_valid = (((1 as i32)) as u8);
                if (((*(config)).num_shadow_reg_v2_cfg) > ((((36 as i32)) as u32))) {
                    (*(req)).shadow_reg_v2_len = (((36 as i32)) as u32);
                } else {
                    (*(req)).shadow_reg_v2_len = (*(config)).num_shadow_reg_v2_cfg;
                }
                memcpy((((((&raw mut (*(req)).shadow_reg_v2)) as *mut wlfw_shadow_reg_v2_cfg_s_v01)) as *mut core::ffi::c_void), (((*(config)).shadow_reg_v2_cfg) as *const core::ffi::c_void), (((4u64)).wrapping_mul((((*(req)).shadow_reg_v2_len) as u64))));
            }
        } else {
            (*(req)).shadow_reg_v3_valid = (((1 as i32)) as u8);
            if (((*(config)).num_shadow_reg_v3_cfg) > ((((38 as i32)) as u32))) {
                (*(req)).shadow_reg_v3_len = (((38 as i32)) as u32);
            } else {
                (*(req)).shadow_reg_v3_len = (*(config)).num_shadow_reg_v3_cfg;
            }
            (*(plat_priv)).num_shadow_regs_v3 = (*(req)).shadow_reg_v3_len;
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_wlan_cfg_send_sync\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Shadow reg v3 len: %d\n\0".as_ptr()) as *mut u8), (*(plat_priv)).num_shadow_regs_v3);
            memcpy((((((&raw mut (*(req)).shadow_reg_v3)) as *mut wlfw_shadow_reg_v3_cfg_s_v01)) as *mut core::ffi::c_void), (((*(config)).shadow_reg_v3_cfg) as *const core::ffi::c_void), (((4u64)).wrapping_mul((((*(req)).shadow_reg_v3_len) as u64))));
        }
        if (*(config)).rri_over_ddr_cfg_valid {
            (*(req)).rri_over_ddr_cfg_valid = (((1 as i32)) as u8);
            ((*(req)).rri_over_ddr_cfg).base_addr_low = ((*(config)).rri_over_ddr_cfg).base_addr_low;
            ((*(req)).rri_over_ddr_cfg).base_addr_high = ((*(config)).rri_over_ddr_cfg).base_addr_high;
        }
        if (*(config)).send_msi_ce {
            ret = cnss_bus_get_msi_assignment(plat_priv, ((b"CE\0".as_ptr()) as *mut u8), (((((&raw mut (num_vectors))) as *mut u32)) as *mut i32), (((&raw mut (user_base_data))) as *mut u32), (((&raw mut (base_vector))) as *mut u32));
            if (!((ret) != 0)) {
                (*(req)).msi_cfg_valid = (((1 as i32)) as u8);
                (*(req)).msi_cfg_len = (((12 as i32)) as u32);
                {
                    ce_id = (0 as u32);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = ce_id; let __nv = (__old).wrapping_add(1); ce_id = __nv; __old }; }
                        if !(((ce_id) < ((((12 as i32)) as u32)))) { break '__kf_loop_3; }
                        ((*((((&raw mut (*(req)).msi_cfg)) as *mut wlfw_msi_cfg_s_v01)).wrapping_offset((ce_id) as isize))).ce_id = ((ce_id) as u16);
                        ((*((((&raw mut (*(req)).msi_cfg)) as *mut wlfw_msi_cfg_s_v01)).wrapping_offset((ce_id) as isize))).msi_vector = (((({ let __a: u32 = ce_id; let __b: u32 = num_vectors; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }).wrapping_add(base_vector))) as u16);
                    }
                }
            }
        }
        if ((!((*(plat_priv)).host_param).is_null()) && (!((*((*(plat_priv)).host_param)).chip_name).is_null())) {
            (*(req)).chip_name_valid = (((1 as i32)) as u8);
            sized_strscpy((((&raw mut (*(req)).chip_name)) as *mut u8), (*((*(plat_priv)).host_param)).chip_name, (((17 as i32)) as u64));
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_wlan_cfg_send_sync\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"chip_name: %s, chip_valid: %d, host_chip_name: %s\n\0".as_ptr()) as *mut u8), (((&raw mut (*(req)).chip_name)) as *mut u8), (((*(req)).chip_name_valid) as i32), (*((*(plat_priv)).host_param)).chip_name);
        }
        ret = qmi_txn_init((((&raw mut (*(plat_priv)).qmi_wlfw)) as *mut qmi_handle), (((&raw mut (txn))) as *mut qmi_txn), (((((&raw mut (wlfw_wlan_cfg_resp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((resp) as *mut core::ffi::c_void));
        if ((ret) < ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_wlan_cfg_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to initialize txn for WLAN config request, err: %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        }
        ret = ((qmi_send_request((((&raw mut (*(plat_priv)).qmi_wlfw)) as *mut qmi_handle), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sockaddr_qrtr), (((&raw mut (txn))) as *mut qmi_txn), (35 as i32), (((3365 as i32)) as u64), (((((&raw mut (wlfw_wlan_cfg_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((req) as *const core::ffi::c_void))) as i32);
        if ((ret) < ((0 as i32))) {
            qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_wlan_cfg_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to send WLAN config request, err: %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        }
        ret = qmi_txn_wait((((&raw mut (txn))) as *mut qmi_txn), msecs_to_jiffies(((*(plat_priv)).ctrl_params).qmi_timeout));
        if ((ret) < ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_wlan_cfg_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to wait for response of WLAN config request, err: %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        }
        if ((((((*(resp)).resp).result) as i32)) != ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_wlan_cfg_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"WLAN config request failed, result: %d, err: %d\n\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32));
            ret = (((((*(resp)).resp).result) as i32)).wrapping_neg();
            break '__lbl_out;
        }
        kfree(((req) as *const core::ffi::c_void));
        kfree(((resp) as *const core::ffi::c_void));
        return (0 as i32);
    } // label: out
    {
    }
    kfree(((req) as *const core::ffi::c_void));
    kfree(((resp) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 2486
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_wlfw_athdiag_read_send_sync(mut plat_priv: *mut cnss_plat_data, mut offset: u32, mut mem_type: u32, mut data_len: u32, mut data: *mut u8) -> i32 {
    let mut req: *mut wlfw_athdiag_read_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_athdiag_read_req_msg_v01);
    let mut resp: *mut wlfw_athdiag_read_resp_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_athdiag_read_resp_msg_v01);
    let mut txn: qmi_txn = core::mem::zeroed::<qmi_txn>();
    let mut ret: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        ret = (0 as i32);
        if (!(!(plat_priv).is_null())) {
            return ((19 as i32)).wrapping_neg();
        }
        if (((((!(!(data).is_null()))) || (((data_len) == ((0 as u32)))))) || (((data_len) > ((((6144 as i32)) as u32))))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_athdiag_read_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Invalid parameters for athdiag read: data %pK, data_len %u\n\0".as_ptr()) as *mut u8), data, data_len);
            return ((22 as i32)).wrapping_neg();
        }
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_athdiag_read_send_sync\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"athdiag read: state 0x%lx, offset %x, mem_type %x, data_len %u\n\0".as_ptr()) as *mut u8), (*(plat_priv)).driver_state, offset, mem_type, data_len);
        req = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((12u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((12u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut wlfw_athdiag_read_req_msg_v01);
        if (!(!(req).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        resp = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = vzalloc_noprof((6156u64));
    {
    }
} else {
    _res__1 = vzalloc_noprof((6156u64));
}
_res__1 } }) as *mut wlfw_athdiag_read_resp_msg_v01);
        if (!(!(resp).is_null())) {
            kfree(((req) as *const core::ffi::c_void));
            return ((12 as i32)).wrapping_neg();
        }
        (*(req)).offset = offset;
        (*(req)).mem_type = mem_type;
        (*(req)).data_len = data_len;
        ret = qmi_txn_init((((&raw mut (*(plat_priv)).qmi_wlfw)) as *mut qmi_handle), (((&raw mut (txn))) as *mut qmi_txn), (((((&raw mut (wlfw_athdiag_read_resp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((resp) as *mut core::ffi::c_void));
        if ((ret) < ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_athdiag_read_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to initialize txn for athdiag read request, err: %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        }
        ret = ((qmi_send_request((((&raw mut (*(plat_priv)).qmi_wlfw)) as *mut qmi_handle), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sockaddr_qrtr), (((&raw mut (txn))) as *mut qmi_txn), (48 as i32), (((21 as i32)) as u64), (((((&raw mut (wlfw_athdiag_read_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((req) as *const core::ffi::c_void))) as i32);
        if ((ret) < ((0 as i32))) {
            qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_athdiag_read_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to send athdiag read request, err: %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        }
        ret = qmi_txn_wait((((&raw mut (txn))) as *mut qmi_txn), msecs_to_jiffies(((*(plat_priv)).ctrl_params).qmi_timeout));
        if ((ret) < ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_athdiag_read_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to wait for response of athdiag read request, err: %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        }
        if ((((((*(resp)).resp).result) as i32)) != ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_athdiag_read_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Athdiag read request failed, result: %d, err: %d\n\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32));
            ret = (((((*(resp)).resp).result) as i32)).wrapping_neg();
            break '__lbl_out;
        }
        if (((!(((*(resp)).data_valid) != 0))) || ((((*(resp)).data_len) != (data_len)))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_athdiag_read_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"athdiag read data is invalid, data_valid = %u, data_len = %u\n\0".as_ptr()) as *mut u8), (((*(resp)).data_valid) as i32), (*(resp)).data_len);
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        memcpy(((data) as *mut core::ffi::c_void), (((((&raw mut (*(resp)).data)) as *mut u8)) as *const core::ffi::c_void), (((*(resp)).data_len) as u64));
        kfree(((req) as *const core::ffi::c_void));
        vfree(((resp) as *const core::ffi::c_void));
        return (0 as i32);
    } // label: out
    kfree(((req) as *const core::ffi::c_void));
    vfree(((resp) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 2573
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_wlfw_athdiag_write_send_sync(mut plat_priv: *mut cnss_plat_data, mut offset: u32, mut mem_type: u32, mut data_len: u32, mut data: *mut u8) -> i32 {
    let mut req: *mut wlfw_athdiag_write_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_athdiag_write_req_msg_v01);
    let mut resp: *mut wlfw_athdiag_write_resp_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_athdiag_write_resp_msg_v01);
    let mut txn: qmi_txn = core::mem::zeroed::<qmi_txn>();
    let mut ret: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        ret = (0 as i32);
        if (!(!(plat_priv).is_null())) {
            return ((19 as i32)).wrapping_neg();
        }
        if (((((!(!(data).is_null()))) || (((data_len) == ((0 as u32)))))) || (((data_len) > ((((6144 as i32)) as u32))))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_athdiag_write_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Invalid parameters for athdiag write: data %pK, data_len %u\n\0".as_ptr()) as *mut u8), data, data_len);
            return ((22 as i32)).wrapping_neg();
        }
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_athdiag_write_send_sync\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"athdiag write: state 0x%lx, offset %x, mem_type %x, data_len %u, data %pK\n\0".as_ptr()) as *mut u8), (*(plat_priv)).driver_state, offset, mem_type, data_len, data);
        req = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = vzalloc_noprof((6156u64));
    {
    }
} else {
    _res = vzalloc_noprof((6156u64));
}
_res } }) as *mut wlfw_athdiag_write_req_msg_v01);
        if (!(!(req).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        resp = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut wlfw_athdiag_write_resp_msg_v01);
        if (!(!(resp).is_null())) {
            vfree(((req) as *const core::ffi::c_void));
            return ((12 as i32)).wrapping_neg();
        }
        (*(req)).offset = offset;
        (*(req)).mem_type = mem_type;
        (*(req)).data_len = data_len;
        memcpy((((((&raw mut (*(req)).data)) as *mut u8)) as *mut core::ffi::c_void), ((data) as *const core::ffi::c_void), ((data_len) as u64));
        ret = qmi_txn_init((((&raw mut (*(plat_priv)).qmi_wlfw)) as *mut qmi_handle), (((&raw mut (txn))) as *mut qmi_txn), (((((&raw mut (wlfw_athdiag_write_resp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((resp) as *mut core::ffi::c_void));
        if ((ret) < ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_athdiag_write_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to initialize txn for athdiag write request, err: %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        }
        ret = ((qmi_send_request((((&raw mut (*(plat_priv)).qmi_wlfw)) as *mut qmi_handle), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sockaddr_qrtr), (((&raw mut (txn))) as *mut qmi_txn), (49 as i32), (((6163 as i32)) as u64), (((((&raw mut (wlfw_athdiag_write_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((req) as *const core::ffi::c_void))) as i32);
        if ((ret) < ((0 as i32))) {
            qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_athdiag_write_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to send athdiag write request, err: %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        }
        ret = qmi_txn_wait((((&raw mut (txn))) as *mut qmi_txn), msecs_to_jiffies(((*(plat_priv)).ctrl_params).qmi_timeout));
        if ((ret) < ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_athdiag_write_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to wait for response of athdiag write request, err: %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        }
        if ((((((*(resp)).resp).result) as i32)) != ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_athdiag_write_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Athdiag write request failed, result: %d, err: %d\n\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32));
            ret = (((((*(resp)).resp).result) as i32)).wrapping_neg();
            break '__lbl_out;
        }
        vfree(((req) as *const core::ffi::c_void));
        kfree(((resp) as *const core::ffi::c_void));
        return (0 as i32);
    } // label: out
    vfree(((req) as *const core::ffi::c_void));
    kfree(((resp) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 2652
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_wlfw_ini_send_sync(mut plat_priv: *mut cnss_plat_data, mut fw_log_mode: u8) -> i32 {
    let mut req: *mut wlfw_ini_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_ini_req_msg_v01);
    let mut resp: *mut wlfw_ini_resp_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_ini_resp_msg_v01);
    let mut txn: qmi_txn = core::mem::zeroed::<qmi_txn>();
    let mut ret: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        ret = (0 as i32);
        if (!(!(plat_priv).is_null())) {
            return ((19 as i32)).wrapping_neg();
        }
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_ini_send_sync\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Sending ini sync request, state: 0x%lx, fw_log_mode: %d\n\0".as_ptr()) as *mut u8), (*(plat_priv)).driver_state, ((fw_log_mode) as i32));
        req = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((2u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((2u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut wlfw_ini_req_msg_v01);
        if (!(!(req).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        resp = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut wlfw_ini_resp_msg_v01);
        if (!(!(resp).is_null())) {
            kfree(((req) as *const core::ffi::c_void));
            return ((12 as i32)).wrapping_neg();
        }
        (*(req)).enablefwlog_valid = (((1 as i32)) as u8);
        (*(req)).enablefwlog = fw_log_mode;
        ret = qmi_txn_init((((&raw mut (*(plat_priv)).qmi_wlfw)) as *mut qmi_handle), (((&raw mut (txn))) as *mut qmi_txn), (((((&raw mut (wlfw_ini_resp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((resp) as *mut core::ffi::c_void));
        if ((ret) < ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_ini_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to initialize txn for ini request, fw_log_mode: %d, err: %d\n\0".as_ptr()) as *mut u8), ((fw_log_mode) as i32), ret);
            break '__lbl_out;
        }
        ret = ((qmi_send_request((((&raw mut (*(plat_priv)).qmi_wlfw)) as *mut qmi_handle), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sockaddr_qrtr), (((&raw mut (txn))) as *mut qmi_txn), (47 as i32), (((4 as i32)) as u64), (((((&raw mut (wlfw_ini_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((req) as *const core::ffi::c_void))) as i32);
        if ((ret) < ((0 as i32))) {
            qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_ini_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to send ini request, fw_log_mode: %d, err: %d\n\0".as_ptr()) as *mut u8), ((fw_log_mode) as i32), ret);
            break '__lbl_out;
        }
        ret = qmi_txn_wait((((&raw mut (txn))) as *mut qmi_txn), msecs_to_jiffies(((*(plat_priv)).ctrl_params).qmi_timeout));
        if ((ret) < ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_ini_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to wait for response of ini request, fw_log_mode: %d, err: %d\n\0".as_ptr()) as *mut u8), ((fw_log_mode) as i32), ret);
            break '__lbl_out;
        }
        if ((((((*(resp)).resp).result) as i32)) != ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_ini_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Ini request failed, fw_log_mode: %d, result: %d, err: %d\n\0".as_ptr()) as *mut u8), ((fw_log_mode) as i32), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32));
            ret = (((((*(resp)).resp).result) as i32)).wrapping_neg();
            break '__lbl_out;
        }
        kfree(((req) as *const core::ffi::c_void));
        kfree(((resp) as *const core::ffi::c_void));
        return (0 as i32);
    } // label: out
    kfree(((req) as *const core::ffi::c_void));
    kfree(((resp) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 2722
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_wlfw_send_pcie_gen_speed_sync(mut plat_priv: *mut cnss_plat_data) -> i32 {
    let mut req: wlfw_pcie_gen_switch_req_msg_v01 = core::mem::zeroed::<wlfw_pcie_gen_switch_req_msg_v01>();
    let mut resp: wlfw_pcie_gen_switch_resp_msg_v01 = core::mem::zeroed::<wlfw_pcie_gen_switch_resp_msg_v01>();
    let mut txn: qmi_txn = core::mem::zeroed::<qmi_txn>();
    let mut ret: i32 = 0 as i32;
    '__lbl_out: {
        resp = { let mut __init: wlfw_pcie_gen_switch_resp_msg_v01 = core::mem::zeroed();
__init };
        ret = (0 as i32);
        if (!(!(plat_priv).is_null())) {
            return ((19 as i32)).wrapping_neg();
        }
        if (((((((*(plat_priv)).pcie_gen_speed) as i32)) == ((0 as i32)))) || ((!((*(plat_priv)).fw_pcie_gen_switch)))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_send_pcie_gen_speed_sync\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"PCIE Gen speed not setup\n\0".as_ptr()) as *mut u8));
            return (0 as i32);
        }
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_send_pcie_gen_speed_sync\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Sending PCIE Gen speed: %d state: 0x%lx\n\0".as_ptr()) as *mut u8), (((*(plat_priv)).pcie_gen_speed) as i32), (*(plat_priv)).driver_state);
        (req).pcie_speed = (((*(plat_priv)).pcie_gen_speed) as i32);
        ret = qmi_txn_init((((&raw mut (*(plat_priv)).qmi_wlfw)) as *mut qmi_handle), (((&raw mut (txn))) as *mut qmi_txn), (((((&raw mut (wlfw_pcie_gen_switch_resp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), (((((&raw mut (resp))) as *mut wlfw_pcie_gen_switch_resp_msg_v01)) as *mut core::ffi::c_void));
        if ((ret) < ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_send_pcie_gen_speed_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to initialize txn for PCIE speed switch err: %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        }
        ret = ((qmi_send_request((((&raw mut (*(plat_priv)).qmi_wlfw)) as *mut qmi_handle), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sockaddr_qrtr), (((&raw mut (txn))) as *mut qmi_txn), (83 as i32), (((7 as i32)) as u64), (((((&raw mut (wlfw_pcie_gen_switch_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), (((((&raw mut (req))) as *mut wlfw_pcie_gen_switch_req_msg_v01)) as *const core::ffi::c_void))) as i32);
        if ((ret) < ((0 as i32))) {
            qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_send_pcie_gen_speed_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to send PCIE speed switch, err: %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        }
        ret = qmi_txn_wait((((&raw mut (txn))) as *mut qmi_txn), msecs_to_jiffies(((*(plat_priv)).ctrl_params).qmi_timeout));
        if ((ret) < ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_send_pcie_gen_speed_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to wait for PCIE Gen switch resp, err: %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        }
        if ((((((resp).resp).result) as i32)) != ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_send_pcie_gen_speed_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"PCIE Gen Switch req failed, Speed: %d, result: %d, err: %d\n\0".as_ptr()) as *mut u8), (((*(plat_priv)).pcie_gen_speed) as i32), ((((resp).resp).result) as i32), ((((resp).resp).error) as i32));
            ret = (((((resp).resp).result) as i32)).wrapping_neg();
        }
    } // label: out
    (*(plat_priv)).pcie_gen_speed = (0 as u8);
    return ret;
    0 as i32
}

// source line 2780
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_wlfw_antenna_switch_send_sync(mut plat_priv: *mut cnss_plat_data) -> i32 {
    let mut req: *mut wlfw_antenna_switch_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_antenna_switch_req_msg_v01);
    let mut resp: *mut wlfw_antenna_switch_resp_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_antenna_switch_resp_msg_v01);
    let mut txn: qmi_txn = core::mem::zeroed::<qmi_txn>();
    let mut ret: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        ret = (0 as i32);
        if (!(!(plat_priv).is_null())) {
            return ((19 as i32)).wrapping_neg();
        }
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_antenna_switch_send_sync\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Sending antenna switch sync request, state: 0x%lx\n\0".as_ptr()) as *mut u8), (*(plat_priv)).driver_state);
        req = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((1u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((1u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut wlfw_antenna_switch_req_msg_v01);
        if (!(!(req).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        resp = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((16u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((16u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut wlfw_antenna_switch_resp_msg_v01);
        if (!(!(resp).is_null())) {
            kfree(((req) as *const core::ffi::c_void));
            return ((12 as i32)).wrapping_neg();
        }
        ret = qmi_txn_init((((&raw mut (*(plat_priv)).qmi_wlfw)) as *mut qmi_handle), (((&raw mut (txn))) as *mut qmi_txn), (((((&raw mut (wlfw_antenna_switch_resp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((resp) as *mut core::ffi::c_void));
        if ((ret) < ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_antenna_switch_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to initialize txn for antenna switch request, err: %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        }
        ret = ((qmi_send_request((((&raw mut (*(plat_priv)).qmi_wlfw)) as *mut qmi_handle), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sockaddr_qrtr), (((&raw mut (txn))) as *mut qmi_txn), (71 as i32), (0 as u64), (((((&raw mut (wlfw_antenna_switch_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((req) as *const core::ffi::c_void))) as i32);
        if ((ret) < ((0 as i32))) {
            qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_antenna_switch_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to send antenna switch request, err: %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        }
        ret = qmi_txn_wait((((&raw mut (txn))) as *mut qmi_txn), msecs_to_jiffies(((*(plat_priv)).ctrl_params).qmi_timeout));
        if ((ret) < ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_antenna_switch_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to wait for response of antenna switch request, err: %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        }
        if ((((((*(resp)).resp).result) as i32)) != ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_antenna_switch_send_sync\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Antenna switch request failed, result: %d, err: %d\n\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32));
            ret = (((((*(resp)).resp).result) as i32)).wrapping_neg();
            break '__lbl_out;
        }
        if ((*(resp)).antenna_valid) != 0 {
            (*(plat_priv)).antenna = (*(resp)).antenna;
        }
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_antenna_switch_send_sync\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Antenna valid: %u, antenna 0x%llx\n\0".as_ptr()) as *mut u8), (((*(resp)).antenna_valid) as i32), (*(resp)).antenna);
        kfree(((req) as *const core::ffi::c_void));
        kfree(((resp) as *const core::ffi::c_void));
        return (0 as i32);
    } // label: out
    kfree(((req) as *const core::ffi::c_void));
    kfree(((resp) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 2852
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_wlfw_antenna_grant_send_sync(mut plat_priv: *mut cnss_plat_data) -> i32 {
    let mut req: *mut wlfw_antenna_grant_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_antenna_grant_req_msg_v01);
    let mut resp: *mut wlfw_antenna_grant_resp_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_antenna_grant_resp_msg_v01);
    let mut txn: qmi_txn = core::mem::zeroed::<qmi_txn>();
    let mut ret: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        ret = (0 as i32);
        if (!(!(plat_priv).is_null())) {
            return ((19 as i32)).wrapping_neg();
        }
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_antenna_grant_send_sync\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Sending antenna grant sync request, state: 0x%lx, grant 0x%llx\n\0".as_ptr()) as *mut u8), (*(plat_priv)).driver_state, (*(plat_priv)).grant);
        req = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((16u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((16u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut wlfw_antenna_grant_req_msg_v01);
        if (!(!(req).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        resp = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut wlfw_antenna_grant_resp_msg_v01);
        if (!(!(resp).is_null())) {
            kfree(((req) as *const core::ffi::c_void));
            return ((12 as i32)).wrapping_neg();
        }
        (*(req)).grant_valid = (((1 as i32)) as u8);
        (*(req)).grant = (*(plat_priv)).grant;
        ret = qmi_txn_init((((&raw mut (*(plat_priv)).qmi_wlfw)) as *mut qmi_handle), (((&raw mut (txn))) as *mut qmi_txn), (((((&raw mut (wlfw_antenna_grant_resp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((resp) as *mut core::ffi::c_void));
        if ((ret) < ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_antenna_grant_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to initialize txn for antenna grant request, err: %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        }
        ret = ((qmi_send_request((((&raw mut (*(plat_priv)).qmi_wlfw)) as *mut qmi_handle), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sockaddr_qrtr), (((&raw mut (txn))) as *mut qmi_txn), (72 as i32), (((11 as i32)) as u64), (((((&raw mut (wlfw_antenna_grant_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((req) as *const core::ffi::c_void))) as i32);
        if ((ret) < ((0 as i32))) {
            qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_antenna_grant_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to send antenna grant request, err: %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        }
        ret = qmi_txn_wait((((&raw mut (txn))) as *mut qmi_txn), msecs_to_jiffies(((*(plat_priv)).ctrl_params).qmi_timeout));
        if ((ret) < ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_antenna_grant_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to wait for response of antenna grant request, err: %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        }
        if ((((((*(resp)).resp).result) as i32)) != ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_antenna_grant_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Antenna grant request failed, result: %d, err: %d\n\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32));
            ret = (((((*(resp)).resp).result) as i32)).wrapping_neg();
            break '__lbl_out;
        }
        kfree(((req) as *const core::ffi::c_void));
        kfree(((resp) as *const core::ffi::c_void));
        return (0 as i32);
    } // label: out
    kfree(((req) as *const core::ffi::c_void));
    kfree(((resp) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 2921
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_wlfw_qdss_trace_mem_info_send_sync(mut plat_priv: *mut cnss_plat_data) -> i32 {
    let mut req: *mut wlfw_qdss_trace_mem_info_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_qdss_trace_mem_info_req_msg_v01);
    let mut resp: *mut wlfw_qdss_trace_mem_info_resp_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_qdss_trace_mem_info_resp_msg_v01);
    let mut txn: qmi_txn = core::mem::zeroed::<qmi_txn>();
    let mut qdss_mem: *mut cnss_fw_mem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_fw_mem);
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        qdss_mem = (((&raw mut (*(plat_priv)).qdss_mem)) as *mut cnss_fw_mem);
        ret = (0 as i32);
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_qdss_trace_mem_info_send_sync\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Sending QDSS trace mem info, state: 0x%lx\n\0".as_ptr()) as *mut u8), (*(plat_priv)).driver_state);
        req = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((1264u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((1264u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut wlfw_qdss_trace_mem_info_req_msg_v01);
        if (!(!(req).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        resp = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut wlfw_qdss_trace_mem_info_resp_msg_v01);
        if (!(!(resp).is_null())) {
            kfree(((req) as *const core::ffi::c_void));
            return ((12 as i32)).wrapping_neg();
        }
        if (((*(plat_priv)).qdss_mem_seg_len) > ((((52 as i32)) as u32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_qdss_trace_mem_info_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Invalid seg len %u\n\0".as_ptr()) as *mut u8), (*(plat_priv)).qdss_mem_seg_len);
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        (*(req)).mem_seg_len = (*(plat_priv)).qdss_mem_seg_len;
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(req)).mem_seg_len))) { break '__kf_loop_1; }
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_qdss_trace_mem_info_send_sync\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Memory for FW, va: 0x%pK, pa: %pa, size: 0x%zx, type: %u\n\0".as_ptr()) as *mut u8), ((*(qdss_mem).wrapping_offset((i) as isize))).va, (((&raw mut ((*(qdss_mem).wrapping_offset((i) as isize))).pa)) as *mut u64), ((*(qdss_mem).wrapping_offset((i) as isize))).size, ((*(qdss_mem).wrapping_offset((i) as isize))).r#type);
                ((*((((&raw mut (*(req)).mem_seg)) as *mut wlfw_mem_seg_resp_s_v01)).wrapping_offset((i) as isize))).addr = ((*(qdss_mem).wrapping_offset((i) as isize))).pa;
                ((*((((&raw mut (*(req)).mem_seg)) as *mut wlfw_mem_seg_resp_s_v01)).wrapping_offset((i) as isize))).size = ((((*(qdss_mem).wrapping_offset((i) as isize))).size) as u32);
                ((*((((&raw mut (*(req)).mem_seg)) as *mut wlfw_mem_seg_resp_s_v01)).wrapping_offset((i) as isize))).r#type = ((((*(qdss_mem).wrapping_offset((i) as isize))).r#type) as i32);
            }
        }
        ret = qmi_txn_init((((&raw mut (*(plat_priv)).qmi_wlfw)) as *mut qmi_handle), (((&raw mut (txn))) as *mut qmi_txn), (((((&raw mut (wlfw_qdss_trace_mem_info_resp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((resp) as *mut core::ffi::c_void));
        if ((ret) < ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_qdss_trace_mem_info_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Fail to initialize txn for QDSS trace mem request: err %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        }
        ret = ((qmi_send_request((((&raw mut (*(plat_priv)).qmi_wlfw)) as *mut qmi_handle), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sockaddr_qrtr), (((&raw mut (txn))) as *mut qmi_txn), (64 as i32), (((892 as i32)) as u64), (((((&raw mut (wlfw_qdss_trace_mem_info_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((req) as *const core::ffi::c_void))) as i32);
        if ((ret) < ((0 as i32))) {
            qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_qdss_trace_mem_info_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Fail to send QDSS trace mem info request: err %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        }
        ret = qmi_txn_wait((((&raw mut (txn))) as *mut qmi_txn), msecs_to_jiffies(((*(plat_priv)).ctrl_params).qmi_timeout));
        if ((ret) < ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_qdss_trace_mem_info_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Fail to wait for response of QDSS trace mem info request, err %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        }
        if ((((((*(resp)).resp).result) as i32)) != ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_qdss_trace_mem_info_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"QDSS trace mem info request failed, result: %d, err: %d\n\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32));
            ret = (((((*(resp)).resp).result) as i32)).wrapping_neg();
            break '__lbl_out;
        }
        kfree(((req) as *const core::ffi::c_void));
        kfree(((resp) as *const core::ffi::c_void));
        return (0 as i32);
    } // label: out
    kfree(((req) as *const core::ffi::c_void));
    kfree(((resp) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 3003
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_wlfw_send_host_wfc_call_status(mut plat_priv: *mut cnss_plat_data, mut cfg: cnss_wfc_cfg) -> i32 {
    let mut req: *mut wlfw_wfc_call_status_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_wfc_call_status_req_msg_v01);
    let mut resp: *mut wlfw_wfc_call_status_resp_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_wfc_call_status_resp_msg_v01);
    let mut txn: qmi_txn = core::mem::zeroed::<qmi_txn>();
    let mut ret: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        ret = (0 as i32);
        if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_send_host_wfc_call_status\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Drop host WFC indication as FW not initialized\n\0".as_ptr()) as *mut u8));
            return ((22 as i32)).wrapping_neg();
        }
        req = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((296u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((296u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut wlfw_wfc_call_status_req_msg_v01);
        if (!(!(req).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        resp = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut wlfw_wfc_call_status_resp_msg_v01);
        if (!(!(resp).is_null())) {
            kfree(((req) as *const core::ffi::c_void));
            return ((12 as i32)).wrapping_neg();
        }
        (*(req)).wfc_call_active_valid = (((1 as i32)) as u8);
        (*(req)).wfc_call_active = (((cfg).mode) as u8);
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_send_host_wfc_call_status\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"CNSS->FW: WFC_CALL_REQ: state: 0x%lx\n\0".as_ptr()) as *mut u8), (*(plat_priv)).driver_state);
        ret = qmi_txn_init((((&raw mut (*(plat_priv)).qmi_wlfw)) as *mut qmi_handle), (((&raw mut (txn))) as *mut qmi_txn), (((((&raw mut (wlfw_wfc_call_status_resp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((resp) as *mut core::ffi::c_void));
        if ((ret) < ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_send_host_wfc_call_status\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"CNSS->FW: WFC_CALL_REQ: QMI Txn Init: Err %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        }
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_send_host_wfc_call_status\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Send WFC Mode: %d\n\0".as_ptr()) as *mut u8), (cfg).mode);
        ret = ((qmi_send_request((((&raw mut (*(plat_priv)).qmi_wlfw)) as *mut qmi_handle), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sockaddr_qrtr), (((&raw mut (txn))) as *mut qmi_txn), (73 as i32), (((296 as i32)) as u64), (((((&raw mut (wlfw_wfc_call_status_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((req) as *const core::ffi::c_void))) as i32);
        if ((ret) < ((0 as i32))) {
            qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_send_host_wfc_call_status\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"CNSS->FW: WFC_CALL_REQ: QMI Send Err: %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        }
        ret = qmi_txn_wait((((&raw mut (txn))) as *mut qmi_txn), msecs_to_jiffies(((*(plat_priv)).ctrl_params).qmi_timeout));
        if ((ret) < ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_send_host_wfc_call_status\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"FW->CNSS: WFC_CALL_RSP: QMI Wait Err: %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        }
        if ((((((*(resp)).resp).result) as i32)) != ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_send_host_wfc_call_status\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"FW->CNSS: WFC_CALL_RSP: Result: %d Err: %d\n\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32));
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        ret = (0 as i32);
    } // label: out
    kfree(((req) as *const core::ffi::c_void));
    kfree(((resp) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 3071
unsafe extern "C" fn cnss_wlfw_wfc_call_status_send_sync(mut plat_priv: *mut cnss_plat_data, mut ind_msg: *const ims_private_service_wfc_call_status_ind_msg_v01) -> i32 {
    let mut req: *mut wlfw_wfc_call_status_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_wfc_call_status_req_msg_v01);
    let mut resp: *mut wlfw_wfc_call_status_resp_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_wfc_call_status_resp_msg_v01);
    let mut txn: qmi_txn = core::mem::zeroed::<qmi_txn>();
    let mut ret: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        ret = (0 as i32);
        if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_wfc_call_status_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Drop IMS WFC indication as FW not initialized\n\0".as_ptr()) as *mut u8));
            return ((22 as i32)).wrapping_neg();
        }
        req = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((296u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((296u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut wlfw_wfc_call_status_req_msg_v01);
        if (!(!(req).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        resp = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut wlfw_wfc_call_status_resp_msg_v01);
        if (!(!(resp).is_null())) {
            kfree(((req) as *const core::ffi::c_void));
            return ((12 as i32)).wrapping_neg();
        }
        (*(req)).wfc_call_status_len = (((1u64)) as u32);
        (*((((&raw mut (*(req)).wfc_call_status)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (*(ind_msg)).wfc_call_active;
        (*(req)).wfc_call_active_valid = (((1 as i32)) as u8);
        (*(req)).wfc_call_active = (*(ind_msg)).wfc_call_active;
        (*(req)).all_wfc_calls_held_valid = (*(ind_msg)).all_wfc_calls_held_valid;
        (*(req)).all_wfc_calls_held = (*(ind_msg)).all_wfc_calls_held;
        (*(req)).is_wfc_emergency_valid = (*(ind_msg)).is_wfc_emergency_valid;
        (*(req)).is_wfc_emergency = (*(ind_msg)).is_wfc_emergency;
        (*(req)).twt_ims_start_valid = (*(ind_msg)).twt_ims_start_valid;
        (*(req)).twt_ims_start = (*(ind_msg)).twt_ims_start;
        (*(req)).twt_ims_int_valid = (*(ind_msg)).twt_ims_int_valid;
        (*(req)).twt_ims_int = (*(ind_msg)).twt_ims_int;
        (*(req)).media_quality_valid = (*(ind_msg)).media_quality_valid;
        (*(req)).media_quality = (*(ind_msg)).media_quality;
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_wfc_call_status_send_sync\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"CNSS->FW: WFC_CALL_REQ: state: 0x%lx\n\0".as_ptr()) as *mut u8), (*(plat_priv)).driver_state);
        ret = qmi_txn_init((((&raw mut (*(plat_priv)).qmi_wlfw)) as *mut qmi_handle), (((&raw mut (txn))) as *mut qmi_txn), (((((&raw mut (wlfw_wfc_call_status_resp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((resp) as *mut core::ffi::c_void));
        if ((ret) < ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_wfc_call_status_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"CNSS->FW: WFC_CALL_REQ: QMI Txn Init: Err %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        }
        ret = ((qmi_send_request((((&raw mut (*(plat_priv)).qmi_wlfw)) as *mut qmi_handle), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sockaddr_qrtr), (((&raw mut (txn))) as *mut qmi_txn), (73 as i32), (((296 as i32)) as u64), (((((&raw mut (wlfw_wfc_call_status_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((req) as *const core::ffi::c_void))) as i32);
        if ((ret) < ((0 as i32))) {
            qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_wfc_call_status_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"CNSS->FW: WFC_CALL_REQ: QMI Send Err: %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        }
        ret = qmi_txn_wait((((&raw mut (txn))) as *mut qmi_txn), msecs_to_jiffies(((*(plat_priv)).ctrl_params).qmi_timeout));
        if ((ret) < ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_wfc_call_status_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"FW->CNSS: WFC_CALL_RSP: QMI Wait Err: %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        }
        if ((((((*(resp)).resp).result) as i32)) != ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_wfc_call_status_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"FW->CNSS: WFC_CALL_RSP: Result: %d Err: %d\n\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32));
            ret = (((((*(resp)).resp).result) as i32)).wrapping_neg();
            break '__lbl_out;
        }
        ret = (0 as i32);
    } // label: out
    kfree(((req) as *const core::ffi::c_void));
    kfree(((resp) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 3161
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_wlfw_dynamic_feature_mask_send_sync(mut plat_priv: *mut cnss_plat_data) -> i32 {
    let mut req: *mut wlfw_dynamic_feature_mask_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_dynamic_feature_mask_req_msg_v01);
    let mut resp: *mut wlfw_dynamic_feature_mask_resp_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_dynamic_feature_mask_resp_msg_v01);
    let mut txn: qmi_txn = core::mem::zeroed::<qmi_txn>();
    let mut ret: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        ret = (0 as i32);
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_dynamic_feature_mask_send_sync\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Sending dynamic feature mask 0x%llx, state: 0x%lx\n\0".as_ptr()) as *mut u8), (*(plat_priv)).dynamic_feature, (*(plat_priv)).driver_state);
        req = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((16u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((16u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut wlfw_dynamic_feature_mask_req_msg_v01);
        if (!(!(req).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        resp = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((32u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((32u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut wlfw_dynamic_feature_mask_resp_msg_v01);
        if (!(!(resp).is_null())) {
            kfree(((req) as *const core::ffi::c_void));
            return ((12 as i32)).wrapping_neg();
        }
        (*(req)).mask_valid = (((1 as i32)) as u8);
        (*(req)).mask = (*(plat_priv)).dynamic_feature;
        ret = qmi_txn_init((((&raw mut (*(plat_priv)).qmi_wlfw)) as *mut qmi_handle), (((&raw mut (txn))) as *mut qmi_txn), (((((&raw mut (wlfw_dynamic_feature_mask_resp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((resp) as *mut core::ffi::c_void));
        if ((ret) < ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_dynamic_feature_mask_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Fail to initialize txn for dynamic feature mask request: err %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        }
        ret = ((qmi_send_request((((&raw mut (*(plat_priv)).qmi_wlfw)) as *mut qmi_handle), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sockaddr_qrtr), (((&raw mut (txn))) as *mut qmi_txn), (59 as i32), (((11 as i32)) as u64), (((((&raw mut (wlfw_dynamic_feature_mask_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((req) as *const core::ffi::c_void))) as i32);
        if ((ret) < ((0 as i32))) {
            qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_dynamic_feature_mask_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Fail to send dynamic feature mask request: err %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        }
        ret = qmi_txn_wait((((&raw mut (txn))) as *mut qmi_txn), msecs_to_jiffies(((*(plat_priv)).ctrl_params).qmi_timeout));
        if ((ret) < ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_dynamic_feature_mask_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Fail to wait for response of dynamic feature mask request, err %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        }
        if ((((((*(resp)).resp).result) as i32)) != ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_dynamic_feature_mask_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Dynamic feature mask request failed, result: %d, err: %d\n\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32));
            ret = (((((*(resp)).resp).result) as i32)).wrapping_neg();
            break '__lbl_out;
        }
    } // label: out
    kfree(((req) as *const core::ffi::c_void));
    kfree(((resp) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 3225
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_wlfw_get_info_send_sync(mut plat_priv: *mut cnss_plat_data, mut r#type: i32, mut cmd: *mut core::ffi::c_void, mut cmd_len: i32) -> i32 {
    let mut req: *mut wlfw_get_info_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_get_info_req_msg_v01);
    let mut resp: *mut wlfw_get_info_resp_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_get_info_resp_msg_v01);
    let mut txn: qmi_txn = core::mem::zeroed::<qmi_txn>();
    let mut ret: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        ret = (0 as i32);
        cnss_debug_ipc_log_print(cnss_ipc_log_long_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_get_info_send_sync\0".as_ptr()) as *const u8), (((8 as i32)) as u32), (((7 as i32)) as u32), ((b"Sending get info message, type: %d, cmd length: %d, state: 0x%lx\n\0".as_ptr()) as *mut u8), r#type, cmd_len, (*(plat_priv)).driver_state);
        if ((cmd_len) > ((6144 as i32))) {
            return ((22 as i32)).wrapping_neg();
        }
        req = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = vzalloc_noprof((6152u64));
    {
    }
} else {
    _res = vzalloc_noprof((6152u64));
}
_res } }) as *mut wlfw_get_info_req_msg_v01);
        if (!(!(req).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        resp = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut wlfw_get_info_resp_msg_v01);
        if (!(!(resp).is_null())) {
            vfree(((req) as *const core::ffi::c_void));
            return ((12 as i32)).wrapping_neg();
        }
        (*(req)).r#type = ((r#type) as u8);
        (*(req)).data_len = ((cmd_len) as u32);
        memcpy((((((&raw mut (*(req)).data)) as *mut u8)) as *mut core::ffi::c_void), ((cmd) as *const core::ffi::c_void), (((*(req)).data_len) as u64));
        ret = qmi_txn_init((((&raw mut (*(plat_priv)).qmi_wlfw)) as *mut qmi_handle), (((&raw mut (txn))) as *mut qmi_txn), (((((&raw mut (wlfw_get_info_resp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((resp) as *mut core::ffi::c_void));
        if ((ret) < ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_get_info_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to initialize txn for get info request, err: %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        }
        ret = ((qmi_send_request((((&raw mut (*(plat_priv)).qmi_wlfw)) as *mut qmi_handle), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sockaddr_qrtr), (((&raw mut (txn))) as *mut qmi_txn), (74 as i32), (((6153 as i32)) as u64), (((((&raw mut (wlfw_get_info_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((req) as *const core::ffi::c_void))) as i32);
        if ((ret) < ((0 as i32))) {
            qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_get_info_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to send get info request, err: %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        }
        qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
        vfree(((req) as *const core::ffi::c_void));
        kfree(((resp) as *const core::ffi::c_void));
        return (0 as i32);
    } // label: out
    vfree(((req) as *const core::ffi::c_void));
    kfree(((resp) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 3284
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_get_qmi_timeout(mut plat_priv: *mut cnss_plat_data) -> u32 {
    return ((*(plat_priv)).ctrl_params).qmi_timeout;
}

// source line 3289
unsafe extern "C" fn cnss_wlfw_request_mem_ind_cb(mut qmi_wlfw: *mut qmi_handle, mut sq: *mut sockaddr_qrtr, mut txn: *mut qmi_txn, mut data: *const core::ffi::c_void) {
    let mut plat_priv: *mut cnss_plat_data = { {
}
(((((((qmi_wlfw) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((840 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cnss_plat_data) };
    let mut ind_msg: *const wlfw_request_mem_ind_msg_v01 = ((data) as *const wlfw_request_mem_ind_msg_v01);
    let mut i: i32 = 0 as i32;
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_request_mem_ind_cb\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Received QMI WLFW request memory indication\n\0".as_ptr()) as *mut u8));
    if (!(!(txn).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_request_mem_ind_cb\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Spurious indication\n\0".as_ptr()) as *mut u8));
        return;
    }
    if (((*(ind_msg)).mem_seg_len) > ((((52 as i32)) as u32))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_request_mem_ind_cb\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Invalid seg len %u\n\0".as_ptr()) as *mut u8), (*(ind_msg)).mem_seg_len);
        return;
    }
    (*(plat_priv)).fw_mem_seg_len = (*(ind_msg)).mem_seg_len;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(plat_priv)).fw_mem_seg_len))) { break '__kf_loop_1; }
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_request_mem_ind_cb\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"FW requests for memory, size: 0x%x, type: %u\n\0".as_ptr()) as *mut u8), ((*((((&raw const (*(ind_msg)).mem_seg)) as *const wlfw_mem_seg_s_v01)).wrapping_offset((i) as isize))).size, ((*((((&raw const (*(ind_msg)).mem_seg)) as *const wlfw_mem_seg_s_v01)).wrapping_offset((i) as isize))).r#type);
            ((*((((&raw mut (*(plat_priv)).fw_mem)) as *mut cnss_fw_mem)).wrapping_offset((i) as isize))).r#type = ((((*((((&raw const (*(ind_msg)).mem_seg)) as *const wlfw_mem_seg_s_v01)).wrapping_offset((i) as isize))).r#type) as u32);
            ((*((((&raw mut (*(plat_priv)).fw_mem)) as *mut cnss_fw_mem)).wrapping_offset((i) as isize))).size = ((((*((((&raw const (*(ind_msg)).mem_seg)) as *const wlfw_mem_seg_s_v01)).wrapping_offset((i) as isize))).size) as u64);
            if (((!(!(((*((((&raw mut (*(plat_priv)).fw_mem)) as *mut cnss_fw_mem)).wrapping_offset((i) as isize))).va).is_null()))) && (((((*((((&raw mut (*(plat_priv)).fw_mem)) as *mut cnss_fw_mem)).wrapping_offset((i) as isize))).r#type) == ((((1 as i32)) as u32))))) {
                { let __lp = ((&raw mut ((*((((&raw mut (*(plat_priv)).fw_mem)) as *mut cnss_fw_mem)).wrapping_offset((i) as isize))).attrs)) as *mut u64; let __old = *__lp; let __nv = (__old | ((64 as u64))); *__lp = __nv; __nv };
            }
            if ((((*((((&raw mut (*(plat_priv)).fw_mem)) as *mut cnss_fw_mem)).wrapping_offset((i) as isize))).r#type) == ((((4 as i32)) as u32))) {
                (*(plat_priv)).cal_mem = (((((((&raw mut (*(plat_priv)).fw_mem)) as *mut cnss_fw_mem)).wrapping_offset((i) as isize))) as *mut cnss_fw_mem);
            }
        }
    }
    cnss_driver_event_post(plat_priv, (((2 as i32)) as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 3328
unsafe extern "C" fn cnss_wlfw_fw_mem_ready_ind_cb(mut qmi_wlfw: *mut qmi_handle, mut sq: *mut sockaddr_qrtr, mut txn: *mut qmi_txn, mut data: *const core::ffi::c_void) {
    let mut plat_priv: *mut cnss_plat_data = { {
}
(((((((qmi_wlfw) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((840 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cnss_plat_data) };
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_fw_mem_ready_ind_cb\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Received QMI WLFW FW memory ready indication\n\0".as_ptr()) as *mut u8));
    if (!(!(txn).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_fw_mem_ready_ind_cb\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Spurious indication\n\0".as_ptr()) as *mut u8));
        return;
    }
    cnss_driver_event_post(plat_priv, (((3 as i32)) as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 3352
unsafe extern "C" fn cnss_wlfw_fw_ready_ind_cb(mut qmi_wlfw: *mut qmi_handle, mut sq: *mut sockaddr_qrtr, mut txn: *mut qmi_txn, mut data: *const core::ffi::c_void) {
    let mut plat_priv: *mut cnss_plat_data = { {
}
(((((((qmi_wlfw) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((840 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cnss_plat_data) };
    let mut cal_info: *mut cnss_cal_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_cal_info);
    if (!(!(txn).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_fw_ready_ind_cb\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Spurious indication\n\0".as_ptr()) as *mut u8));
        return;
    }
    if (((((*(plat_priv)).device_id) == ((((4353 as i32)) as u64)))) || ((((*(plat_priv)).device_id) == ((((4355 as i32)) as u64))))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_fw_ready_ind_cb\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Ignore FW Ready Indication for HST/HSP\0".as_ptr()) as *mut u8));
        return;
    }
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_fw_ready_ind_cb\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Received QMI WLFW FW ready indication.\n\0".as_ptr()) as *mut u8));
    cal_info = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut cnss_cal_info);
    if (!(!(cal_info).is_null())) {
        return;
    }
    (*(cal_info)).cal_status = (0 as u32);
    cnss_driver_event_post(plat_priv, (((6 as i32)) as u32), (0 as u32), ((cal_info) as *mut core::ffi::c_void));
}

// source line 3381
unsafe extern "C" fn cnss_wlfw_fw_init_done_ind_cb(mut qmi_wlfw: *mut qmi_handle, mut sq: *mut sockaddr_qrtr, mut txn: *mut qmi_txn, mut data: *const core::ffi::c_void) {
    let mut plat_priv: *mut cnss_plat_data = { {
}
(((((((qmi_wlfw) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((840 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cnss_plat_data) };
    let mut ind_msg: *const wlfw_fw_init_done_ind_msg_v01 = ((data) as *const wlfw_fw_init_done_ind_msg_v01);
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_fw_init_done_ind_cb\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Received QMI WLFW FW initialization done indication\n\0".as_ptr()) as *mut u8));
    if (!(!(txn).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_fw_init_done_ind_cb\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Spurious indication\n\0".as_ptr()) as *mut u8));
        return;
    }
    if ((*(ind_msg)).soft_sku_features_valid) != 0 {
        (*(plat_priv)).sku_features = (*(ind_msg)).soft_sku_features;
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_fw_init_done_ind_cb\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"SKU features enabled: %llu\0".as_ptr()) as *mut u8), (*(plat_priv)).sku_features);
    }
    cnss_driver_event_post(plat_priv, (((4 as i32)) as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 3403
unsafe extern "C" fn cnss_wlfw_pin_result_ind_cb(mut qmi_wlfw: *mut qmi_handle, mut sq: *mut sockaddr_qrtr, mut txn: *mut qmi_txn, mut data: *const core::ffi::c_void) {
    let mut plat_priv: *mut cnss_plat_data = { {
}
(((((((qmi_wlfw) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((840 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cnss_plat_data) };
    let mut ind_msg: *const wlfw_pin_connect_result_ind_msg_v01 = ((data) as *const wlfw_pin_connect_result_ind_msg_v01);
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_pin_result_ind_cb\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Received QMI WLFW pin connect result indication\n\0".as_ptr()) as *mut u8));
    if (!(!(txn).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_pin_result_ind_cb\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Spurious indication\n\0".as_ptr()) as *mut u8));
        return;
    }
    if ((*(ind_msg)).pwr_pin_result_valid) != 0 {
        ((*(plat_priv)).pin_result).fw_pwr_pin_result = (*(ind_msg)).pwr_pin_result;
    }
    if ((*(ind_msg)).phy_io_pin_result_valid) != 0 {
        ((*(plat_priv)).pin_result).fw_phy_io_pin_result = (*(ind_msg)).phy_io_pin_result;
    }
    if ((*(ind_msg)).rf_pin_result_valid) != 0 {
        ((*(plat_priv)).pin_result).fw_rf_pin_result = (*(ind_msg)).rf_pin_result;
    }
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_pin_result_ind_cb\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Pin connect Result: pwr_pin: 0x%x phy_io_pin: 0x%x rf_io_pin: 0x%x\n\0".as_ptr()) as *mut u8), (*(ind_msg)).pwr_pin_result, (*(ind_msg)).phy_io_pin_result, (*(ind_msg)).rf_pin_result);
}

// source line 3432
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_wlfw_cal_report_req_send_sync(mut plat_priv: *mut cnss_plat_data, mut cal_file_download_size: u32) -> i32 {
    let mut req: wlfw_cal_report_req_msg_v01 = core::mem::zeroed::<wlfw_cal_report_req_msg_v01>();
    let mut resp: wlfw_cal_report_resp_msg_v01 = core::mem::zeroed::<wlfw_cal_report_resp_msg_v01>();
    let mut txn: qmi_txn = core::mem::zeroed::<qmi_txn>();
    let mut ret: i32 = 0 as i32;
    '__lbl_out: {
        req = { let mut __init: wlfw_cal_report_req_msg_v01 = core::mem::zeroed();
__init.meta_data_len = (0 as u32);
__init };
        resp = { let mut __init: wlfw_cal_report_resp_msg_v01 = core::mem::zeroed();
__init };
        ret = (0 as i32);
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_cal_report_req_send_sync\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Sending cal file report request. File size: %d, state: 0x%lx\n\0".as_ptr()) as *mut u8), cal_file_download_size, (*(plat_priv)).driver_state);
        (req).cal_file_download_size_valid = (((1 as i32)) as u8);
        (req).cal_file_download_size = ((cal_file_download_size) as u64);
        ret = qmi_txn_init((((&raw mut (*(plat_priv)).qmi_wlfw)) as *mut qmi_handle), (((&raw mut (txn))) as *mut qmi_txn), (((((&raw mut (wlfw_cal_report_resp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), (((((&raw mut (resp))) as *mut wlfw_cal_report_resp_msg_v01)) as *mut core::ffi::c_void));
        if ((ret) < ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_cal_report_req_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to initialize txn for Cal Report request, err: %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        }
        ret = ((qmi_send_request((((&raw mut (*(plat_priv)).qmi_wlfw)) as *mut qmi_handle), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sockaddr_qrtr), (((&raw mut (txn))) as *mut qmi_txn), (38 as i32), (((43 as i32)) as u64), (((((&raw mut (wlfw_cal_report_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), (((((&raw mut (req))) as *mut wlfw_cal_report_req_msg_v01)) as *const core::ffi::c_void))) as i32);
        if ((ret) < ((0 as i32))) {
            qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_cal_report_req_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to send Cal Report request, err: %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        }
        ret = qmi_txn_wait((((&raw mut (txn))) as *mut qmi_txn), msecs_to_jiffies(((*(plat_priv)).ctrl_params).qmi_timeout));
        if ((ret) < ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_cal_report_req_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to wait for response of Cal Report request, err: %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        }
        if ((((((resp).resp).result) as i32)) != ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_cal_report_req_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Cal Report request failed, result: %d, err: %d\n\0".as_ptr()) as *mut u8), ((((resp).resp).result) as i32), ((((resp).resp).error) as i32));
            ret = (((((resp).resp).result) as i32)).wrapping_neg();
            break '__lbl_out;
        }
    } // label: out
    return ret;
    0 as i32
}

// source line 3478
unsafe extern "C" fn cnss_wlfw_cal_done_ind_cb(mut qmi_wlfw: *mut qmi_handle, mut sq: *mut sockaddr_qrtr, mut txn: *mut qmi_txn, mut data: *const core::ffi::c_void) {
    let mut plat_priv: *mut cnss_plat_data = { {
}
(((((((qmi_wlfw) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((840 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cnss_plat_data) };
    let mut ind: *const wlfw_cal_done_ind_msg_v01 = ((data) as *const wlfw_cal_done_ind_msg_v01);
    let mut cal_info: *mut cnss_cal_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_cal_info);
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_cal_done_ind_cb\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Received Cal done indication. File size: %d\n\0".as_ptr()) as *mut u8), (*(ind)).cal_file_upload_size);
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_cal_done_ind_cb\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"Calibration took %d ms\n\0".as_ptr()) as *mut u8), jiffies_to_msecs(((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_sub((*(plat_priv)).cal_time))));
    if (!(!(txn).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_cal_done_ind_cb\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Spurious indication\n\0".as_ptr()) as *mut u8));
        return;
    }
    if ((*(ind)).cal_file_upload_size_valid) != 0 {
        (*(plat_priv)).cal_file_size = (((*(ind)).cal_file_upload_size) as u32);
    }
    cal_info = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut cnss_cal_info);
    if (!(!(cal_info).is_null())) {
        return;
    }
    (*(cal_info)).cal_status = (0 as u32);
    cnss_driver_event_post(plat_priv, (((6 as i32)) as u32), (0 as u32), ((cal_info) as *mut core::ffi::c_void));
}

// source line 3506
unsafe extern "C" fn cnss_wlfw_qdss_trace_req_mem_ind_cb(mut qmi_wlfw: *mut qmi_handle, mut sq: *mut sockaddr_qrtr, mut txn: *mut qmi_txn, mut data: *const core::ffi::c_void) {
    let mut plat_priv: *mut cnss_plat_data = { {
}
(((((((qmi_wlfw) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((840 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cnss_plat_data) };
    let mut ind_msg: *const wlfw_qdss_trace_req_mem_ind_msg_v01 = ((data) as *const wlfw_qdss_trace_req_mem_ind_msg_v01);
    let mut i: i32 = 0 as i32;
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_qdss_trace_req_mem_ind_cb\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Received QMI WLFW QDSS trace request mem indication\n\0".as_ptr()) as *mut u8));
    if (!(!(txn).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_qdss_trace_req_mem_ind_cb\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Spurious indication\n\0".as_ptr()) as *mut u8));
        return;
    }
    if ((*(plat_priv)).qdss_mem_seg_len) != 0 {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_qdss_trace_req_mem_ind_cb\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Ignore double allocation for QDSS trace, current len %u\n\0".as_ptr()) as *mut u8), (*(plat_priv)).qdss_mem_seg_len);
        return;
    }
    if (((*(ind_msg)).mem_seg_len) > ((((52 as i32)) as u32))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_qdss_trace_req_mem_ind_cb\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Invalid seg len %u\n\0".as_ptr()) as *mut u8), (*(ind_msg)).mem_seg_len);
        return;
    }
    (*(plat_priv)).qdss_mem_seg_len = (*(ind_msg)).mem_seg_len;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(plat_priv)).qdss_mem_seg_len))) { break '__kf_loop_1; }
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_qdss_trace_req_mem_ind_cb\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"QDSS requests for memory, size: 0x%x, type: %u\n\0".as_ptr()) as *mut u8), ((*((((&raw const (*(ind_msg)).mem_seg)) as *const wlfw_mem_seg_s_v01)).wrapping_offset((i) as isize))).size, ((*((((&raw const (*(ind_msg)).mem_seg)) as *const wlfw_mem_seg_s_v01)).wrapping_offset((i) as isize))).r#type);
            ((*((((&raw mut (*(plat_priv)).qdss_mem)) as *mut cnss_fw_mem)).wrapping_offset((i) as isize))).r#type = ((((*((((&raw const (*(ind_msg)).mem_seg)) as *const wlfw_mem_seg_s_v01)).wrapping_offset((i) as isize))).r#type) as u32);
            ((*((((&raw mut (*(plat_priv)).qdss_mem)) as *mut cnss_fw_mem)).wrapping_offset((i) as isize))).size = ((((*((((&raw const (*(ind_msg)).mem_seg)) as *const wlfw_mem_seg_s_v01)).wrapping_offset((i) as isize))).size) as u64);
        }
    }
    cnss_driver_event_post(plat_priv, (((17 as i32)) as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 3555
unsafe extern "C" fn cnss_wlfw_fw_mem_file_save_ind_cb(mut qmi_wlfw: *mut qmi_handle, mut sq: *mut sockaddr_qrtr, mut txn: *mut qmi_txn, mut data: *const core::ffi::c_void) {
    let mut plat_priv: *mut cnss_plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data);
    let mut ind_msg: *const wlfw_qdss_trace_save_ind_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *const wlfw_qdss_trace_save_ind_msg_v01);
    let mut event_data: *mut cnss_qmi_event_fw_mem_file_save_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_qmi_event_fw_mem_file_save_data);
    let mut i: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_free_event_data: {
        plat_priv = { {
}
(((((((qmi_wlfw) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((840 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cnss_plat_data) };
        ind_msg = ((data) as *const wlfw_qdss_trace_save_ind_msg_v01);
        i = (0 as i32);
        if (((!(!(txn).is_null()))) || ((!(!(data).is_null())))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_fw_mem_file_save_ind_cb\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Spurious indication\n\0".as_ptr()) as *mut u8));
            return;
        }
        if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((21 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((21 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_fw_mem_file_save_ind_cb\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"CNSS Daemon not connected, ignore qdss save indication\n\0".as_ptr()) as *mut u8));
            return;
        }
        cnss_debug_ipc_log_print(cnss_ipc_log_long_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_fw_mem_file_save_ind_cb\0".as_ptr()) as *const u8), (((8 as i32)) as u32), (((8 as i32)) as u32), ((b"QMI fw_mem_file_save: source: %d  mem_seg: %d type: %u len: %u\n\0".as_ptr()) as *mut u8), (*(ind_msg)).source, (((*(ind_msg)).mem_seg_valid) as i32), ((*((((&raw const (*(ind_msg)).mem_seg)) as *const wlfw_mem_seg_resp_s_v01)).wrapping_offset(((0 as i32)) as isize))).r#type, (*(ind_msg)).mem_seg_len);
        event_data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((872u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((872u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut cnss_qmi_event_fw_mem_file_save_data);
        if (!(!(event_data).is_null())) {
            return;
        }
        (*(event_data)).mem_type = ((*((((&raw const (*(ind_msg)).mem_seg)) as *const wlfw_mem_seg_resp_s_v01)).wrapping_offset(((0 as i32)) as isize))).r#type;
        (*(event_data)).mem_seg_len = (*(ind_msg)).mem_seg_len;
        (*(event_data)).total_size = (*(ind_msg)).total_size;
        if ((*(ind_msg)).mem_seg_valid) != 0 {
            if (((*(ind_msg)).mem_seg_len) > ((((52 as i32)) as u32))) {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_fw_mem_file_save_ind_cb\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Invalid seg len indication\n\0".as_ptr()) as *mut u8));
                break '__lbl_free_event_data;
            }
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < ((*(ind_msg)).mem_seg_len))) { break '__kf_loop_1; }
                    ((*((((&raw mut (*(event_data)).mem_seg)) as *mut cnss_mem_seg)).wrapping_offset((i) as isize))).addr = ((*((((&raw const (*(ind_msg)).mem_seg)) as *const wlfw_mem_seg_resp_s_v01)).wrapping_offset((i) as isize))).addr;
                    ((*((((&raw mut (*(event_data)).mem_seg)) as *mut cnss_mem_seg)).wrapping_offset((i) as isize))).size = ((*((((&raw const (*(ind_msg)).mem_seg)) as *const wlfw_mem_seg_resp_s_v01)).wrapping_offset((i) as isize))).size;
                    if (((*(event_data)).mem_type) != (((*((((&raw const (*(ind_msg)).mem_seg)) as *const wlfw_mem_seg_resp_s_v01)).wrapping_offset((i) as isize))).r#type)) {
                        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_fw_mem_file_save_ind_cb\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"FW Mem file save ind cannot have multiple mem types\n\0".as_ptr()) as *mut u8));
                        break '__lbl_free_event_data;
                    }
                    cnss_debug_ipc_log_print(cnss_ipc_log_long_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_fw_mem_file_save_ind_cb\0".as_ptr()) as *const u8), (((8 as i32)) as u32), (((8 as i32)) as u32), ((b"seg-%d: addr 0x%llx size 0x%x\n\0".as_ptr()) as *mut u8), i, ((*((((&raw const (*(ind_msg)).mem_seg)) as *const wlfw_mem_seg_resp_s_v01)).wrapping_offset((i) as isize))).addr, ((*((((&raw const (*(ind_msg)).mem_seg)) as *const wlfw_mem_seg_resp_s_v01)).wrapping_offset((i) as isize))).size);
                }
            }
        }
        if ((*(ind_msg)).file_name_valid) != 0 {
            sized_strscpy((((&raw mut (*(event_data)).file_name)) as *mut u8), (((&raw const (*(ind_msg)).file_name)) as *const u8), (((17 as i32)) as u64));
        }
        if (((*(ind_msg)).source) == ((((1 as i32)) as u32))) {
            if (!(((*(ind_msg)).file_name_valid) != 0)) {
                sized_strscpy((((&raw mut (*(event_data)).file_name)) as *mut u8), ((b"qdss_trace_wcss_etb\0".as_ptr()) as *const u8), (((17 as i32)) as u64));
            }
            cnss_driver_event_post(plat_priv, (((20 as i32)) as u32), (0 as u32), ((event_data) as *mut core::ffi::c_void));
        } else {
            if (((*(event_data)).mem_type) == ((6 as i32))) {
                if (!(((*(ind_msg)).file_name_valid) != 0)) {
                    sized_strscpy((((&raw mut (*(event_data)).file_name)) as *mut u8), ((b"qdss_trace_ddr\0".as_ptr()) as *const u8), (((17 as i32)) as u64));
                }
            } else {
                if (!(((*(ind_msg)).file_name_valid) != 0)) {
                    sized_strscpy((((&raw mut (*(event_data)).file_name)) as *mut u8), ((b"fw_mem_dump\0".as_ptr()) as *const u8), (((17 as i32)) as u64));
                }
            }
            cnss_driver_event_post(plat_priv, (((18 as i32)) as u32), (0 as u32), ((event_data) as *mut core::ffi::c_void));
        }
        return;
    } // label: free_event_data
    kfree(((event_data) as *const core::ffi::c_void));
}

// source line 3636
unsafe extern "C" fn cnss_wlfw_qdss_trace_free_ind_cb(mut qmi_wlfw: *mut qmi_handle, mut sq: *mut sockaddr_qrtr, mut txn: *mut qmi_txn, mut data: *const core::ffi::c_void) {
    let mut plat_priv: *mut cnss_plat_data = { {
}
(((((((qmi_wlfw) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((840 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cnss_plat_data) };
    cnss_driver_event_post(plat_priv, (((19 as i32)) as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 3648
unsafe extern "C" fn cnss_wlfw_respond_get_info_ind_cb(mut qmi_wlfw: *mut qmi_handle, mut sq: *mut sockaddr_qrtr, mut txn: *mut qmi_txn, mut data: *const core::ffi::c_void) {
    let mut plat_priv: *mut cnss_plat_data = { {
}
(((((((qmi_wlfw) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((840 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cnss_plat_data) };
    let mut ind_msg: *const wlfw_respond_get_info_ind_msg_v01 = ((data) as *const wlfw_respond_get_info_ind_msg_v01);
    cnss_debug_ipc_log_print(cnss_ipc_log_long_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_respond_get_info_ind_cb\0".as_ptr()) as *const u8), (((8 as i32)) as u32), (((7 as i32)) as u32), ((b"Received QMI WLFW respond get info indication\n\0".as_ptr()) as *mut u8));
    if (!(!(txn).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_respond_get_info_ind_cb\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Spurious indication\n\0".as_ptr()) as *mut u8));
        return;
    }
    cnss_debug_ipc_log_print(cnss_ipc_log_long_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_respond_get_info_ind_cb\0".as_ptr()) as *const u8), (((8 as i32)) as u32), (((7 as i32)) as u32), ((b"Extract message with event length: %d, type: %d, is last: %d, seq no: %d\n\0".as_ptr()) as *mut u8), (*(ind_msg)).data_len, (((*(ind_msg)).r#type) as i32), (((*(ind_msg)).is_last) as i32), (*(ind_msg)).seq_no);
    if ((!((*(plat_priv)).get_info_cb_ctx).is_null()) && (((*(plat_priv)).get_info_cb).is_some())) {
        (((*(plat_priv)).get_info_cb).unwrap_unchecked())((*(plat_priv)).get_info_cb_ctx, (((((&raw const (*(ind_msg)).data)) as *const u8)) as *mut core::ffi::c_void), (((*(ind_msg)).data_len) as i32));
    }
}

// source line 3674
unsafe extern "C" fn cnss_wlfw_driver_async_data_ind_cb(mut qmi_wlfw: *mut qmi_handle, mut sq: *mut sockaddr_qrtr, mut txn: *mut qmi_txn, mut data: *const core::ffi::c_void) {
    let mut plat_priv: *mut cnss_plat_data = { {
}
(((((((qmi_wlfw) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((840 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cnss_plat_data) };
    let mut ind_msg: *const wlfw_driver_async_data_ind_msg_v01 = ((data) as *const wlfw_driver_async_data_ind_msg_v01);
    cnss_debug_ipc_log_print(cnss_ipc_log_long_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_driver_async_data_ind_cb\0".as_ptr()) as *const u8), (((8 as i32)) as u32), (((7 as i32)) as u32), ((b"Received QMI WLFW driver async data indication\n\0".as_ptr()) as *mut u8));
    if (!(!(txn).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_driver_async_data_ind_cb\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Spurious indication\n\0".as_ptr()) as *mut u8));
        return;
    }
    cnss_debug_ipc_log_print(cnss_ipc_log_long_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_driver_async_data_ind_cb\0".as_ptr()) as *const u8), (((8 as i32)) as u32), (((7 as i32)) as u32), ((b"Extract message with event length: %d, type: %d\n\0".as_ptr()) as *mut u8), (*(ind_msg)).data_len, (((*(ind_msg)).r#type) as i32));
    if ((!((*(plat_priv)).get_driver_async_data_ctx).is_null()) && (((*(plat_priv)).get_driver_async_data_cb).is_some())) {
        (((*(plat_priv)).get_driver_async_data_cb).unwrap_unchecked())((*(plat_priv)).get_driver_async_data_ctx, (*(ind_msg)).r#type, (((((&raw const (*(ind_msg)).data)) as *const u8)) as *mut core::ffi::c_void), (((*(ind_msg)).data_len) as i32));
    }
}

// source line 3700
unsafe extern "C" fn cnss_wlfw_xo_trim_ind_cb(mut qmi_wlfw: *mut qmi_handle, mut sq: *mut sockaddr_qrtr, mut txn: *mut qmi_txn, mut data: *const core::ffi::c_void) {
    let mut plat_priv: *mut cnss_plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data);
    let mut ind_msg: *const wlfw_xo_trim_ind_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *const wlfw_xo_trim_ind_msg_v01);
    let mut trim_value: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        plat_priv = { {
}
(((((((qmi_wlfw) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((840 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cnss_plat_data) };
        ind_msg = ((data) as *const wlfw_xo_trim_ind_msg_v01);
        if (!(!(txn).is_null())) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_xo_trim_ind_cb\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Spurious XO_TRIM indication\n\0".as_ptr()) as *mut u8));
            return;
        }
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_xo_trim_ind_cb\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Received XO_TRIM with trim val: %d\n\0".as_ptr()) as *mut u8), (((*(ind_msg)).trim_val) as i32));
        trim_value = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((1u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((1u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
        if (!(!(trim_value).is_null())) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_xo_trim_ind_cb\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to allocate memory\n\0".as_ptr()) as *mut u8));
            break '__lbl_out;
        }
        (*(trim_value)) = (*(ind_msg)).trim_val;
    } // label: out
    cnss_driver_event_post(plat_priv, (((22 as i32)) as u32), (0 as u32), ((trim_value) as *mut core::ffi::c_void));
}

// source line 3729
unsafe extern "C" fn cnss_ims_wfc_call_twt_cfg_send_sync(mut plat_priv: *mut cnss_plat_data, mut ind_msg: *const wlfw_wfc_call_twt_config_ind_msg_v01) -> i32 {
    let mut req: *mut ims_private_service_wfc_call_twt_config_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ims_private_service_wfc_call_twt_config_req_msg_v01);
    let mut resp: *mut ims_private_service_wfc_call_twt_config_rsp_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ims_private_service_wfc_call_twt_config_rsp_msg_v01);
    let mut txn: qmi_txn = core::mem::zeroed::<qmi_txn>();
    let mut ret: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        ret = (0 as i32);
        if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((14 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((14 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_ims_wfc_call_twt_cfg_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Drop FW WFC indication as IMS QMI not connected\n\0".as_ptr()) as *mut u8));
            return ((22 as i32)).wrapping_neg();
        }
        req = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((40u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((40u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ims_private_service_wfc_call_twt_config_req_msg_v01);
        if (!(!(req).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        resp = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut ims_private_service_wfc_call_twt_config_rsp_msg_v01);
        if (!(!(resp).is_null())) {
            kfree(((req) as *const core::ffi::c_void));
            return ((12 as i32)).wrapping_neg();
        }
        (*(req)).twt_sta_start_valid = (*(ind_msg)).twt_sta_start_valid;
        (*(req)).twt_sta_start = (*(ind_msg)).twt_sta_start;
        (*(req)).twt_sta_int_valid = (*(ind_msg)).twt_sta_int_valid;
        (*(req)).twt_sta_int = (*(ind_msg)).twt_sta_int;
        (*(req)).twt_sta_upo_valid = (*(ind_msg)).twt_sta_upo_valid;
        (*(req)).twt_sta_upo = (*(ind_msg)).twt_sta_upo;
        (*(req)).twt_sta_sp_valid = (*(ind_msg)).twt_sta_sp_valid;
        (*(req)).twt_sta_sp = (*(ind_msg)).twt_sta_sp;
        (*(req)).twt_sta_dl_valid = (*(req)).twt_sta_dl_valid;
        (*(req)).twt_sta_dl = (*(req)).twt_sta_dl;
        (*(req)).twt_sta_config_changed_valid = (*(ind_msg)).twt_sta_config_changed_valid;
        (*(req)).twt_sta_config_changed = (*(ind_msg)).twt_sta_config_changed;
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_ims_wfc_call_twt_cfg_send_sync\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"CNSS->IMS: TWT_CFG_REQ: state: 0x%lx\n\0".as_ptr()) as *mut u8), (*(plat_priv)).driver_state);
        ret = qmi_txn_init((((&raw mut (*(plat_priv)).ims_qmi)) as *mut qmi_handle), (((&raw mut (txn))) as *mut qmi_txn), (((((&raw mut (ims_private_service_wfc_call_twt_config_rsp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((resp) as *mut core::ffi::c_void));
        if ((ret) < ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_ims_wfc_call_twt_cfg_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"CNSS->IMS: TWT_CFG_REQ: QMI Txn Init Err: %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        }
        ret = ((qmi_send_request((((&raw mut (*(plat_priv)).ims_qmi)) as *mut qmi_handle), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sockaddr_qrtr), (((&raw mut (txn))) as *mut qmi_txn), (65 as i32), (((35 as i32)) as u64), (((((&raw mut (ims_private_service_wfc_call_twt_config_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((req) as *const core::ffi::c_void))) as i32);
        if ((ret) < ((0 as i32))) {
            qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_ims_wfc_call_twt_cfg_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"CNSS->IMS: TWT_CFG_REQ: QMI Send Err: %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        }
        ret = qmi_txn_wait((((&raw mut (txn))) as *mut qmi_txn), msecs_to_jiffies(((*(plat_priv)).ctrl_params).qmi_timeout));
        if ((ret) < ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_ims_wfc_call_twt_cfg_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"IMS->CNSS: TWT_CFG_RSP: QMI Wait Err: %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        }
        if ((((((*(resp)).resp).result) as i32)) != ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_ims_wfc_call_twt_cfg_send_sync\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"IMS->CNSS: TWT_CFG_RSP: Result: %d Err: %d\n\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32));
            ret = (((((*(resp)).resp).result) as i32)).wrapping_neg();
            break '__lbl_out;
        }
        ret = (0 as i32);
    } // label: out
    kfree(((req) as *const core::ffi::c_void));
    kfree(((resp) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 3810
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_process_twt_cfg_ind_event(mut plat_priv: *mut cnss_plat_data, mut data: *mut core::ffi::c_void) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut ind_msg: *mut wlfw_wfc_call_twt_config_ind_msg_v01 = ((data) as *mut wlfw_wfc_call_twt_config_ind_msg_v01);
    ret = cnss_ims_wfc_call_twt_cfg_send_sync(plat_priv, ((ind_msg) as *const wlfw_wfc_call_twt_config_ind_msg_v01));
    kfree(((data) as *const core::ffi::c_void));
    return ret;
}

// source line 3821
unsafe extern "C" fn cnss_wlfw_process_twt_cfg_ind(mut qmi_wlfw: *mut qmi_handle, mut sq: *mut sockaddr_qrtr, mut txn: *mut qmi_txn, mut data: *const core::ffi::c_void) {
    let mut plat_priv: *mut cnss_plat_data = { {
}
(((((((qmi_wlfw) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((840 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cnss_plat_data) };
    let mut ind_msg: *const wlfw_wfc_call_twt_config_ind_msg_v01 = ((data) as *const wlfw_wfc_call_twt_config_ind_msg_v01);
    let mut event_data: *mut wlfw_wfc_call_twt_config_ind_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_wfc_call_twt_config_ind_msg_v01);
    if (!(!(txn).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_process_twt_cfg_ind\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"FW->CNSS: TWT_CFG_IND: Spurious indication\n\0".as_ptr()) as *mut u8));
        return;
    }
    if (!(!(ind_msg).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_process_twt_cfg_ind\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"FW->CNSS: TWT_CFG_IND: Invalid indication\n\0".as_ptr()) as *mut u8));
        return;
    }
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_process_twt_cfg_ind\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"FW->CNSS: TWT_CFG_IND: %x %llx, %x %x, %x %x, %x %x, %x %x, %x %x\n\0".as_ptr()) as *mut u8), (((*(ind_msg)).twt_sta_start_valid) as i32), (*(ind_msg)).twt_sta_start, (((*(ind_msg)).twt_sta_int_valid) as i32), (((*(ind_msg)).twt_sta_int) as i32), (((*(ind_msg)).twt_sta_upo_valid) as i32), (((*(ind_msg)).twt_sta_upo) as i32), (((*(ind_msg)).twt_sta_sp_valid) as i32), (((*(ind_msg)).twt_sta_sp) as i32), (((*(ind_msg)).twt_sta_dl_valid) as i32), (((*(ind_msg)).twt_sta_dl) as i32), (((*(ind_msg)).twt_sta_config_changed_valid) as i32), (((*(ind_msg)).twt_sta_config_changed) as i32));
    event_data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = kmemdup_noprof(((ind_msg) as *const core::ffi::c_void), (40u64), (3264 as u32));
    {
    }
} else {
    _res = kmemdup_noprof(((ind_msg) as *const core::ffi::c_void), (40u64), (3264 as u32));
}
_res } }) as *mut wlfw_wfc_call_twt_config_ind_msg_v01);
    if (!(!(event_data).is_null())) {
        return;
    }
    cnss_driver_event_post(plat_priv, (((16 as i32)) as u32), (0 as u32), ((event_data) as *mut core::ffi::c_void));
}

// source line 3960
unsafe extern "C" fn cnss_kernel_connect(mut sock: *mut socket, mut sq: *mut sockaddr_qrtr, mut addrlen: i32, mut flags: i32) -> i32 {
    return kernel_connect(sock, ((sq) as *mut sockaddr_unsized), addrlen, flags);
}

// source line 3977
unsafe extern "C" fn cnss_wlfw_connect_to_server(mut plat_priv: *mut cnss_plat_data, mut data: *mut core::ffi::c_void) -> i32 {
    let mut event_data: *mut cnss_qmi_event_server_arrive_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_qmi_event_server_arrive_data);
    let mut qmi_wlfw: *mut qmi_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qmi_handle);
    let mut sq: sockaddr_qrtr = core::mem::zeroed::<sockaddr_qrtr>();
    let mut ret: i32 = 0 as i32;
    '__lbl_out: {
        event_data = ((data) as *mut cnss_qmi_event_server_arrive_data);
        qmi_wlfw = (((&raw mut (*(plat_priv)).qmi_wlfw)) as *mut qmi_handle);
        sq = { let mut __init: sockaddr_qrtr = core::mem::zeroed();
__init.sq_family = (0 as u16);
__init };
        ret = (0 as i32);
        if (!(!(event_data).is_null())) {
            return ((22 as i32)).wrapping_neg();
        }
        (sq).sq_family = (((42 as i32)) as u16);
        (sq).sq_node = (*(event_data)).node;
        (sq).sq_port = (*(event_data)).port;
        ret = cnss_kernel_connect((*(qmi_wlfw)).sock, (((&raw mut (sq))) as *mut sockaddr_qrtr), (((12u64)) as i32), (0 as i32));
        if ((ret) < ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_connect_to_server\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to connect to QMI WLFW remote service port\n\0".as_ptr()) as *mut u8));
            break '__lbl_out;
        }
        set_bit((0 as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_connect_to_server\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"QMI WLFW service connected, state: 0x%lx\n\0".as_ptr()) as *mut u8), (*(plat_priv)).driver_state);
        kfree(((data) as *const core::ffi::c_void));
        return (0 as i32);
    } // label: out
    {
    }
    kfree(((data) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 4012
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_wlfw_server_arrive(mut plat_priv: *mut cnss_plat_data, mut data: *mut core::ffi::c_void) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut __ret_warn_on: i32 = 0 as i32;
    '__lbl_out: {
        ret = (0 as i32);
        if (!(!(plat_priv).is_null())) {
            return ((19 as i32)).wrapping_neg();
        }
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_server_arrive\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unexpected WLFW server arrive\n\0".as_ptr()) as *mut u8));
            {
                {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_server_arrive\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"ASSERT at line %d\n\0".as_ptr()) as *mut u8), (4021 as i32));
                    { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_cnss2_qmi_22();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        cnss_ignore_qmi_failure(((0 as i32)) != 0);
        ret = cnss_wlfw_connect_to_server(plat_priv, data);
        if ((ret) < ((0 as i32))) {
            break '__lbl_out;
        }
        ret = cnss_wlfw_ind_register_send_sync(plat_priv);
        if ((ret) < ((0 as i32))) {
            if ((ret) == (((114 as i32)).wrapping_neg())) {
                ret = (0 as i32);
            }
            break '__lbl_out;
        }
        ret = cnss_wlfw_host_cap_send_sync(plat_priv);
        if ((ret) < ((0 as i32))) {
            break '__lbl_out;
        }
        return (0 as i32);
    } // label: out
    return ret;
    0 as i32
}

// source line 4048
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_wlfw_server_exit(mut plat_priv: *mut cnss_plat_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    if (((!(!(plat_priv).is_null()))) || ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0)))) {
        return ((19 as i32)).wrapping_neg();
    }
    clear_bit((0 as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_server_exit\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"QMI WLFW service disconnected, state: 0x%lx\n\0".as_ptr()) as *mut u8), (*(plat_priv)).driver_state);
    cnss_qmi_deinit(plat_priv);
    clear_bit((((19 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
    ret = cnss_qmi_init(plat_priv);
    if ((ret) < ((0 as i32))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_server_exit\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"QMI WLFW service registraton failed, ret\n\0".as_ptr()) as *mut u8), ret);
        {
            {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlfw_server_exit\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"ASSERT at line %d\n\0".as_ptr()) as *mut u8), (4068 as i32));
                { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_cnss2_qmi_23();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
            }
        }
    }
    return (0 as i32);
}

// source line 4073
unsafe extern "C" fn wlfw_new_server(mut qmi_wlfw: *mut qmi_handle, mut service: *mut qmi_service) -> i32 {
    let mut plat_priv: *mut cnss_plat_data = { {
}
(((((((qmi_wlfw) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((840 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cnss_plat_data) };
    let mut event_data: *mut cnss_qmi_event_server_arrive_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_qmi_event_server_arrive_data);
    if ((!(plat_priv).is_null()) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((19 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((19 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"wlfw_new_server\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"WLFW server delete in progress, Ignore server arrive, state: 0x%lx\n\0".as_ptr()) as *mut u8), (*(plat_priv)).driver_state);
        return (0 as i32);
    }
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"wlfw_new_server\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"WLFW server arriving: node %u port %u\n\0".as_ptr()) as *mut u8), (*(service)).node, (*(service)).port);
    event_data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((8u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((8u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut cnss_qmi_event_server_arrive_data);
    if (!(!(event_data).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(event_data)).node = (*(service)).node;
    (*(event_data)).port = (*(service)).port;
    cnss_driver_event_post(plat_priv, (0 as u32), (0 as u32), ((event_data) as *mut core::ffi::c_void));
    return (0 as i32);
}

// source line 4102
unsafe extern "C" fn wlfw_del_server(mut qmi_wlfw: *mut qmi_handle, mut service: *mut qmi_service) {
    let mut plat_priv: *mut cnss_plat_data = { {
}
(((((((qmi_wlfw) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((840 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cnss_plat_data) };
    if ((!(plat_priv).is_null()) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((19 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((19 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"wlfw_del_server\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"WLFW server delete in progress, Ignore server delete, state: 0x%lx\n\0".as_ptr()) as *mut u8), (*(plat_priv)).driver_state);
        return;
    }
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"wlfw_del_server\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"WLFW server exiting\n\0".as_ptr()) as *mut u8));
    if !(plat_priv).is_null() {
        cnss_ignore_qmi_failure(((1 as i32)) != 0);
        set_bit((((19 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
    }
    cnss_driver_event_post(plat_priv, (((1 as i32)) as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 4130
unsafe extern "C" fn cnss_qmi_add_lookup(mut plat_priv: *mut cnss_plat_data) -> i32 {
    let mut id: u32 = (((1 as i32)) as u32);
    if (((((((cnss_is_dual_wlan_enabled()) as i32)) != 0) && ((((*(plat_priv)).qrtr_node_id) != ((0 as i32)))))) && ((((*(plat_priv)).wlfw_service_instance_id) != ((0 as u32))))) {
        id = (*(plat_priv)).wlfw_service_instance_id;
    }
    return qmi_add_lookup((((&raw mut (*(plat_priv)).qmi_wlfw)) as *mut qmi_handle), (((69 as i32)) as u32), (((1 as i32)) as u32), id);
}

// source line 4145
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_qmi_init(mut plat_priv: *mut cnss_plat_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    '__lbl_out: {
        ret = (0 as i32);
        cnss_get_qrtr_info(plat_priv);
        ret = qmi_handle_init((((&raw mut (*(plat_priv)).qmi_wlfw)) as *mut qmi_handle), (((8192 as i32)) as u64), (((((&raw mut (qmi_wlfw_ops))) as *mut qmi_ops)) as *const qmi_ops), (((((&raw mut (qmi_wlfw_msg_handlers))) as *mut qmi_msg_handler)) as *const qmi_msg_handler));
        if ((ret) < ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_qmi_init\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to initialize WLFW QMI handle, err: %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        }
        ret = cnss_qmi_add_lookup(plat_priv);
        if ((ret) < ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_qmi_init\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to add WLFW QMI lookup, err: %d\n\0".as_ptr()) as *mut u8), ret);
        }
    } // label: out
    return ret;
    0 as i32
}

// source line 4167
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_qmi_deinit(mut plat_priv: *mut cnss_plat_data) {
    qmi_handle_release((((&raw mut (*(plat_priv)).qmi_wlfw)) as *mut qmi_handle));
}

// source line 4172
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_qmi_get_dms_mac(mut plat_priv: *mut cnss_plat_data) -> i32 {
    let mut req: dms_get_mac_address_req_msg_v01 = core::mem::zeroed::<dms_get_mac_address_req_msg_v01>();
    let mut resp: dms_get_mac_address_resp_msg_v01 = core::mem::zeroed::<dms_get_mac_address_resp_msg_v01>();
    let mut txn: qmi_txn = core::mem::zeroed::<qmi_txn>();
    let mut ret: i32 = 0 as i32;
    '__lbl_out: {
        ret = (0 as i32);
        if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((20 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((20 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_qmi_get_dms_mac\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"DMS QMI connection not established\n\0".as_ptr()) as *mut u8));
            return ((22 as i32)).wrapping_neg();
        }
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_qmi_get_dms_mac\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Requesting DMS MAC address\0".as_ptr()) as *mut u8));
        memset((((((&raw mut (resp))) as *mut dms_get_mac_address_resp_msg_v01)) as *mut core::ffi::c_void), (0 as i32), (20u64));
        ret = qmi_txn_init((((&raw mut (*(plat_priv)).qmi_dms)) as *mut qmi_handle), (((&raw mut (txn))) as *mut qmi_txn), (((((&raw mut (dms_get_mac_address_resp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), (((((&raw mut (resp))) as *mut dms_get_mac_address_resp_msg_v01)) as *mut core::ffi::c_void));
        if ((ret) < ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_qmi_get_dms_mac\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to initialize txn for dms, err: %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        }
        (req).device = (0 as i32);
        ret = ((qmi_send_request((((&raw mut (*(plat_priv)).qmi_dms)) as *mut qmi_handle), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sockaddr_qrtr), (((&raw mut (txn))) as *mut qmi_txn), (92 as i32), (((7 as i32)) as u64), (((((&raw mut (dms_get_mac_address_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), (((((&raw mut (req))) as *mut dms_get_mac_address_req_msg_v01)) as *const core::ffi::c_void))) as i32);
        if ((ret) < ((0 as i32))) {
            qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_qmi_get_dms_mac\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to send QMI_DMS_GET_MAC_ADDRESS_REQ_V01, err: %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        }
        ret = qmi_txn_wait((((&raw mut (txn))) as *mut qmi_txn), msecs_to_jiffies(((*(plat_priv)).ctrl_params).qmi_timeout));
        if ((ret) < ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_qmi_get_dms_mac\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to wait for QMI_DMS_GET_MAC_ADDRESS_RESP_V01, err: %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        }
        if ((((((resp).resp).result) as i32)) != ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_qmi_get_dms_mac\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"QMI_DMS_GET_MAC_ADDRESS_REQ_V01 failed, result: %d, err: %d\n\0".as_ptr()) as *mut u8), ((((resp).resp).result) as i32), ((((resp).resp).error) as i32));
            ret = (((((resp).resp).result) as i32)).wrapping_neg();
            break '__lbl_out;
        }
        if (((!(((resp).mac_address_valid) != 0))) || ((((resp).mac_address_len) != ((((6 as i32)) as u32))))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_qmi_get_dms_mac\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Invalid MAC address received from DMS\n\0".as_ptr()) as *mut u8));
            ((*(plat_priv)).dms).mac_valid = (0 as u32);
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        ((*(plat_priv)).dms).mac_valid = (((1 as i32)) as u32);
        memcpy((((((&raw mut ((*(plat_priv)).dms).mac)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (resp).mac_address)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u64));
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_qmi_get_dms_mac\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"Received DMS MAC: [%pM]\n\0".as_ptr()) as *mut u8), (((&raw mut ((*(plat_priv)).dms).mac)) as *mut u8));
        return (0 as i32);
    } // label: out
    return ret;
    0 as i32
}

// source line 4233
unsafe extern "C" fn cnss_dms_connect_to_server(mut plat_priv: *mut cnss_plat_data, mut node: u32, mut port: u32) -> i32 {
    let mut qmi_dms: *mut qmi_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qmi_handle);
    let mut sq: sockaddr_qrtr = core::mem::zeroed::<sockaddr_qrtr>();
    let mut ret: i32 = 0 as i32;
    '__lbl_out: {
        qmi_dms = (((&raw mut (*(plat_priv)).qmi_dms)) as *mut qmi_handle);
        sq = { let mut __init: sockaddr_qrtr = core::mem::zeroed();
__init.sq_family = (0 as u16);
__init };
        ret = (0 as i32);
        (sq).sq_family = (((42 as i32)) as u16);
        (sq).sq_node = node;
        (sq).sq_port = port;
        ret = cnss_kernel_connect((*(qmi_dms)).sock, (((&raw mut (sq))) as *mut sockaddr_qrtr), (((12u64)) as i32), (0 as i32));
        if ((ret) < ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_dms_connect_to_server\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to connect to QMI DMS remote service Node: %d Port: %d\n\0".as_ptr()) as *mut u8), node, port);
            break '__lbl_out;
        }
        set_bit((((20 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_dms_connect_to_server\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"QMI DMS service connected, state: 0x%lx\n\0".as_ptr()) as *mut u8), (*(plat_priv)).driver_state);
    } // label: out
    return ret;
    0 as i32
}

// source line 4258
unsafe extern "C" fn dms_new_server(mut qmi_dms: *mut qmi_handle, mut service: *mut qmi_service) -> i32 {
    let mut plat_priv: *mut cnss_plat_data = { {
}
(((((((qmi_dms) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1104 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cnss_plat_data) };
    if (!(!(service).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    return cnss_dms_connect_to_server(plat_priv, (*(service)).node, (*(service)).port);
}

// source line 4271
unsafe extern "C" fn cnss_dms_server_exit_work(mut work: *mut work_struct) {
    let mut ret: i32 = 0 as i32;
    let mut plat_priv: *mut cnss_plat_data = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((808 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cnss_plat_data) };
    cnss_dms_deinit(plat_priv);
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_dms_server_exit_work\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"QMI DMS Server Exit\0".as_ptr()) as *mut u8));
    clear_bit((((27 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
    ret = cnss_dms_init(plat_priv);
    if ((ret) < ((0 as i32))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_dms_server_exit_work\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"QMI DMS service registraton failed, ret\n\0".as_ptr()) as *mut u8), ret);
    }
}

// source line 4287
unsafe extern "C" fn dms_del_server(mut qmi_dms: *mut qmi_handle, mut service: *mut qmi_service) {
    let mut plat_priv: *mut cnss_plat_data = { {
}
(((((((qmi_dms) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1104 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cnss_plat_data) };
    if (!(!(plat_priv).is_null())) {
        return;
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((27 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((27 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"dms_del_server\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"DMS server delete or cnss remove in progress, Ignore server delete: 0x%lx\n\0".as_ptr()) as *mut u8), (*(plat_priv)).driver_state);
        return;
    }
    set_bit((((27 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
    clear_bit((((20 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"dms_del_server\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"QMI DMS service disconnected, state: 0x%lx\n\0".as_ptr()) as *mut u8), (*(plat_priv)).driver_state);
    schedule_work((((&raw mut (*(plat_priv)).cnss_dms_del_work)) as *mut work_struct));
}

// source line 4309
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_cancel_dms_work(mut plat_priv: *mut cnss_plat_data) {
    cancel_work_sync((((&raw mut (*(plat_priv)).cnss_dms_del_work)) as *mut work_struct));
}

// source line 4319
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_dms_init(mut plat_priv: *mut cnss_plat_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_out: {
        ret = (0 as i32);
        ret = qmi_handle_init((((&raw mut (*(plat_priv)).qmi_dms)) as *mut qmi_handle), (((256 as i32)) as u64), (((((&raw mut (qmi_dms_ops))) as *mut qmi_ops)) as *const qmi_ops), (core::ptr::null_mut::<core::ffi::c_void>() as *const qmi_msg_handler));
        if ((ret) < ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_dms_init\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to initialize DMS handle, err: %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        }
        {
            {
                __init_work((((&raw mut (*(plat_priv)).cnss_dms_del_work)) as *mut work_struct), (0 as i32));
                (*((((&raw mut (*(plat_priv)).cnss_dms_del_work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(plat_priv)).cnss_dms_del_work)) as *mut work_struct))).entry)) as *mut list_head));
                (*((((&raw mut (*(plat_priv)).cnss_dms_del_work)) as *mut work_struct))).func = Some(cnss_dms_server_exit_work);
            }
        }
        ret = qmi_add_lookup((((&raw mut (*(plat_priv)).qmi_dms)) as *mut qmi_handle), (((2 as i32)) as u32), (((1 as i32)) as u32), (0 as u32));
        if ((ret) < ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_dms_init\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to add DMS lookup, err: %d\n\0".as_ptr()) as *mut u8), ret);
        }
    } // label: out
    return ret;
    0 as i32
}

// source line 4340
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_dms_deinit(mut plat_priv: *mut cnss_plat_data) {
    set_bit((((27 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
    qmi_handle_release((((&raw mut (*(plat_priv)).qmi_dms)) as *mut qmi_handle));
}

// source line 4346
#[unsafe(no_mangle)]
pub unsafe extern "C" fn coex_antenna_switch_to_wlan_send_sync_msg(mut plat_priv: *mut cnss_plat_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut req: *mut coex_antenna_switch_to_wlan_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut coex_antenna_switch_to_wlan_req_msg_v01);
    let mut resp: *mut coex_antenna_switch_to_wlan_resp_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut coex_antenna_switch_to_wlan_resp_msg_v01);
    let mut txn: qmi_txn = core::mem::zeroed::<qmi_txn>();
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        if (!(!(plat_priv).is_null())) {
            return ((19 as i32)).wrapping_neg();
        }
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"coex_antenna_switch_to_wlan_send_sync_msg\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Sending coex antenna switch_to_wlan\n\0".as_ptr()) as *mut u8));
        req = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((8u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((8u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut coex_antenna_switch_to_wlan_req_msg_v01);
        if (!(!(req).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        resp = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((16u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((16u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut coex_antenna_switch_to_wlan_resp_msg_v01);
        if (!(!(resp).is_null())) {
            kfree(((req) as *const core::ffi::c_void));
            return ((12 as i32)).wrapping_neg();
        }
        (*(req)).antenna = (*(plat_priv)).antenna;
        ret = qmi_txn_init((((&raw mut (*(plat_priv)).coex_qmi)) as *mut qmi_handle), (((&raw mut (txn))) as *mut qmi_txn), (((((&raw mut (coex_antenna_switch_to_wlan_resp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((resp) as *mut core::ffi::c_void));
        if ((ret) < ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"coex_antenna_switch_to_wlan_send_sync_msg\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Fail to init txn for coex antenna switch_to_wlan resp %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        }
        ret = ((qmi_send_request((((&raw mut (*(plat_priv)).coex_qmi)) as *mut qmi_handle), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sockaddr_qrtr), (((&raw mut (txn))) as *mut qmi_txn), (66 as i32), (((11 as i32)) as u64), (((((&raw mut (coex_antenna_switch_to_wlan_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((req) as *const core::ffi::c_void))) as i32);
        if ((ret) < ((0 as i32))) {
            qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"coex_antenna_switch_to_wlan_send_sync_msg\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Fail to send coex antenna switch_to_wlan req %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        }
        ret = qmi_txn_wait((((&raw mut (txn))) as *mut qmi_txn), msecs_to_jiffies(((*(plat_priv)).ctrl_params).qmi_timeout));
        if ((ret) < ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"coex_antenna_switch_to_wlan_send_sync_msg\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Coex antenna switch_to_wlan resp wait failed with ret %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        } else {
            if ((((((*(resp)).resp).result) as i32)) != ((0 as i32))) {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"coex_antenna_switch_to_wlan_send_sync_msg\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Coex antenna switch_to_wlan request rejected, result:%d error:%d\n\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32));
                ret = (((((*(resp)).resp).result) as i32)).wrapping_neg();
                break '__lbl_out;
            }
        }
        if ((*(resp)).grant_valid) != 0 {
            (*(plat_priv)).grant = (*(resp)).grant;
        }
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"coex_antenna_switch_to_wlan_send_sync_msg\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Coex antenna grant: 0x%llx\n\0".as_ptr()) as *mut u8), (*(resp)).grant);
        kfree(((resp) as *const core::ffi::c_void));
        kfree(((req) as *const core::ffi::c_void));
        return (0 as i32);
    } // label: out
    kfree(((resp) as *const core::ffi::c_void));
    kfree(((req) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 4417
#[unsafe(no_mangle)]
pub unsafe extern "C" fn coex_antenna_switch_to_mdm_send_sync_msg(mut plat_priv: *mut cnss_plat_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut req: *mut coex_antenna_switch_to_mdm_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut coex_antenna_switch_to_mdm_req_msg_v01);
    let mut resp: *mut coex_antenna_switch_to_mdm_resp_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut coex_antenna_switch_to_mdm_resp_msg_v01);
    let mut txn: qmi_txn = core::mem::zeroed::<qmi_txn>();
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        if (!(!(plat_priv).is_null())) {
            return ((19 as i32)).wrapping_neg();
        }
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"coex_antenna_switch_to_mdm_send_sync_msg\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Sending coex antenna switch_to_mdm\n\0".as_ptr()) as *mut u8));
        req = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((8u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((8u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut coex_antenna_switch_to_mdm_req_msg_v01);
        if (!(!(req).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        resp = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut coex_antenna_switch_to_mdm_resp_msg_v01);
        if (!(!(resp).is_null())) {
            kfree(((req) as *const core::ffi::c_void));
            return ((12 as i32)).wrapping_neg();
        }
        (*(req)).antenna = (*(plat_priv)).antenna;
        ret = qmi_txn_init((((&raw mut (*(plat_priv)).coex_qmi)) as *mut qmi_handle), (((&raw mut (txn))) as *mut qmi_txn), (((((&raw mut (coex_antenna_switch_to_mdm_resp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((resp) as *mut core::ffi::c_void));
        if ((ret) < ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"coex_antenna_switch_to_mdm_send_sync_msg\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Fail to init txn for coex antenna switch_to_mdm resp %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        }
        ret = ((qmi_send_request((((&raw mut (*(plat_priv)).coex_qmi)) as *mut qmi_handle), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sockaddr_qrtr), (((&raw mut (txn))) as *mut qmi_txn), (66 as i32), (((11 as i32)) as u64), (((((&raw mut (coex_antenna_switch_to_mdm_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((req) as *const core::ffi::c_void))) as i32);
        if ((ret) < ((0 as i32))) {
            qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"coex_antenna_switch_to_mdm_send_sync_msg\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Fail to send coex antenna switch_to_mdm req %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        }
        ret = qmi_txn_wait((((&raw mut (txn))) as *mut qmi_txn), msecs_to_jiffies(((*(plat_priv)).ctrl_params).qmi_timeout));
        if ((ret) < ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"coex_antenna_switch_to_mdm_send_sync_msg\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Coex antenna switch_to_mdm resp wait failed with ret %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        } else {
            if ((((((*(resp)).resp).result) as i32)) != ((0 as i32))) {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"coex_antenna_switch_to_mdm_send_sync_msg\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Coex antenna switch_to_mdm request rejected, result:%d error:%d\n\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32));
                ret = (((((*(resp)).resp).result) as i32)).wrapping_neg();
                break '__lbl_out;
            }
        }
        kfree(((resp) as *const core::ffi::c_void));
        kfree(((req) as *const core::ffi::c_void));
        return (0 as i32);
    } // label: out
    kfree(((resp) as *const core::ffi::c_void));
    kfree(((req) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 4490
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_wlfw_xo_trim_result_send_sync(mut plat_priv: *mut cnss_plat_data, mut result: i32) -> i32 {
    let mut r#type: i32 = (if (result) != 0 { (2 as i32) } else { (1 as i32) });
    return cnss_wlfw_misc_req_send_sync(plat_priv, r#type);
}

// source line 4500
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_send_subsys_restart_level_msg(mut plat_priv: *mut cnss_plat_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut req: wlfw_subsys_restart_level_req_msg_v01 = core::mem::zeroed::<wlfw_subsys_restart_level_req_msg_v01>();
    let mut resp: wlfw_subsys_restart_level_resp_msg_v01 = core::mem::zeroed::<wlfw_subsys_restart_level_resp_msg_v01>();
    let mut pcss_enabled: u8 = 0 as u8;
    if (!(!(plat_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_send_subsys_restart_level_msg\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Can't send pcss cmd before fw ready\n\0".as_ptr()) as *mut u8));
        return (0 as i32);
    }
    pcss_enabled = (*(plat_priv)).recovery_pcss_enabled;
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_send_subsys_restart_level_msg\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Sending pcss recovery status: %d\n\0".as_ptr()) as *mut u8), ((pcss_enabled) as i32));
    (req).restart_level_type_valid = (((1 as i32)) as u8);
    (req).restart_level_type = pcss_enabled;
    ret = qmi_send_wait((((&raw mut (*(plat_priv)).qmi_wlfw)) as *mut qmi_handle), (((((&raw mut (req))) as *mut wlfw_subsys_restart_level_req_msg_v01)) as *mut core::ffi::c_void), (((((&raw mut (resp))) as *mut wlfw_subsys_restart_level_resp_msg_v01)) as *mut core::ffi::c_void), (((&raw mut (wlfw_subsys_restart_level_req_msg_v01_ei))) as *mut qmi_elem_info), (((&raw mut (wlfw_subsys_restart_level_resp_msg_v01_ei))) as *mut qmi_elem_info), (85 as i32), (((4 as i32)) as u64), msecs_to_jiffies(((*(plat_priv)).ctrl_params).qmi_timeout));
    if ((ret) < ((0 as i32))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_send_subsys_restart_level_msg\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"pcss recovery setting failed with ret %d\n\0".as_ptr()) as *mut u8), ret);
    }
    return ret;
}

// source line 4533
unsafe extern "C" fn coex_new_server(mut qmi: *mut qmi_handle, mut service: *mut qmi_service) -> i32 {
    let mut plat_priv: *mut cnss_plat_data = { {
}
(((((((qmi) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((6616 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cnss_plat_data) };
    let mut sq: sockaddr_qrtr = { let mut __init: sockaddr_qrtr = core::mem::zeroed();
__init.sq_family = (0 as u16);
__init };
    let mut ret: i32 = (0 as i32);
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"coex_new_server\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"COEX server arrive: node %u port %u\n\0".as_ptr()) as *mut u8), (*(service)).node, (*(service)).port);
    (sq).sq_family = (((42 as i32)) as u16);
    (sq).sq_node = (*(service)).node;
    (sq).sq_port = (*(service)).port;
    ret = cnss_kernel_connect((*(qmi)).sock, (((&raw mut (sq))) as *mut sockaddr_qrtr), (((12u64)) as i32), (0 as i32));
    if ((ret) < ((0 as i32))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"coex_new_server\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Fail to connect to remote service port\n\0".as_ptr()) as *mut u8));
        return ret;
    }
    set_bit((((13 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"coex_new_server\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"COEX Server Connected: 0x%lx\n\0".as_ptr()) as *mut u8), (*(plat_priv)).driver_state);
    return (0 as i32);
}

// source line 4559
unsafe extern "C" fn coex_del_server(mut qmi: *mut qmi_handle, mut service: *mut qmi_service) {
    let mut plat_priv: *mut cnss_plat_data = { {
}
(((((((qmi) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((6616 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cnss_plat_data) };
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"coex_del_server\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"COEX server exit\n\0".as_ptr()) as *mut u8));
    clear_bit((((13 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
}

// source line 4575
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_register_coex_service(mut plat_priv: *mut cnss_plat_data) -> i32 {
    let mut ret: i32 = qmi_handle_init((((&raw mut (*(plat_priv)).coex_qmi)) as *mut qmi_handle), (((8204 as i32)) as u64), (((((&raw mut (coex_qmi_ops))) as *mut qmi_ops)) as *const qmi_ops), (core::ptr::null_mut::<core::ffi::c_void>() as *const qmi_msg_handler));
    if ((ret) < ((0 as i32))) {
        return ret;
    }
    ret = qmi_add_lookup((((&raw mut (*(plat_priv)).coex_qmi)) as *mut qmi_handle), (((34 as i32)) as u32), (((1 as i32)) as u32), (0 as u32));
    return ret;
}

// source line 4589
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_unregister_coex_service(mut plat_priv: *mut cnss_plat_data) {
    qmi_handle_release((((&raw mut (*(plat_priv)).coex_qmi)) as *mut qmi_handle));
}

// source line 4595
unsafe extern "C" fn ims_subscribe_for_indication_send_async(mut plat_priv: *mut cnss_plat_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut req: *mut ims_private_service_subscribe_for_indications_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ims_private_service_subscribe_for_indications_req_msg_v01);
    let mut txn: *mut qmi_txn = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qmi_txn);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        if (!(!(plat_priv).is_null())) {
            return ((19 as i32)).wrapping_neg();
        }
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"ims_subscribe_for_indication_send_async\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Sending ASYNC ims subscribe for indication\n\0".as_ptr()) as *mut u8));
        req = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ims_private_service_subscribe_for_indications_req_msg_v01);
        if (!(!(req).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        (*(req)).wfc_call_status_valid = (((1 as i32)) as u8);
        (*(req)).wfc_call_status = (((1 as i32)) as u8);
        txn = (((&raw mut (*(plat_priv)).txn)) as *mut qmi_txn);
        ret = qmi_txn_init((((&raw mut (*(plat_priv)).ims_qmi)) as *mut qmi_handle), txn, (core::ptr::null_mut::<core::ffi::c_void>() as *const qmi_elem_info), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        if ((ret) < ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"ims_subscribe_for_indication_send_async\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Fail to init txn for ims subscribe for indication resp %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        }
        ret = ((qmi_send_request((((&raw mut (*(plat_priv)).ims_qmi)) as *mut qmi_handle), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sockaddr_qrtr), txn, (62 as i32), (((8 as i32)) as u64), (((((&raw mut (ims_private_service_subscribe_ind_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((req) as *const core::ffi::c_void))) as i32);
        if ((ret) < ((0 as i32))) {
            qmi_txn_cancel(txn);
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"ims_subscribe_for_indication_send_async\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Fail to send ims subscribe for indication req %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        }
        kfree(((req) as *const core::ffi::c_void));
        return (0 as i32);
    } // label: out
    kfree(((req) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 4641
unsafe extern "C" fn ims_subscribe_for_indication_resp_cb(mut qmi: *mut qmi_handle, mut sq: *mut sockaddr_qrtr, mut txn: *mut qmi_txn, mut data: *const core::ffi::c_void) {
    let mut resp: *const ims_private_service_subscribe_for_indications_rsp_msg_v01 = ((data) as *const ims_private_service_subscribe_for_indications_rsp_msg_v01);
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"ims_subscribe_for_indication_resp_cb\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Received IMS subscribe indication response\n\0".as_ptr()) as *mut u8));
    if (!(!(txn).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"ims_subscribe_for_indication_resp_cb\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"spurious response\n\0".as_ptr()) as *mut u8));
        return;
    }
    if ((((((*(resp)).resp).result) as i32)) != ((0 as i32))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"ims_subscribe_for_indication_resp_cb\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"IMS subscribe for indication request rejected, result:%d error:%d\n\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32));
        (*(txn)).result = (((((*(resp)).resp).result) as i32)).wrapping_neg();
    }
}

// source line 4664
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_process_wfc_call_ind_event(mut plat_priv: *mut cnss_plat_data, mut data: *mut core::ffi::c_void) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut ind_msg: *mut ims_private_service_wfc_call_status_ind_msg_v01 = ((data) as *mut ims_private_service_wfc_call_status_ind_msg_v01);
    ret = cnss_wlfw_wfc_call_status_send_sync(plat_priv, ((ind_msg) as *const ims_private_service_wfc_call_status_ind_msg_v01));
    kfree(((data) as *const core::ffi::c_void));
    return ret;
}

// source line 4676
unsafe extern "C" fn cnss_ims_process_wfc_call_ind_cb(mut ims_qmi: *mut qmi_handle, mut sq: *mut sockaddr_qrtr, mut txn: *mut qmi_txn, mut data: *const core::ffi::c_void) {
    let mut plat_priv: *mut cnss_plat_data = { {
}
(((((((ims_qmi) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((6880 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cnss_plat_data) };
    let mut ind_msg: *const ims_private_service_wfc_call_status_ind_msg_v01 = ((data) as *const ims_private_service_wfc_call_status_ind_msg_v01);
    let mut event_data: *mut ims_private_service_wfc_call_status_ind_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ims_private_service_wfc_call_status_ind_msg_v01);
    if (!(!(txn).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_ims_process_wfc_call_ind_cb\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"IMS->CNSS: WFC_CALL_IND: Spurious indication\n\0".as_ptr()) as *mut u8));
        return;
    }
    if (!(!(ind_msg).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_ims_process_wfc_call_ind_cb\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"IMS->CNSS: WFC_CALL_IND: Invalid indication\n\0".as_ptr()) as *mut u8));
        return;
    }
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_ims_process_wfc_call_ind_cb\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"IMS->CNSS: WFC_CALL_IND: %x, %x %x, %x %x, %x %llx, %x %x, %x %x\n\0".as_ptr()) as *mut u8), (((*(ind_msg)).wfc_call_active) as i32), (((*(ind_msg)).all_wfc_calls_held_valid) as i32), (((*(ind_msg)).all_wfc_calls_held) as i32), (((*(ind_msg)).is_wfc_emergency_valid) as i32), (((*(ind_msg)).is_wfc_emergency) as i32), (((*(ind_msg)).twt_ims_start_valid) as i32), (*(ind_msg)).twt_ims_start, (((*(ind_msg)).twt_ims_int_valid) as i32), (((*(ind_msg)).twt_ims_int) as i32), (((*(ind_msg)).media_quality_valid) as i32), (*(ind_msg)).media_quality);
    event_data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = kmemdup_noprof(((ind_msg) as *const core::ffi::c_void), (32u64), (3264 as u32));
    {
    }
} else {
    _res = kmemdup_noprof(((ind_msg) as *const core::ffi::c_void), (32u64), (3264 as u32));
}
_res } }) as *mut ims_private_service_wfc_call_status_ind_msg_v01);
    if (!(!(event_data).is_null())) {
        return;
    }
    cnss_driver_event_post(plat_priv, (((15 as i32)) as u32), (0 as u32), ((event_data) as *mut core::ffi::c_void));
}

// source line 4732
unsafe extern "C" fn ims_new_server(mut qmi: *mut qmi_handle, mut service: *mut qmi_service) -> i32 {
    let mut plat_priv: *mut cnss_plat_data = { {
}
(((((((qmi) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((6880 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cnss_plat_data) };
    let mut sq: sockaddr_qrtr = { let mut __init: sockaddr_qrtr = core::mem::zeroed();
__init.sq_family = (0 as u16);
__init };
    let mut ret: i32 = (0 as i32);
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"ims_new_server\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"IMS server arrive: node %u port %u\n\0".as_ptr()) as *mut u8), (*(service)).node, (*(service)).port);
    (sq).sq_family = (((42 as i32)) as u16);
    (sq).sq_node = (*(service)).node;
    (sq).sq_port = (*(service)).port;
    ret = cnss_kernel_connect((*(qmi)).sock, (((&raw mut (sq))) as *mut sockaddr_qrtr), (((12u64)) as i32), (0 as i32));
    if ((ret) < ((0 as i32))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"ims_new_server\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Fail to connect to remote service port\n\0".as_ptr()) as *mut u8));
        return ret;
    }
    set_bit((((14 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"ims_new_server\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"IMS Server Connected: 0x%lx\n\0".as_ptr()) as *mut u8), (*(plat_priv)).driver_state);
    ret = ims_subscribe_for_indication_send_async(plat_priv);
    return ret;
}

// source line 4760
unsafe extern "C" fn ims_del_server(mut qmi: *mut qmi_handle, mut service: *mut qmi_service) {
    let mut plat_priv: *mut cnss_plat_data = { {
}
(((((((qmi) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((6880 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cnss_plat_data) };
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"ims_del_server\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"IMS server exit\n\0".as_ptr()) as *mut u8));
    clear_bit((((14 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
}

// source line 4776
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_register_ims_service(mut plat_priv: *mut cnss_plat_data) -> i32 {
    let mut ret: i32 = qmi_handle_init((((&raw mut (*(plat_priv)).ims_qmi)) as *mut qmi_handle), (((8192 as i32)) as u64), (((((&raw mut (ims_qmi_ops))) as *mut qmi_ops)) as *const qmi_ops), (((((&raw mut (qmi_ims_msg_handlers))) as *mut qmi_msg_handler)) as *const qmi_msg_handler));
    if ((ret) < ((0 as i32))) {
        return ret;
    }
    ret = qmi_add_lookup((((&raw mut (*(plat_priv)).ims_qmi)) as *mut qmi_handle), (((77 as i32)) as u32), (((1 as i32)) as u32), (0 as u32));
    return ret;
}

// source line 4790
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_unregister_ims_service(mut plat_priv: *mut cnss_plat_data) {
    qmi_handle_release((((&raw mut (*(plat_priv)).ims_qmi)) as *mut qmi_handle));
}

