// ===========================================================================
// LAYER 1: Module Core Logic — wda_qmi
// Source: qcom/opensource/datarmnet/core/wda_qmi.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_rmnet_core_t11_trace_wda_client_state_down"]
    fn trace_wda_client_state_down(from_cb: i32);
    #[link_name = "__kabi_wrap_rmnet_core_t11_trace_wda_client_state_up"]
    fn trace_wda_client_state_up(instance: u32, ep_type: u32, iface: u32);
    #[link_name = "__kabi_wrap_rmnet_core_t11_trace_wda_set_powersave_mode"]
    fn trace_wda_set_powersave_mode(enable: i32);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut wda_set_powersave_config_req_msg_v01_ei: [qmi_elem_info; 4] = unsafe { { let mut __init: [qmi_elem_info; 4] = core::mem::zeroed();
__init[0].data_type = (((9 as i32)) as u32);
__init[0].elem_len = (((1 as i32)) as u32);
__init[0].elem_size = (((8u64)) as u32);
__init[0].array_type = (0 as u32);
__init[0].tlv_type = (((1 as i32)) as u8);
__init[0].offset = (0 as u32);
__init[0].ei_array = (((((&raw mut (data_ep_id_type_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info);
__init[1].data_type = (((1 as i32)) as u32);
__init[1].elem_len = (((1 as i32)) as u32);
__init[1].elem_size = (((1u64)) as u32);
__init[1].array_type = (0 as u32);
__init[1].tlv_type = (((16 as i32)) as u8);
__init[1].offset = (((8 as u64)) as u32);
__init[1].ei_array = (core::ptr::null_mut::<core::ffi::c_void>() as *const qmi_elem_info);
__init[2].data_type = (((8 as i32)) as u32);
__init[2].elem_len = (((1 as i32)) as u32);
__init[2].elem_size = (((4u64)) as u32);
__init[2].array_type = (0 as u32);
__init[2].tlv_type = (((16 as i32)) as u8);
__init[2].offset = (((12 as u64)) as u32);
__init[2].ei_array = (core::ptr::null_mut::<core::ffi::c_void>() as *const qmi_elem_info);
__init[3].data_type = (0 as u32);
__init[3].array_type = (0 as u32);
__init[3].tlv_type = (0 as u8);
__init } };
    pub static mut wda_set_powersave_config_resp_msg_v01_ei: [qmi_elem_info; 4] = unsafe { { let mut __init: [qmi_elem_info; 4] = core::mem::zeroed();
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
__init[2].data_type = (((8 as i32)) as u32);
__init[2].elem_len = (((1 as i32)) as u32);
__init[2].elem_size = (((4u64)) as u32);
__init[2].array_type = (0 as u32);
__init[2].tlv_type = (((16 as i32)) as u8);
__init[2].offset = (((8 as u64)) as u32);
__init[2].ei_array = (core::ptr::null_mut::<core::ffi::c_void>() as *const qmi_elem_info);
__init[3].data_type = (0 as u32);
__init[3].array_type = (0 as u32);
__init[3].tlv_type = (0 as u8);
__init } };
    pub static mut wda_set_powersave_mode_req_msg_v01_ei: [qmi_elem_info; 9] = unsafe { { let mut __init: [qmi_elem_info; 9] = core::mem::zeroed();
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
__init[2].data_type = (((3 as i32)) as u32);
__init[2].elem_len = (((1 as i32)) as u32);
__init[2].elem_size = (((1u64)) as u32);
__init[2].array_type = (0 as u32);
__init[2].tlv_type = (((16 as i32)) as u8);
__init[2].offset = (((2 as u64)) as u32);
__init[2].ei_array = (core::ptr::null_mut::<core::ffi::c_void>() as *const qmi_elem_info);
__init[3].data_type = (((1 as i32)) as u32);
__init[3].elem_len = (((1 as i32)) as u32);
__init[3].elem_size = (((1u64)) as u32);
__init[3].array_type = (0 as u32);
__init[3].tlv_type = (((17 as i32)) as u8);
__init[3].offset = (((3 as u64)) as u32);
__init[3].ei_array = (core::ptr::null_mut::<core::ffi::c_void>() as *const qmi_elem_info);
__init[4].data_type = (((2 as i32)) as u32);
__init[4].elem_len = (((1 as i32)) as u32);
__init[4].elem_size = (((1u64)) as u32);
__init[4].array_type = (0 as u32);
__init[4].tlv_type = (((17 as i32)) as u8);
__init[4].offset = (((4 as u64)) as u32);
__init[4].ei_array = (core::ptr::null_mut::<core::ffi::c_void>() as *const qmi_elem_info);
__init[5].data_type = (((3 as i32)) as u32);
__init[5].elem_len = (((32 as i32)) as u32);
__init[5].elem_size = (((1u64)) as u32);
__init[5].array_type = (((2 as i32)) as u32);
__init[5].tlv_type = (((17 as i32)) as u8);
__init[5].offset = (((5 as u64)) as u32);
__init[5].ei_array = (core::ptr::null_mut::<core::ffi::c_void>() as *const qmi_elem_info);
__init[6].data_type = (((1 as i32)) as u32);
__init[6].elem_len = (((1 as i32)) as u32);
__init[6].elem_size = (((1u64)) as u32);
__init[6].array_type = (0 as u32);
__init[6].tlv_type = (((18 as i32)) as u8);
__init[6].offset = (((37 as u64)) as u32);
__init[6].ei_array = (core::ptr::null_mut::<core::ffi::c_void>() as *const qmi_elem_info);
__init[7].data_type = (((3 as i32)) as u32);
__init[7].elem_len = (((1 as i32)) as u32);
__init[7].elem_size = (((1u64)) as u32);
__init[7].array_type = (0 as u32);
__init[7].tlv_type = (((18 as i32)) as u8);
__init[7].offset = (((38 as u64)) as u32);
__init[7].ei_array = (core::ptr::null_mut::<core::ffi::c_void>() as *const qmi_elem_info);
__init[8].data_type = (0 as u32);
__init[8].array_type = (0 as u32);
__init[8].tlv_type = (0 as u8);
__init } };
    pub static mut wda_set_powersave_mode_resp_msg_v01_ei: [qmi_elem_info; 2] = unsafe { { let mut __init: [qmi_elem_info; 2] = core::mem::zeroed();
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
    pub static mut server_ops: qmi_ops = unsafe { { let mut __init: qmi_ops = core::mem::zeroed();
__init.new_server = Some(wda_svc_arrive);
__init.del_server = Some(wda_svc_exit);
__init } };
}
use __globals::wda_set_powersave_config_req_msg_v01_ei;
use __globals::wda_set_powersave_config_resp_msg_v01_ei;
use __globals::wda_set_powersave_mode_req_msg_v01_ei;
use __globals::wda_set_powersave_mode_resp_msg_v01_ei;
use __globals::server_ops;

// source line 291
unsafe extern "C" fn wda_set_powersave_mode_req(mut wda_data: *mut core::ffi::c_void, mut enable: u8, mut num_bearers: u8, mut bearer_id: *mut u8) -> i32 {
    let mut data: *mut wda_qmi_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wda_qmi_data);
    let mut resp: *mut wda_set_powersave_mode_resp_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wda_set_powersave_mode_resp_msg_v01);
    let mut req: *mut wda_set_powersave_mode_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wda_set_powersave_mode_req_msg_v01);
    let mut txn: qmi_txn = core::mem::zeroed::<qmi_txn>();
    let mut ret: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        data = ((wda_data) as *mut wda_qmi_data);
        if (((!(!(data).is_null()))) || ((!(!((*(data)).rmnet_port).is_null())))) {
            return ((22 as i32)).wrapping_neg();
        }
        req = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((39u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((39u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut wda_set_powersave_mode_req_msg_v01);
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
_res__1 } }) as *mut wda_set_powersave_mode_resp_msg_v01);
        if (!(!(resp).is_null())) {
            kfree(((req) as *const core::ffi::c_void));
            return ((12 as i32)).wrapping_neg();
        }
        ret = qmi_txn_init((((&raw mut (*(data)).handle)) as *mut qmi_handle), (((&raw mut (txn))) as *mut qmi_txn), (((((&raw mut (wda_set_powersave_mode_resp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((resp) as *mut core::ffi::c_void));
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013%s() Failed init for response, err: %d\n\0".as_ptr()) as *const u8), ((b"wda_set_powersave_mode_req\0".as_ptr()) as *const u8), ret) };
            break '__lbl_out;
        }
        (*(req)).powersave_control_flag = enable;
        if (((((((((enable) as i32)) != 0) && ((((num_bearers) as i32)) != 0))) && (!(bearer_id).is_null()))) && (((((num_bearers) as i32)) <= ((32 as i32))))) {
            (*(req)).allow_dfc_notify_valid = (((1 as i32)) as u8);
            (*(req)).allow_dfc_notify = (((1 as i32)) as u8);
            (*(req)).allow_bearer_id_list_valid = (((1 as i32)) as u8);
            (*(req)).allow_bearer_id_list_len = num_bearers;
            memcpy((((((&raw mut (*(req)).allow_bearer_id_list)) as *mut u8)) as *mut core::ffi::c_void), ((bearer_id) as *const core::ffi::c_void), ((num_bearers) as u64));
            (*(req)).auto_shut_allow_bearer_valid = (((1 as i32)) as u8);
            (*(req)).auto_shut_allow_bearer = (((1 as i32)) as u8);
        }
        ret = ((qmi_send_request((((&raw mut (*(data)).handle)) as *mut qmi_handle), (((&raw mut (*(data)).ssctl)) as *mut sockaddr_qrtr), (((&raw mut (txn))) as *mut qmi_txn), (46 as i32), (((48 as i32)) as u64), (((((&raw mut (wda_set_powersave_mode_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((req) as *const core::ffi::c_void))) as i32);
        if ((ret) < ((0 as i32))) {
            qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
            { {
}
_printk(((b"\x013%s() Failed sending request, err: %d\n\0".as_ptr()) as *const u8), ((b"wda_set_powersave_mode_req\0".as_ptr()) as *const u8), ret) };
            break '__lbl_out;
        }
        ret = qmi_txn_wait((((&raw mut (txn))) as *mut qmi_txn), msecs_to_jiffies((((1000 as i32)) as u32)));
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013%s() Response waiting failed, err: %d\n\0".as_ptr()) as *const u8), ((b"wda_set_powersave_mode_req\0".as_ptr()) as *const u8), ret) };
        } else {
            if ((((((*(resp)).resp).result) as i32)) != ((0 as i32))) {
                { {
}
_printk(((b"\x013%s() Request rejected, result: %d, err: %d\n\0".as_ptr()) as *const u8), ((b"wda_set_powersave_mode_req\0".as_ptr()) as *const u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32)) };
                ret = (((((*(resp)).resp).result) as i32)).wrapping_neg();
            }
        }
    } // label: out
    kfree(((resp) as *const core::ffi::c_void));
    kfree(((req) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 363
unsafe extern "C" fn wda_set_powersave_config_req(mut wda_handle: *mut qmi_handle, mut dl_marker: i32) -> i32 {
    let mut data: *mut wda_qmi_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wda_qmi_data);
    let mut resp: *mut wda_set_powersave_config_resp_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wda_set_powersave_config_resp_msg_v01);
    let mut req: *mut wda_set_powersave_config_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wda_set_powersave_config_req_msg_v01);
    let mut txn: qmi_txn = core::mem::zeroed::<qmi_txn>();
    let mut ret: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        data = { {
}
(((((((wda_handle) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wda_qmi_data) };
        req = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((16u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((16u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut wda_set_powersave_config_req_msg_v01);
        if (!(!(req).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        resp = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((12u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((12u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut wda_set_powersave_config_resp_msg_v01);
        if (!(!(resp).is_null())) {
            kfree(((req) as *const core::ffi::c_void));
            return ((12 as i32)).wrapping_neg();
        }
        ret = qmi_txn_init(wda_handle, (((&raw mut (txn))) as *mut qmi_txn), (((((&raw mut (wda_set_powersave_config_resp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((resp) as *mut core::ffi::c_void));
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013%s() Failed init for response, err: %d\n\0".as_ptr()) as *const u8), ((b"wda_set_powersave_config_req\0".as_ptr()) as *const u8), ret) };
            break '__lbl_out;
        }
        ((*(req)).ep_id).ep_type = ((((*(data)).svc).ep_type) as i32);
        ((*(req)).ep_id).iface_id = ((*(data)).svc).iface_id;
        (*(req)).req_data_cfg_valid = (((1 as i32)) as u8);
        (*(req)).req_data_cfg = (if (dl_marker) != 0 { (2147483647 as i32) } else { (2 as i32) });
        ret = ((qmi_send_request(wda_handle, (((&raw mut (*(data)).ssctl)) as *mut sockaddr_qrtr), (((&raw mut (txn))) as *mut qmi_txn), (45 as i32), (((18 as i32)) as u64), (((((&raw mut (wda_set_powersave_config_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((req) as *const core::ffi::c_void))) as i32);
        if ((ret) < ((0 as i32))) {
            qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
            { {
}
_printk(((b"\x013%s() Failed sending request, err: %d\n\0".as_ptr()) as *const u8), ((b"wda_set_powersave_config_req\0".as_ptr()) as *const u8), ret) };
            break '__lbl_out;
        }
        ret = qmi_txn_wait((((&raw mut (txn))) as *mut qmi_txn), msecs_to_jiffies((((1000 as i32)) as u32)));
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013%s() Response waiting failed, err: %d\n\0".as_ptr()) as *const u8), ((b"wda_set_powersave_config_req\0".as_ptr()) as *const u8), ret) };
        } else {
            if ((((((*(resp)).resp).result) as i32)) != ((0 as i32))) {
                { {
}
_printk(((b"\x013%s() Request rejected, result: %d, error: %d\n\0".as_ptr()) as *const u8), ((b"wda_set_powersave_config_req\0".as_ptr()) as *const u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32)) };
                ret = (((((*(resp)).resp).result) as i32)).wrapping_neg();
            }
        }
    } // label: out
    kfree(((resp) as *const core::ffi::c_void));
    kfree(((req) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 422
unsafe extern "C" fn wda_svc_config(mut work: *mut work_struct) {
    let mut data: *mut wda_qmi_data = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wda_qmi_data) };
    let mut qmi: *mut qmi_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qmi_info);
    let mut rc: i32 = 0 as i32;
    let mut dl_marker: i32 = (0 as i32);
    '__kf_loop_1: while (!((rtnl_trylock()) != 0)) {
        if (!(((*(data)).restart_state) != 0)) {
            { __might_resched(((b"wda_qmi.c\0".as_ptr()) as *const u8), (431 as i32), (0 as u32));
_cond_resched() };
        } else {
            return;
        }
    }
    dl_marker = rmnet_get_dlmarker_info((*(data)).rmnet_port);
    rtnl_unlock();
    if (((*(data)).restart_state) == ((1 as i32))) {
        return;
    }
    rc = wda_set_powersave_config_req((((&raw mut (*(data)).handle)) as *mut qmi_handle), dl_marker);
    if ((rc) < ((0 as i32))) {
        { {
}
_printk(((b"\x013%s Failed to init service, err[%d]\n\0".as_ptr()) as *const u8), ((b"wda_svc_config\0".as_ptr()) as *const u8), rc) };
        return;
    }
    if (((*(data)).restart_state) == ((1 as i32))) {
        return;
    }
    '__kf_loop_2: while (!((rtnl_trylock()) != 0)) {
        if (!(((*(data)).restart_state) != 0)) {
            { __might_resched(((b"wda_qmi.c\0".as_ptr()) as *const u8), (452 as i32), (0 as u32));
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
    (*(qmi)).wda_pending = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (*(qmi)).wda_client = ((data) as *mut core::ffi::c_void);
    trace_wda_client_state_up(((*(data)).svc).instance, ((*(data)).svc).ep_type, ((*(data)).svc).iface_id);
    rtnl_unlock();
    { {
}
_printk(((b"\x016Connection established with the WDA Service, DL Marker %s\n\0".as_ptr()) as *const u8), (if (dl_marker) != 0 { ((b"enabled\0".as_ptr()) as *mut u8) } else { ((b"disabled\0".as_ptr()) as *mut u8) })) };
}

// source line 475
unsafe extern "C" fn wda_svc_arrive(mut qmi: *mut qmi_handle, mut svc: *mut qmi_service) -> i32 {
    let mut data: *mut wda_qmi_data = { {
}
(((((((qmi) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wda_qmi_data) };
    ((*(data)).ssctl).sq_family = (((42 as i32)) as u16);
    ((*(data)).ssctl).sq_node = (*(svc)).node;
    ((*(data)).ssctl).sq_port = (*(svc)).port;
    queue_work((*(data)).wda_wq, (((&raw mut (*(data)).svc_arrive)) as *mut work_struct));
    return (0 as i32);
}

// source line 489
unsafe extern "C" fn wda_svc_exit(mut qmi: *mut qmi_handle, mut svc: *mut qmi_service) {
    let mut data: *mut wda_qmi_data = { {
}
(((((((qmi) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wda_qmi_data) };
    if (!(!(data).is_null())) {
        { {
}
_printk(((b"\x016%s() data is null\n\0".as_ptr()) as *const u8), ((b"wda_svc_exit\0".as_ptr()) as *const u8)) };
    }
}

// source line 504
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wda_qmi_client_init(mut port: *mut core::ffi::c_void, mut psvc: *mut svc_info, mut qmi: *mut qmi_info) -> i32 {
    let mut data: *mut wda_qmi_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wda_qmi_data);
    let mut rc: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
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
    _res = _kzalloc_noprof((344u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((344u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut wda_qmi_data);
                if (!(!(data).is_null())) {
                    return ((12 as i32)).wrapping_neg();
                }
                (*(data)).wda_wq = { { let mut _res__1: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = alloc_workqueue_noprof(((b"%s\0".as_ptr()) as *const u8), (((393226 as i32)) as u32), (1 as i32), ((b"wda_wq\0".as_ptr()) as *mut u8));
    {
    }
} else {
    _res__1 = alloc_workqueue_noprof(((b"%s\0".as_ptr()) as *const u8), (((393226 as i32)) as u32), (1 as i32), ((b"wda_wq\0".as_ptr()) as *mut u8));
}
_res__1 } };
                if (!(!((*(data)).wda_wq).is_null())) {
                    { {
}
_printk(((b"\x013%s Could not create workqueue\n\0".as_ptr()) as *const u8), ((b"wda_qmi_client_init\0".as_ptr()) as *const u8)) };
                    break '__lbl_err0;
                }
                (*(data)).rmnet_port = port;
                (*(data)).restart_state = (0 as i32);
                memcpy((((((&raw mut (*(data)).svc)) as *mut svc_info)) as *mut core::ffi::c_void), ((psvc) as *const core::ffi::c_void), (12u64));
                {
                    {
                        __init_work((((&raw mut (*(data)).svc_arrive)) as *mut work_struct), (0 as i32));
                        (*((((&raw mut (*(data)).svc_arrive)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                        INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(data)).svc_arrive)) as *mut work_struct))).entry)) as *mut list_head));
                        (*((((&raw mut (*(data)).svc_arrive)) as *mut work_struct))).func = Some(wda_svc_config);
                    }
                }
                rc = qmi_handle_init((((&raw mut (*(data)).handle)) as *mut qmi_handle), (((14 as i32)) as u64), (((((&raw mut (server_ops))) as *mut qmi_ops)) as *const qmi_ops), (core::ptr::null_mut::<core::ffi::c_void>() as *const qmi_msg_handler));
                if ((rc) < ((0 as i32))) {
                    { {
}
_printk(((b"\x013%s: Failed qmi_handle_init, err: %d\n\0".as_ptr()) as *const u8), ((b"wda_qmi_client_init\0".as_ptr()) as *const u8), rc) };
                    break '__lbl_err1;
                }
                rc = qmi_add_lookup((((&raw mut (*(data)).handle)) as *mut qmi_handle), (((26 as i32)) as u32), (((1 as i32)) as u32), (*(psvc)).instance);
                if ((rc) < ((0 as i32))) {
                    { {
}
_printk(((b"\x013%s(): Failed qmi_add_lookup, err: %d\n\0".as_ptr()) as *const u8), ((b"wda_qmi_client_init\0".as_ptr()) as *const u8), rc) };
                    break '__lbl_err2;
                }
                (*(qmi)).wda_pending = ((data) as *mut core::ffi::c_void);
                return (0 as i32);
            } // label: err2
            qmi_handle_release((((&raw mut (*(data)).handle)) as *mut qmi_handle));
        } // label: err1
        destroy_workqueue((*(data)).wda_wq);
    } // label: err0
    kfree(((data) as *const core::ffi::c_void));
    return rc;
    0 as i32
}

// source line 554
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wda_qmi_client_exit(mut wda_data: *mut core::ffi::c_void) {
    let mut data: *mut wda_qmi_data = ((wda_data) as *mut wda_qmi_data);
    if (!(!(data).is_null())) {
        { {
}
_printk(((b"\x016%s() data is null\n\0".as_ptr()) as *const u8), ((b"wda_qmi_client_exit\0".as_ptr()) as *const u8)) };
        return;
    }
    (*(data)).restart_state = (1 as i32);
    trace_wda_client_state_down((0 as i32));
    destroy_workqueue((*(data)).wda_wq);
    kfree(((data) as *const core::ffi::c_void));
}

// source line 569
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wda_set_powersave_mode(mut wda_data: *mut core::ffi::c_void, mut enable: u8, mut num_bearers: u8, mut bearer_id: *mut u8) -> i32 {
    trace_wda_set_powersave_mode(((enable) as i32));
    return wda_set_powersave_mode_req(wda_data, enable, num_bearers, bearer_id);
}

// source line 577
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wda_qmi_client_release(mut wda_data: *mut core::ffi::c_void) {
    if (!(!(wda_data).is_null())) {
        return;
    }
    qmi_handle_release((((&raw mut (*(((wda_data) as *mut wda_qmi_data))).handle)) as *mut qmi_handle));
}

