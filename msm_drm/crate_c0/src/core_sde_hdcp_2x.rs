// ===========================================================================
// LAYER 1: Module Core Logic — sde_hdcp_2x
// Source: qcom/opensource/display-drivers/msm/sde_hdcp_2x.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_msm_drm_c0_t3_init_completion"]
    fn init_completion(x: *mut completion);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static hdcp_msg_lookup: [sde_hdcp_2x_msg_data; 19] = unsafe { { let mut __init: [sde_hdcp_2x_msg_data; 19] = core::mem::zeroed();
__init[2].num_messages = (((2 as i32)) as u32);
__init[2].messages[0].name = ((b"rtx\0".as_ptr()) as *mut u8);
__init[2].messages[0].offset = (((430080 as i32)) as u32);
__init[2].messages[0].length = (((8 as i32)) as u32);
__init[2].messages[1].name = ((b"TxCaps\0".as_ptr()) as *mut u8);
__init[2].messages[1].offset = (((430088 as i32)) as u32);
__init[2].messages[1].length = (((3 as i32)) as u32);
__init[2].rx_status = (0 as u8);
__init[2].transaction_timeout = (0 as u32);
__init[3].num_messages = (((3 as i32)) as u32);
__init[3].messages[0].name = ((b"cert-rx\0".as_ptr()) as *mut u8);
__init[3].messages[0].offset = (((430091 as i32)) as u32);
__init[3].messages[0].length = (((522 as i32)) as u32);
__init[3].messages[1].name = ((b"rrx\0".as_ptr()) as *mut u8);
__init[3].messages[1].offset = (((430613 as i32)) as u32);
__init[3].messages[1].length = (((8 as i32)) as u32);
__init[3].messages[2].name = ((b"RxCaps\0".as_ptr()) as *mut u8);
__init[3].messages[2].offset = (((430621 as i32)) as u32);
__init[3].messages[2].length = (((3 as i32)) as u32);
__init[3].rx_status = (0 as u8);
__init[3].transaction_timeout = (((110 as i32)) as u32);
__init[4].num_messages = (((1 as i32)) as u32);
__init[4].messages[0].name = ((b"Ekpub_km\0".as_ptr()) as *mut u8);
__init[4].messages[0].offset = (((430624 as i32)) as u32);
__init[4].messages[0].length = (((128 as i32)) as u32);
__init[4].rx_status = (0 as u8);
__init[4].transaction_timeout = (0 as u32);
__init[5].num_messages = (((2 as i32)) as u32);
__init[5].messages[0].name = ((b"Ekh_km\0".as_ptr()) as *mut u8);
__init[5].messages[0].offset = (((430752 as i32)) as u32);
__init[5].messages[0].length = (((16 as i32)) as u32);
__init[5].messages[1].name = ((b"m\0".as_ptr()) as *mut u8);
__init[5].messages[1].offset = (((430768 as i32)) as u32);
__init[5].messages[1].length = (((16 as i32)) as u32);
__init[5].rx_status = (0 as u8);
__init[5].transaction_timeout = (0 as u32);
__init[7].num_messages = (((1 as i32)) as u32);
__init[7].messages[0].name = ((b"H'\0".as_ptr()) as *mut u8);
__init[7].messages[0].offset = (((430784 as i32)) as u32);
__init[7].messages[0].length = (((32 as i32)) as u32);
__init[7].rx_status = (((2 as i32)) as u8);
__init[7].transaction_timeout = (((7 as i32)) as u32);
__init[8].num_messages = (((1 as i32)) as u32);
__init[8].messages[0].name = ((b"Ekh_km\0".as_ptr()) as *mut u8);
__init[8].messages[0].offset = (((430816 as i32)) as u32);
__init[8].messages[0].length = (((16 as i32)) as u32);
__init[8].rx_status = (((4 as i32)) as u8);
__init[8].transaction_timeout = (((5 as i32)) as u32);
__init[9].num_messages = (((1 as i32)) as u32);
__init[9].messages[0].name = ((b"rn\0".as_ptr()) as *mut u8);
__init[9].messages[0].offset = (((430832 as i32)) as u32);
__init[9].messages[0].length = (((8 as i32)) as u32);
__init[9].rx_status = (0 as u8);
__init[9].transaction_timeout = (0 as u32);
__init[10].num_messages = (((1 as i32)) as u32);
__init[10].messages[0].name = ((b"L'\0".as_ptr()) as *mut u8);
__init[10].messages[0].offset = (((430840 as i32)) as u32);
__init[10].messages[0].length = (((32 as i32)) as u32);
__init[10].rx_status = (0 as u8);
__init[10].transaction_timeout = (0 as u32);
__init[11].num_messages = (((2 as i32)) as u32);
__init[11].messages[0].name = ((b"Edkey_ks\0".as_ptr()) as *mut u8);
__init[11].messages[0].offset = (((430872 as i32)) as u32);
__init[11].messages[0].length = (((16 as i32)) as u32);
__init[11].messages[1].name = ((b"riv\0".as_ptr()) as *mut u8);
__init[11].messages[1].offset = (((430888 as i32)) as u32);
__init[11].messages[1].length = (((8 as i32)) as u32);
__init[11].rx_status = (0 as u8);
__init[11].transaction_timeout = (0 as u32);
__init[18].num_messages = (((1 as i32)) as u32);
__init[18].messages[0].name = ((b"type\0".as_ptr()) as *mut u8);
__init[18].messages[0].offset = (((431252 as i32)) as u32);
__init[18].messages[0].length = (((1 as i32)) as u32);
__init[18].rx_status = (0 as u8);
__init[18].transaction_timeout = (0 as u32);
__init[12].num_messages = (((4 as i32)) as u32);
__init[12].messages[0].name = ((b"RxInfo\0".as_ptr()) as *mut u8);
__init[12].messages[0].offset = (((430896 as i32)) as u32);
__init[12].messages[0].length = (((2 as i32)) as u32);
__init[12].messages[1].name = ((b"seq_num_V\0".as_ptr()) as *mut u8);
__init[12].messages[1].offset = (((430898 as i32)) as u32);
__init[12].messages[1].length = (((3 as i32)) as u32);
__init[12].messages[2].name = ((b"V'\0".as_ptr()) as *mut u8);
__init[12].messages[2].offset = (((430901 as i32)) as u32);
__init[12].messages[2].length = (((16 as i32)) as u32);
__init[12].messages[3].name = ((b"ridlist\0".as_ptr()) as *mut u8);
__init[12].messages[3].offset = (((430917 as i32)) as u32);
__init[12].messages[3].length = (((155 as i32)) as u32);
__init[12].rx_status = (((1 as i32)) as u8);
__init[12].transaction_timeout = (0 as u32);
__init[15].num_messages = (((1 as i32)) as u32);
__init[15].messages[0].name = ((b"V\0".as_ptr()) as *mut u8);
__init[15].messages[0].offset = (((431072 as i32)) as u32);
__init[15].messages[0].length = (((16 as i32)) as u32);
__init[15].rx_status = (0 as u8);
__init[15].transaction_timeout = (0 as u32);
__init[16].num_messages = (((3 as i32)) as u32);
__init[16].messages[0].name = ((b"seq_num_M\0".as_ptr()) as *mut u8);
__init[16].messages[0].offset = (((431088 as i32)) as u32);
__init[16].messages[0].length = (((3 as i32)) as u32);
__init[16].messages[1].name = ((b"k\0".as_ptr()) as *mut u8);
__init[16].messages[1].offset = (((431091 as i32)) as u32);
__init[16].messages[1].length = (((2 as i32)) as u32);
__init[16].messages[2].name = ((b"streamID_Type\0".as_ptr()) as *mut u8);
__init[16].messages[2].offset = (((431093 as i32)) as u32);
__init[16].messages[2].length = (((126 as i32)) as u32);
__init[16].rx_status = (0 as u8);
__init[16].transaction_timeout = (0 as u32);
__init[17].num_messages = (((1 as i32)) as u32);
__init[17].messages[0].name = ((b"M'\0".as_ptr()) as *mut u8);
__init[17].messages[0].offset = (((431219 as i32)) as u32);
__init[17].messages[0].length = (((32 as i32)) as u32);
__init[17].rx_status = (0 as u8);
__init[17].transaction_timeout = (((7 as i32)) as u32);
__init } };
}
use __globals::hdcp_msg_lookup;

// source line 81
unsafe extern "C" fn sde_hdcp_2x_message_name(mut msg_id: i32) -> *const u8 {
    match ((msg_id) as i128) {
        0 => '__kf_sw_1: {
            return ((b"INVALID_MESSAGE\0".as_ptr()) as *const u8);
        },
        2 => '__kf_sw_1: {
            return ((b"AKE_INIT\0".as_ptr()) as *const u8);
        },
        3 => '__kf_sw_1: {
            return ((b"AKE_SEND_CERT\0".as_ptr()) as *const u8);
        },
        4 => '__kf_sw_1: {
            return ((b"AKE_NO_STORED_KM\0".as_ptr()) as *const u8);
        },
        5 => '__kf_sw_1: {
            return ((b"AKE_STORED_KM\0".as_ptr()) as *const u8);
        },
        7 => '__kf_sw_1: {
            return ((b"AKE_SEND_H_PRIME\0".as_ptr()) as *const u8);
        },
        8 => '__kf_sw_1: {
            return ((b"AKE_SEND_PAIRING_INFO\0".as_ptr()) as *const u8);
        },
        9 => '__kf_sw_1: {
            return ((b"LC_INIT\0".as_ptr()) as *const u8);
        },
        10 => '__kf_sw_1: {
            return ((b"LC_SEND_L_PRIME\0".as_ptr()) as *const u8);
        },
        11 => '__kf_sw_1: {
            return ((b"SKE_SEND_EKS\0".as_ptr()) as *const u8);
        },
        12 => '__kf_sw_1: {
            return ((b"REP_SEND_RECV_ID_LIST\0".as_ptr()) as *const u8);
        },
        16 => '__kf_sw_1: {
            return ((b"REP_STREAM_MANAGE\0".as_ptr()) as *const u8);
        },
        17 => '__kf_sw_1: {
            return ((b"REP_STREAM_READY\0".as_ptr()) as *const u8);
        },
        18 => '__kf_sw_1: {
            return ((b"SKE_SEND_TYPE_ID\0".as_ptr()) as *const u8);
        },
        15 => '__kf_sw_1: {
            return ((b"REP_SEND_ACK\0".as_ptr()) as *const u8);
        },
        _ => '__kf_sw_1: {
            return ((b"UNKNOWN\0".as_ptr()) as *const u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *const u8)
}

// source line 153
unsafe extern "C" fn sde_hdcp_2x_get_next_message(mut hdcp: *mut sde_hdcp_2x_ctrl, mut data: *mut hdcp_transport_wakeup_data) -> i32 {
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_hdcp_2x_get_next_message\0".as_ptr()) as *const u8), (156 as i32), (8 as i32), (4369 as i32), (*(hdcp)).last_msg, (3235823343 as u32));
    let __kf_sw_s_1: usize = match (((*(hdcp)).last_msg) as i128) {
        0 => 0,
        2 => 1,
        3 => 2,
        5 => 3,
        4 => 4,
        7 => 5,
        8 => 6,
        9 => 7,
        10 => 8,
        11 => 9,
        18 => 10,
        17 => 11,
        15 => 12,
        12 => 13,
        16 => 14,
        _ => 15,
    };
    '__kf_sw_1: {
        if __kf_sw_s_1 <= 0 {
            return (2 as i32);
        }
        if __kf_sw_s_1 <= 1 {
            return (3 as i32);
        }
        if __kf_sw_s_1 <= 2 {
            if (*(hdcp)).no_stored_km {
                return (4 as i32);
            } else {
                return (5 as i32);
            }
        }
        if __kf_sw_s_1 <= 4 {
            return (7 as i32);
        }
        if __kf_sw_s_1 <= 5 {
            if (*(hdcp)).no_stored_km {
                return (8 as i32);
            } else {
                return (9 as i32);
            }
        }
        if __kf_sw_s_1 <= 6 {
            return (9 as i32);
        }
        if __kf_sw_s_1 <= 7 {
            return (10 as i32);
        }
        if __kf_sw_s_1 <= 8 {
            if (*(hdcp)).resend_lc_init {
                return (9 as i32);
            } else {
                return (11 as i32);
            }
        }
        if __kf_sw_s_1 <= 9 {
            if (!((*(hdcp)).repeater_flag)) {
                return (18 as i32);
            }
        }
        if __kf_sw_s_1 <= 10 {
            if (!((*(hdcp)).repeater_flag)) {
                return (18 as i32);
            }
        }
        if __kf_sw_s_1 <= 12 {
            if (!((*(hdcp)).repeater_flag)) {
                return (0 as i32);
            }
            if (((*(data)).cmd) == ((((1 as i32)) as u32))) {
                return (16 as i32);
            } else {
                return (12 as i32);
            }
        }
        if __kf_sw_s_1 <= 13 {
            return (15 as i32);
        }
        if __kf_sw_s_1 <= 14 {
            (*(hdcp)).resend_stream_manage = ((0 as i32)) != 0;
            return (17 as i32);
        }
        if __kf_sw_s_1 <= 15 {
            { {
}
_printk(((b"\x013[sde-hdcp-2x] %s: Unknown message ID (%d)\n\0".as_ptr()) as *const u8), ((b"sde_hdcp_2x_get_next_message\0".as_ptr()) as *const u8), (*(hdcp)).last_msg) };
            return ((22 as i32)).wrapping_neg();
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_hdcp_2x_get_next_message\0".as_ptr()) as *const u8), (212 as i32), (8 as i32), (8738 as i32), (3235823343 as u32));
    return ((22 as i32)).wrapping_neg();
}

// source line 217
unsafe extern "C" fn sde_hdcp_2x_wait_for_response(mut hdcp: *mut sde_hdcp_2x_ctrl) {
    let mut timeout: u32 = 0 as u32;
    match (((*(hdcp)).last_msg) as i128) {
        7 => '__kf_sw_1: {
            if (*(hdcp)).no_stored_km {
                (*(hdcp)).wait_timeout_ms = (((300 as i32)) as u32);
            } else {
                (*(hdcp)).wait_timeout_ms = (((75 as i32)) as u32);
            }
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            (*(hdcp)).wait_timeout_ms = (((75 as i32)) as u32);
            break '__kf_sw_1;
        },
        12 => '__kf_sw_1: {
            if (!((*(hdcp)).authenticated)) {
                (*(hdcp)).wait_timeout_ms = (((900 as i32)) as u32);
            } else {
                (*(hdcp)).wait_timeout_ms = (0 as u32);
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            (*(hdcp)).wait_timeout_ms = (0 as u32);
        },
    }
    if (!(((*(hdcp)).wait_timeout_ms) != 0)) {
        return;
    }
    if (atomic_read((((((&raw mut (*(hdcp)).hdcp_off)) as *mut atomic_t)) as *const atomic_t))) != 0 {
        (0 as i32);
        return;
    }
    reinit_completion((((&raw mut (*(hdcp)).response_completion)) as *mut completion));
    timeout = ((wait_for_completion_timeout((((&raw mut (*(hdcp)).response_completion)) as *mut completion), (((*(hdcp)).wait_timeout_ms) as u64))) as u32);
    if (!((timeout) != 0)) {
        { {
}
_printk(((b"\x013[sde-hdcp-2x] %s: completion expired, last message = %s\n\0".as_ptr()) as *const u8), ((b"sde_hdcp_2x_wait_for_response\0".as_ptr()) as *const u8), sde_hdcp_2x_message_name((*(hdcp)).last_msg)) };
        if (!((atomic_read((((((&raw mut (*(hdcp)).hdcp_off)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
            sde_hdcp_2x_clean(hdcp);
        }
    }
    (*(hdcp)).wait_timeout_ms = (0 as u32);
}

// source line 263
unsafe extern "C" fn sde_hdcp_2x_adjust_transaction_params(mut hdcp: *mut sde_hdcp_2x_ctrl, mut data: *mut hdcp_transport_wakeup_data) {
    match (((*(hdcp)).last_msg) as i128) {
        3 => '__kf_sw_1: {
            (*(data)).transaction_delay = (((100 as i32)) as u32);
            break '__kf_sw_1;
        },
        17 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            (*(data)).transaction_delay = (0 as u32);
            break '__kf_sw_1;
        },
    }
    (*(data)).transaction_timeout = ((*((((&raw const (hdcp_msg_lookup))) as *const sde_hdcp_2x_msg_data)).wrapping_offset(((*(hdcp)).last_msg) as isize))).transaction_timeout;
    (0 as i32);
}

// source line 286
unsafe extern "C" fn sde_hdcp_2x_wakeup_client(mut hdcp: *mut sde_hdcp_2x_ctrl, mut data: *mut hdcp_transport_wakeup_data) {
    let mut rc: i32 = (0 as i32);
    if (((((((((!(!(hdcp).is_null()))) || ((!(!((*(hdcp)).client_ops).is_null()))))) || ((!(((*((*(hdcp)).client_ops)).wakeup).is_some()))))) || ((!(!(data).is_null()))))) || ((((*(data)).cmd) == ((0 as u32))))) {
        return;
    }
    (*(data)).abort_mask = (((24 as u64)) as u8);
    if (((((((*(data)).cmd) == ((((1 as i32)) as u32)))) || ((((*(data)).cmd) == ((((2 as i32)) as u32)))))) || ((((*(data)).cmd) == ((((5 as i32)) as u32))))) {
        (*(hdcp)).last_msg = sde_hdcp_2x_get_next_message(hdcp, data);
        if (((*(hdcp)).last_msg) <= ((0 as i32))) {
            (*(hdcp)).last_msg = (0 as i32);
            return;
        }
        (*(data)).message_data = (((((((&raw const (hdcp_msg_lookup))) as *const sde_hdcp_2x_msg_data)).wrapping_offset(((*(hdcp)).last_msg) as isize))) as *const sde_hdcp_2x_msg_data);
    }
    sde_hdcp_2x_adjust_transaction_params(hdcp, data);
    rc = (((*((*(hdcp)).client_ops)).wakeup).unwrap_unchecked())(data);
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[sde-hdcp-2x] %s: error sending %s to client\n\0".as_ptr()) as *const u8), ((b"sde_hdcp_2x_wakeup_client\0".as_ptr()) as *const u8), hdcp_transport_cmd_to_str((*(data)).cmd)) };
    }
    sde_hdcp_2x_wait_for_response(hdcp);
}

// source line 320
#[inline(always)]
unsafe extern "C" fn sde_hdcp_2x_send_message(mut hdcp: *mut sde_hdcp_2x_ctrl) {
    let mut cdata: hdcp_transport_wakeup_data = { let mut __init: hdcp_transport_wakeup_data = core::mem::zeroed();
__init.cmd = (((1 as i32)) as u32);
__init };
    (cdata).context = (*(hdcp)).client_data;
    (cdata).transaction_delay = ((*(hdcp)).app_data).timeout;
    (cdata).buf_len = (((*(hdcp)).app_data).response).length;
    (cdata).buf = ((((*(hdcp)).app_data).response).data).wrapping_offset(((1 as i32)) as isize);
    sde_hdcp_2x_wakeup_client(hdcp, (((&raw mut (cdata))) as *mut hdcp_transport_wakeup_data));
}

// source line 335
unsafe extern "C" fn sde_hdcp_2x_client_feature_supported(mut data: *mut core::ffi::c_void) -> bool {
    let mut hdcp: *mut sde_hdcp_2x_ctrl = ((data) as *mut sde_hdcp_2x_ctrl);
    '__kf_loop_1: while (atomic_read((((((&raw mut (*(hdcp)).enable_pending)) as *mut atomic_t)) as *const atomic_t))) != 0 {
        usleep_range((((1000 as i32)) as u64), (((1500 as i32)) as u64));
    }
    return hdcp2_feature_supported((*(hdcp)).hdcp2_ctx);
}

// source line 345
unsafe extern "C" fn sde_hdcp_2x_force_encryption(mut data: *mut core::ffi::c_void, mut enable: bool) {
    let mut hdcp: *mut sde_hdcp_2x_ctrl = ((data) as *mut sde_hdcp_2x_ctrl);
    if (!(!(hdcp).is_null())) {
        { {
}
_printk(((b"\x013[sde-hdcp-2x] %s: invalid input\n\0".as_ptr()) as *const u8), ((b"sde_hdcp_2x_force_encryption\0".as_ptr()) as *const u8)) };
        return;
    }
    (*(hdcp)).force_encryption = enable;
    { {
}
_printk(((b"\x016[sde-hdcp-2x] %s: force_encryption=%d\n\0".as_ptr()) as *const u8), ((b"sde_hdcp_2x_force_encryption\0".as_ptr()) as *const u8), (((*(hdcp)).force_encryption) as i32)) };
}

// source line 358
unsafe extern "C" fn sde_hdcp_2x_clean(mut hdcp: *mut sde_hdcp_2x_ctrl) {
    let mut element: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut stream_entry: *mut sde_hdcp_stream = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hdcp_stream);
    let mut cdata: hdcp_transport_wakeup_data = { let mut __init: hdcp_transport_wakeup_data = core::mem::zeroed();
__init.cmd = (0 as u32);
__init };
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_hdcp_2x_clean\0".as_ptr()) as *const u8), (364 as i32), (8 as i32), (4369 as i32), (((*(hdcp)).authenticated) as i32), (3235823343 as u32));
    (*(hdcp)).authenticated = ((0 as i32)) != 0;
    (cdata).context = (*(hdcp)).client_data;
    (cdata).cmd = (((4 as i32)) as u32);
    '__kf_loop_1: while (!((list_empty((((((&raw mut (*(hdcp)).stream_handles)) as *mut list_head)) as *const list_head))) != 0)) {
        element = ((*(hdcp)).stream_handles).next;
        list_del(element);
        stream_entry = { {
}
(((((((element) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_hdcp_stream) };
        hdcp2_close_stream((*(hdcp)).hdcp2_ctx, (*(stream_entry)).stream_handle);
        kfree(((stream_entry) as *const core::ffi::c_void));
        { let __lp = ((&raw mut (*(hdcp)).stream_count)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    }
    if (!((atomic_xchg((((&raw mut (*(hdcp)).hdcp_off)) as *mut atomic_t), (1 as i32))) != 0)) {
        sde_hdcp_2x_wakeup_client(hdcp, (((&raw mut (cdata))) as *mut hdcp_transport_wakeup_data));
    }
    hdcp2_app_comm((*(hdcp)).hdcp2_ctx, (((2 as i32)) as u32), (((&raw mut (*(hdcp)).app_data)) as *mut hdcp2_app_data));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_hdcp_2x_clean\0".as_ptr()) as *const u8), (386 as i32), (8 as i32), (8738 as i32), (((*(hdcp)).authenticated) as i32), (3235823343 as u32));
}

// source line 389
unsafe extern "C" fn sde_hdcp_2x_stream_type(mut min_enc_level: u8) -> u8 {
    let mut stream_type: u8 = (0 as u8);
    match ((((min_enc_level) as i32)) as i128) {
        0 | 1 => '__kf_sw_1: {
            stream_type = (0 as u8);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            stream_type = (((1 as i32)) as u8);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            stream_type = (0 as u8);
            break '__kf_sw_1;
        },
    }
    (0 as i32);
    return stream_type;
}

// source line 411
unsafe extern "C" fn sde_hdcp_2x_send_type(mut hdcp: *mut sde_hdcp_2x_ctrl) {
    if (atomic_read((((((&raw mut (*(hdcp)).hdcp_off)) as *mut atomic_t)) as *const atomic_t))) != 0 {
        (0 as i32);
        return;
    }
    if (*(hdcp)).repeater_flag {
        (0 as i32);
        return;
    }
    (*((((*(hdcp)).app_data).response).data).wrapping_offset(((0 as i32)) as isize)) = (((18 as i32)) as u8);
    (*((((*(hdcp)).app_data).response).data).wrapping_offset(((1 as i32)) as isize)) = sde_hdcp_2x_stream_type((*(hdcp)).min_enc_level);
    (((*(hdcp)).app_data).response).length = (((1 as i32)) as u32);
    ((*(hdcp)).app_data).timeout = (((100 as i32)) as u32);
    if (!((atomic_read((((((&raw mut (*(hdcp)).hdcp_off)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
        sde_hdcp_2x_send_message(hdcp);
    }
}

// source line 433
unsafe extern "C" fn sde_hdcp_2x_query_stream(mut hdcp: *mut sde_hdcp_2x_ctrl) {
    let mut rc: i32 = 0 as i32;
    '__lbl_exit: {
        rc = (0 as i32);
        if (atomic_read((((((&raw mut (*(hdcp)).hdcp_off)) as *mut atomic_t)) as *const atomic_t))) != 0 {
            (0 as i32);
            return;
        }
        if (!((*(hdcp)).repeater_flag)) {
            (0 as i32);
            return;
        }
        if (((!((*(hdcp)).authenticated))) && ((((((*((((*(hdcp)).app_data).response).data).wrapping_offset(((0 as i32)) as isize))) as i32)) != ((15 as i32))))) {
            (0 as i32);
            return;
        }
        rc = hdcp2_app_comm((*(hdcp)).hdcp2_ctx, (((6 as i32)) as u32), (((&raw mut (*(hdcp)).app_data)) as *mut hdcp2_app_data));
        if (rc) != 0 {
            break '__lbl_exit;
        }
        if (((!(!((((*(hdcp)).app_data).response).data).is_null()))) || ((!(!((((*(hdcp)).app_data).request).data).is_null())))) {
            { {
}
_printk(((b"\x013[sde-hdcp-2x] %s: invalid response/request buffers\n\0".as_ptr()) as *const u8), ((b"sde_hdcp_2x_query_stream\0".as_ptr()) as *const u8)) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        (0 as i32);
    } // label: exit
    if (((!((rc) != 0))) && ((!((atomic_read((((((&raw mut (*(hdcp)).hdcp_off)) as *mut atomic_t)) as *const atomic_t))) != 0)))) {
        (*(hdcp)).last_msg = (15 as i32);
        sde_hdcp_2x_send_message(hdcp);
    }
}

// source line 474
unsafe extern "C" fn sde_hdcp_2x_initialize_command(mut hdcp: *mut sde_hdcp_2x_ctrl, mut cmd: u32, mut cdata: *mut hdcp_transport_wakeup_data) {
    (*(cdata)).cmd = cmd;
    (*(cdata)).transaction_delay = (*(hdcp)).timeout_left;
    (*(cdata)).buf = ((((*(hdcp)).app_data).request).data).wrapping_offset(((1 as i32)) as isize);
}

// source line 483
unsafe extern "C" fn sde_hdcp_2x_msg_sent(mut hdcp: *mut sde_hdcp_2x_ctrl) {
    let mut cdata: hdcp_transport_wakeup_data = core::mem::zeroed::<hdcp_transport_wakeup_data>();
    '__lbl_exit: {
        cdata = { let mut __init: hdcp_transport_wakeup_data = core::mem::zeroed();
__init.cmd = (0 as u32);
__init.context = (*(hdcp)).client_data;
__init };
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_hdcp_2x_msg_sent\0".as_ptr()) as *const u8), (489 as i32), (8 as i32), (4369 as i32), (((*(hdcp)).authenticated) as i32), (3235823343 as u32));
        if (atomic_read((((((&raw mut (*(hdcp)).hdcp_off)) as *mut atomic_t)) as *const atomic_t))) != 0 {
            (0 as i32);
            break '__lbl_exit;
        }
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_hdcp_2x_msg_sent\0".as_ptr()) as *const u8), (496 as i32), (8 as i32), (((*((((*(hdcp)).app_data).response).data).wrapping_offset(((0 as i32)) as isize))) as i32), (3235823343 as u32));
        match (((((*((((*(hdcp)).app_data).response).data).wrapping_offset(((0 as i32)) as isize))) as i32)) as i128) {
            18 => '__kf_sw_1: {
                if (!((hdcp2_app_comm((*(hdcp)).hdcp2_ctx, (((5 as i32)) as u32), (((&raw mut (*(hdcp)).app_data)) as *mut hdcp2_app_data))) != 0)) {
                    (*(hdcp)).authenticated = ((1 as i32)) != 0;
                    if (*(hdcp)).force_encryption {
                        hdcp2_force_encryption((*(hdcp)).hdcp2_ctx, (((1 as i32)) as u32));
                    }
                    (cdata).cmd = (((3 as i32)) as u32);
                    sde_hdcp_2x_wakeup_client(hdcp, (((&raw mut (cdata))) as *mut hdcp_transport_wakeup_data));
                }
                sde_hdcp_2x_initialize_command(hdcp, (((5 as i32)) as u32), (((&raw mut (cdata))) as *mut hdcp_transport_wakeup_data));
                break '__kf_sw_1;
            },
            11 => '__kf_sw_1: {
                if ((((((*(hdcp)).repeater_flag) as i32)) != 0) && ((!((atomic_read((((((&raw mut (*(hdcp)).hdcp_off)) as *mut atomic_t)) as *const atomic_t))) != 0)))) {
                    sde_hdcp_2x_initialize_command(hdcp, (((5 as i32)) as u32), (((&raw mut (cdata))) as *mut hdcp_transport_wakeup_data));
                } else {
                    (*((((*(hdcp)).app_data).response).data).wrapping_offset(((0 as i32)) as isize)) = (((18 as i32)) as u8);
                    (*((((*(hdcp)).app_data).response).data).wrapping_offset(((1 as i32)) as isize)) = sde_hdcp_2x_stream_type((*(hdcp)).min_enc_level);
                    (((*(hdcp)).app_data).response).length = (((1 as i32)) as u32);
                    ((*(hdcp)).app_data).timeout = (((100 as i32)) as u32);
                    sde_hdcp_2x_send_message(hdcp);
                }
                break '__kf_sw_1;
            },
            15 => '__kf_sw_1: {
                (0 as i32);
                if (*(hdcp)).update_stream {
                    sde_hdcp_2x_query_stream(hdcp);
                    (*(hdcp)).update_stream = ((0 as i32)) != 0;
                } else {
                    sde_hdcp_2x_initialize_command(hdcp, (((5 as i32)) as u32), (((&raw mut (cdata))) as *mut hdcp_transport_wakeup_data));
                }
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                (cdata).cmd = (((2 as i32)) as u32);
                (cdata).transaction_delay = ((*(hdcp)).app_data).timeout;
                (cdata).buf = ((((*(hdcp)).app_data).request).data).wrapping_offset(((1 as i32)) as isize);
            },
        }
        sde_hdcp_2x_wakeup_client(hdcp, (((&raw mut (cdata))) as *mut hdcp_transport_wakeup_data));
    } // label: exit
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_hdcp_2x_msg_sent\0".as_ptr()) as *const u8), (550 as i32), (8 as i32), (8738 as i32), (((*(hdcp)).authenticated) as i32), (3235823343 as u32));
}

// source line 553
unsafe extern "C" fn sde_hdcp_2x_init(mut hdcp: *mut sde_hdcp_2x_ctrl) {
    let mut rc: i32 = hdcp2_app_comm((*(hdcp)).hdcp2_ctx, (0 as u32), (((&raw mut (*(hdcp)).app_data)) as *mut hdcp2_app_data));
    if (rc) != 0 {
        sde_hdcp_2x_clean(hdcp);
    }
}

// source line 561
unsafe extern "C" fn sde_hdcp_2x_start_auth(mut hdcp: *mut sde_hdcp_2x_ctrl) {
    let mut rc: i32 = 0 as i32;
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_hdcp_2x_start_auth\0".as_ptr()) as *const u8), (565 as i32), (8 as i32), (4369 as i32), (((*(hdcp)).authenticated) as i32), (3235823343 as u32));
    rc = hdcp2_app_comm((*(hdcp)).hdcp2_ctx, (((1 as i32)) as u32), (((&raw mut (*(hdcp)).app_data)) as *mut hdcp2_app_data));
    if (rc) != 0 {
        sde_hdcp_2x_clean(hdcp);
        return;
    }
    (0 as i32);
    sde_hdcp_2x_send_message(hdcp);
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_hdcp_2x_start_auth\0".as_ptr()) as *const u8), (577 as i32), (8 as i32), (8738 as i32), (((*(hdcp)).authenticated) as i32), (3235823343 as u32));
}

// source line 580
unsafe extern "C" fn sde_hdcp_2x_timeout(mut hdcp: *mut sde_hdcp_2x_ctrl) {
    let mut rc: i32 = 0 as i32;
    let mut message_id: i32 = 0 as i32;
    '__lbl_error: {
        rc = (0 as i32);
        if (atomic_read((((((&raw mut (*(hdcp)).hdcp_off)) as *mut atomic_t)) as *const atomic_t))) != 0 {
            (0 as i32);
            return;
        }
        rc = hdcp2_app_comm((*(hdcp)).hdcp2_ctx, (((4 as i32)) as u32), (((&raw mut (*(hdcp)).app_data)) as *mut hdcp2_app_data));
        if (rc) != 0 {
            break '__lbl_error;
        }
        message_id = (((*((((*(hdcp)).app_data).response).data).wrapping_offset(((0 as i32)) as isize))) as i32);
        if ((((message_id) == ((9 as i32)))) && ((!((atomic_read((((((&raw mut (*(hdcp)).hdcp_off)) as *mut atomic_t)) as *const atomic_t))) != 0)))) {
            sde_hdcp_2x_send_message(hdcp);
        }
        return;
    } // label: error
    if (!((atomic_read((((((&raw mut (*(hdcp)).hdcp_off)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
        sde_hdcp_2x_clean(hdcp);
    }
}

// source line 604
unsafe extern "C" fn sde_hdcp_2x_msg_recvd(mut hdcp: *mut sde_hdcp_2x_ctrl) {
    let mut rc: i32 = 0 as i32;
    let mut msg: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut message_id_bytes: u32 = 0 as u32;
    let mut request_length: u32 = 0 as u32;
    let mut out_msg: u32 = 0 as u32;
    let mut cdata: hdcp_transport_wakeup_data = core::mem::zeroed::<hdcp_transport_wakeup_data>();
    '__lbl_exit: {
        rc = (0 as i32);
        msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        message_id_bytes = (0 as u32);
        cdata = { let mut __init: hdcp_transport_wakeup_data = core::mem::zeroed();
__init.cmd = (0 as u32);
__init };
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_hdcp_2x_msg_recvd\0".as_ptr()) as *const u8), (612 as i32), (8 as i32), (4369 as i32), (((*(hdcp)).authenticated) as i32), (3235823343 as u32));
        if (atomic_read((((((&raw mut (*(hdcp)).hdcp_off)) as *mut atomic_t)) as *const atomic_t))) != 0 {
            (0 as i32);
            return;
        }
        (cdata).context = (*(hdcp)).client_data;
        request_length = (*(hdcp)).total_message_length;
        msg = (((*(hdcp)).app_data).request).data;
        if ((request_length) == ((0 as u32))) {
            { {
}
_printk(((b"\x013[sde-hdcp-2x] %s: invalid message length\n\0".as_ptr()) as *const u8), ((b"sde_hdcp_2x_msg_recvd\0".as_ptr()) as *const u8)) };
            break '__lbl_exit;
        }
        if (((((*(hdcp)).device_type) == ((((32770 as i32)) as u32)))) || ((((*(hdcp)).device_type) == ((((32771 as i32)) as u32))))) {
            (*(msg).wrapping_offset(((0 as i32)) as isize)) = (((*(hdcp)).last_msg) as u8);
            message_id_bytes = (((1 as i32)) as u32);
        }
        { let __old = request_length; let __nv = __old.wrapping_add(message_id_bytes); request_length = __nv; __nv };
        (0 as i32);
        (((*(hdcp)).app_data).request).length = request_length;
        rc = hdcp2_app_comm((*(hdcp)).hdcp2_ctx, (((3 as i32)) as u32), (((&raw mut (*(hdcp)).app_data)) as *mut hdcp2_app_data));
        if (rc) != 0 {
            { {
}
_printk(((b"\x013[sde-hdcp-2x] %s: failed to process sink's response to %s (%d)\n\0".as_ptr()) as *const u8), ((b"sde_hdcp_2x_msg_recvd\0".as_ptr()) as *const u8), sde_hdcp_2x_message_name((((*(msg).wrapping_offset(((0 as i32)) as isize))) as i32)), rc) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        if (((((((*(msg).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((7 as i32)))) && (((((*(hdcp)).no_stored_km) as i32)) != 0)) {
            (cdata).cmd = (((2 as i32)) as u32);
            (cdata).transaction_delay = ((*(hdcp)).app_data).timeout;
            (cdata).buf = ((((*(hdcp)).app_data).request).data).wrapping_offset(((1 as i32)) as isize);
            break '__lbl_exit;
        }
        if (((((*(hdcp)).app_data).response).length) == ((0 as u32))) {
            out_msg = (0 as u32);
        } else {
            out_msg = (((*((((*(hdcp)).app_data).response).data).wrapping_offset(((0 as i32)) as isize))) as u32);
        }
        (0 as i32);
        if (((((((*(msg).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((17 as i32)))) && (((out_msg) != ((((16 as i32)) as u32))))) {
            if (*(hdcp)).resend_stream_manage {
                (0 as i32);
            } else {
                if (!((*(hdcp)).authenticated)) {
                    rc = hdcp2_app_comm((*(hdcp)).hdcp2_ctx, (((5 as i32)) as u32), (((&raw mut (*(hdcp)).app_data)) as *mut hdcp2_app_data));
                    if (!((rc) != 0)) {
                        (*(hdcp)).authenticated = ((1 as i32)) != 0;
                        if (*(hdcp)).force_encryption {
                            hdcp2_force_encryption((*(hdcp)).hdcp2_ctx, (((1 as i32)) as u32));
                        }
                        (cdata).cmd = (((3 as i32)) as u32);
                        sde_hdcp_2x_wakeup_client(hdcp, (((&raw mut (cdata))) as *mut hdcp_transport_wakeup_data));
                    } else {
                        { {
}
_printk(((b"\x013[sde-hdcp-2x] %s: failed to enable encryption (%d)\n\0".as_ptr()) as *const u8), ((b"sde_hdcp_2x_msg_recvd\0".as_ptr()) as *const u8), rc) };
                    }
                }
            }
            sde_hdcp_2x_initialize_command(hdcp, (((5 as i32)) as u32), (((&raw mut (cdata))) as *mut hdcp_transport_wakeup_data));
            break '__lbl_exit;
        }
        (*(hdcp)).resend_lc_init = ((0 as i32)) != 0;
        if (((((((*(msg).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((10 as i32)))) && (((out_msg) == ((((9 as i32)) as u32))))) {
            (*(hdcp)).resend_lc_init = ((1 as i32)) != 0;
        }
        if (((((((*(msg).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((17 as i32)))) && (((out_msg) == ((((16 as i32)) as u32))))) {
            (0 as i32);
        }
        if ((out_msg) == ((((4 as i32)) as u32))) {
            (*(hdcp)).no_stored_km = ((1 as i32)) != 0;
        } else {
            (*(hdcp)).no_stored_km = ((0 as i32)) != 0;
        }
        if ((out_msg) == ((((11 as i32)) as u32))) {
            (*(hdcp)).repeater_flag = ((*(hdcp)).app_data).repeater_flag;
            (*(hdcp)).update_stream = ((1 as i32)) != 0;
        }
        if (!((atomic_read((((((&raw mut (*(hdcp)).hdcp_off)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
            (cdata).cmd = (((1 as i32)) as u32);
            (cdata).buf = ((((*(hdcp)).app_data).response).data).wrapping_offset(((1 as i32)) as isize);
            (cdata).buf_len = (((*(hdcp)).app_data).response).length;
            (cdata).transaction_delay = ((*(hdcp)).app_data).timeout;
        }
    } // label: exit
    sde_hdcp_2x_wakeup_client(hdcp, (((&raw mut (cdata))) as *mut hdcp_transport_wakeup_data));
    if (((rc) != 0) && ((!((atomic_read((((((&raw mut (*(hdcp)).hdcp_off)) as *mut atomic_t)) as *const atomic_t))) != 0)))) {
        sde_hdcp_2x_clean(hdcp);
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_hdcp_2x_msg_recvd\0".as_ptr()) as *const u8), (717 as i32), (8 as i32), (8738 as i32), (((*(hdcp)).authenticated) as i32), (3235823343 as u32));
}

// source line 720
unsafe extern "C" fn sde_hdcp_2x_stream_present(mut hdcp: *mut sde_hdcp_2x_ctrl, mut stream_id: u8, mut virtual_channel: u8) -> *mut list_head {
    let mut stream_entry: *mut sde_hdcp_stream = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hdcp_stream);
    let mut entry: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut present: bool = ((0 as i32)) != 0;
    {
        entry = (*((((&raw mut (*(hdcp)).stream_handles)) as *mut list_head))).next;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut list_head = (*(entry)).next; entry = __v; __v }; }
            if !((!((list_is_head(((entry) as *const list_head), (((((&raw mut (*(hdcp)).stream_handles)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            stream_entry = { {
}
(((((((entry) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_hdcp_stream) };
            if (((((((*(stream_entry)).virtual_channel) as i32)) == (((virtual_channel) as i32)))) && ((((((*(stream_entry)).stream_id) as i32)) == (((stream_id) as i32))))) {
                present = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    if (!(present)) {
        entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    }
    return entry;
}

// source line 743
unsafe extern "C" fn sde_hdcp_2x_manage_stream(mut hdcp: *mut sde_hdcp_2x_ctrl) {
    let mut entry: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut element: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut stream_entry: *mut sde_hdcp_stream = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hdcp_stream);
    let mut query_streams: bool = ((0 as i32)) != 0;
    entry = ((*(hdcp)).stream_handles).next;
    '__kf_loop_1: while ((entry) != ((((&raw mut (*(hdcp)).stream_handles)) as *mut list_head))) {
        stream_entry = { {
}
(((((((entry) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_hdcp_stream) };
        element = entry;
        entry = (*(entry)).next;
        if (!((*(stream_entry)).active)) {
            hdcp2_close_stream((*(hdcp)).hdcp2_ctx, (*(stream_entry)).stream_handle);
            { let __lp = ((&raw mut (*(hdcp)).stream_count)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            list_del(element);
            kfree(((stream_entry) as *const core::ffi::c_void));
            query_streams = ((1 as i32)) != 0;
        } else {
            if (!(((*(stream_entry)).stream_handle) != 0)) {
                if (hdcp2_open_stream((*(hdcp)).hdcp2_ctx, (*(stream_entry)).virtual_channel, (*(stream_entry)).stream_id, (((&raw mut (*(stream_entry)).stream_handle)) as *mut u32))) != 0 {
                    { {
}
_printk(((b"\x013[sde-hdcp-2x] %s: Unable to open stream %d, virtual channel %d\n\0".as_ptr()) as *const u8), ((b"sde_hdcp_2x_manage_stream\0".as_ptr()) as *const u8), (((*(stream_entry)).stream_id) as i32), (((*(stream_entry)).virtual_channel) as i32)) };
                } else {
                    query_streams = ((1 as i32)) != 0;
                }
            }
        }
    }
    if query_streams {
        if (*(hdcp)).authenticated {
            sde_hdcp_2x_query_stream(hdcp);
        } else {
            if (((((*(hdcp)).last_msg) == ((16 as i32)))) || ((((*(hdcp)).last_msg) == ((17 as i32))))) {
                (*(hdcp)).resend_stream_manage = ((1 as i32)) != 0;
            }
        }
    }
}

// source line 787
unsafe extern "C" fn sde_hdcp_2x_remove_streams(mut hdcp: *mut sde_hdcp_2x_ctrl, mut streams: *mut stream_info, mut num_streams: u8) -> bool {
    let mut i: u8 = 0 as u8;
    let mut stream_id: u8 = 0 as u8;
    let mut virtual_channel: u8 = 0 as u8;
    let mut entry: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut stream_entry: *mut sde_hdcp_stream = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hdcp_stream);
    let mut changed: bool = ((0 as i32)) != 0;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((num_streams) as i32)))) { break '__kf_loop_1; }
            stream_id = ((*(streams).wrapping_offset((i) as isize))).stream_id;
            virtual_channel = ((*(streams).wrapping_offset((i) as isize))).virtual_channel;
            entry = sde_hdcp_2x_stream_present(hdcp, stream_id, virtual_channel);
            if (!(!(entry).is_null())) {
                continue '__kf_loop_1;
            }
            stream_entry = { {
}
(((((((entry) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_hdcp_stream) };
            if (!(((*(stream_entry)).stream_handle) != 0)) {
                { let __lp = ((&raw mut (*(hdcp)).stream_count)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                list_del(entry);
                kfree(((stream_entry) as *const core::ffi::c_void));
            } else {
                (*(stream_entry)).active = ((0 as i32)) != 0;
            }
            changed = ((1 as i32)) != 0;
        }
    }
    return changed;
}

// source line 822
unsafe extern "C" fn sde_hdcp_2x_add_streams(mut hdcp: *mut sde_hdcp_2x_ctrl, mut streams: *mut stream_info, mut num_streams: u8) -> bool {
    let mut i: u8 = 0 as u8;
    let mut stream_id: u8 = 0 as u8;
    let mut virtual_channel: u8 = 0 as u8;
    let mut stream: *mut sde_hdcp_stream = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hdcp_stream);
    let mut changed: bool = ((0 as i32)) != 0;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((num_streams) as i32)))) { break '__kf_loop_1; }
            stream_id = ((*(streams).wrapping_offset((i) as isize))).stream_id;
            virtual_channel = ((*(streams).wrapping_offset((i) as isize))).virtual_channel;
            if !(sde_hdcp_2x_stream_present(hdcp, stream_id, virtual_channel)).is_null() {
                continue '__kf_loop_1;
            }
            stream = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((32u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((32u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut sde_hdcp_stream);
            if (!(!(stream).is_null())) {
                continue '__kf_loop_1;
            }
            INIT_LIST_HEAD((((&raw mut (*(stream)).list)) as *mut list_head));
            (*(stream)).stream_handle = (0 as u32);
            (*(stream)).stream_id = stream_id;
            (*(stream)).virtual_channel = virtual_channel;
            (*(stream)).active = ((1 as i32)) != 0;
            list_add((((&raw mut (*(stream)).list)) as *mut list_head), (((&raw mut (*(hdcp)).stream_handles)) as *mut list_head));
            { let __lp = ((&raw mut (*(hdcp)).stream_count)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            changed = ((1 as i32)) != 0;
        }
    }
    return changed;
}

// source line 866
unsafe extern "C" fn sde_hdcp_2x_wakeup(mut data: *mut sde_hdcp_2x_wakeup_data) -> i32 {
    let mut hdcp: *mut sde_hdcp_2x_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hdcp_2x_ctrl);
    let mut rc: i32 = (0 as i32);
    if (!(!(data).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    hdcp = (((*(data)).context) as *mut sde_hdcp_2x_ctrl);
    if (!(!(hdcp).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(hdcp)).timeout_left = (*(data)).timeout;
    (*(hdcp)).total_message_length = (*(data)).total_message_length;
    if (!(completion_done((((&raw mut (*(hdcp)).response_completion)) as *mut completion)))) {
        complete_all((((&raw mut (*(hdcp)).response_completion)) as *mut completion));
    }
    match (((*(data)).cmd) as i128) {
        1 => '__kf_sw_1: {
            if (!((atomic_cmpxchg((((&raw mut (*(hdcp)).enable_pending)) as *mut atomic_t), (0 as i32), (1 as i32))) != 0)) {
                (*(hdcp)).device_type = (*(data)).device_type;
                { let mut __tmp: *mut __anon_rec_8ced87e60761 = (((&raw mut (*(hdcp)).cmd_q)) as *mut __anon_rec_8ced87e60761);
let mut __val: u32 = (*(data)).cmd;
let mut __ret: u32 = 0 as u32;
let mut __recsize: u64 = (0u64);
let mut __kfifo: *mut __kfifo = (((&raw mut (*(__tmp)).kfifo)) as *mut __kfifo);
if (__recsize) != 0 {
    __ret = __kfifo_in_r(__kfifo, (((((&raw mut (__val))) as *mut u32)) as *const core::ffi::c_void), (((4u64)) as u32), __recsize);
} else {
    __ret = (((!(({ let mut __tmpq: *mut __anon_rec_8ced87e60761 = __tmp;
(((({ let mut __tmpl: *mut __anon_rec_8ced87e60761 = __tmpq;
((((*(__tmpl)).kfifo).r#in).wrapping_sub(((*(__tmpl)).kfifo).out)) }) > (((*(__tmpq)).kfifo).mask))) as i32) }) != 0))) as u32);
    if (__ret) != 0 {
        (*((((&raw mut (*(__tmp)).buf)) as *mut u32)).wrapping_offset(((((*(__kfifo)).r#in) & (((*(__tmp)).kfifo).mask))) as isize)) = (*((((&raw mut (__val))) as *mut u32)));
        {
            {
            }
            core::arch::asm!("dmb ishst", options(nostack));
        }
        { let __lp = ((&raw mut (*(__kfifo)).r#in)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
}
__ret };
                kthread_unpark((*(hdcp)).thread);
                __wake_up((((&raw mut (*(hdcp)).wait_q)) as *mut wait_queue_head), (((3 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            if (!((atomic_xchg((((&raw mut (*(hdcp)).hdcp_off)) as *mut atomic_t), (1 as i32))) != 0)) {
                { let mut __tmp: *mut __anon_rec_8ced87e60761 = (((&raw mut (*(hdcp)).cmd_q)) as *mut __anon_rec_8ced87e60761);
let mut __val: u32 = (((5 as i32)) as u32);
let mut __ret: u32 = 0 as u32;
let mut __recsize: u64 = (0u64);
let mut __kfifo: *mut __kfifo = (((&raw mut (*(__tmp)).kfifo)) as *mut __kfifo);
if (__recsize) != 0 {
    __ret = __kfifo_in_r(__kfifo, (((((&raw mut (__val))) as *mut u32)) as *const core::ffi::c_void), (((4u64)) as u32), __recsize);
} else {
    __ret = (((!(({ let mut __tmpq: *mut __anon_rec_8ced87e60761 = __tmp;
(((({ let mut __tmpl: *mut __anon_rec_8ced87e60761 = __tmpq;
((((*(__tmpl)).kfifo).r#in).wrapping_sub(((*(__tmpl)).kfifo).out)) }) > (((*(__tmpq)).kfifo).mask))) as i32) }) != 0))) as u32);
    if (__ret) != 0 {
        (*((((&raw mut (*(__tmp)).buf)) as *mut u32)).wrapping_offset(((((*(__kfifo)).r#in) & (((*(__tmp)).kfifo).mask))) as isize)) = (*((((&raw mut (__val))) as *mut u32)));
        {
            {
            }
            core::arch::asm!("dmb ishst", options(nostack));
        }
        { let __lp = ((&raw mut (*(__kfifo)).r#in)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
}
__ret };
            }
            { let mut __tmp: *mut __anon_rec_8ced87e60761 = (((&raw mut (*(hdcp)).cmd_q)) as *mut __anon_rec_8ced87e60761);
let mut __val: u32 = (*(data)).cmd;
let mut __ret: u32 = 0 as u32;
let mut __recsize: u64 = (0u64);
let mut __kfifo: *mut __kfifo = (((&raw mut (*(__tmp)).kfifo)) as *mut __kfifo);
if (__recsize) != 0 {
    __ret = __kfifo_in_r(__kfifo, (((((&raw mut (__val))) as *mut u32)) as *const core::ffi::c_void), (((4u64)) as u32), __recsize);
} else {
    __ret = (((!(({ let mut __tmpq: *mut __anon_rec_8ced87e60761 = __tmp;
(((({ let mut __tmpl: *mut __anon_rec_8ced87e60761 = __tmpq;
((((*(__tmpl)).kfifo).r#in).wrapping_sub(((*(__tmpl)).kfifo).out)) }) > (((*(__tmpq)).kfifo).mask))) as i32) }) != 0))) as u32);
    if (__ret) != 0 {
        (*((((&raw mut (*(__tmp)).buf)) as *mut u32)).wrapping_offset(((((*(__kfifo)).r#in) & (((*(__tmp)).kfifo).mask))) as isize)) = (*((((&raw mut (__val))) as *mut u32)));
        {
            {
            }
            core::arch::asm!("dmb ishst", options(nostack));
        }
        { let __lp = ((&raw mut (*(__kfifo)).r#in)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
}
__ret };
            kthread_park((*(hdcp)).thread);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            atomic_set((((&raw mut (*(hdcp)).hdcp_off)) as *mut atomic_t), (1 as i32));
            { let mut __tmp: *mut __anon_rec_8ced87e60761 = (((&raw mut (*(hdcp)).cmd_q)) as *mut __anon_rec_8ced87e60761);
let mut __val: u32 = (*(data)).cmd;
let mut __ret: u32 = 0 as u32;
let mut __recsize: u64 = (0u64);
let mut __kfifo: *mut __kfifo = (((&raw mut (*(__tmp)).kfifo)) as *mut __kfifo);
if (__recsize) != 0 {
    __ret = __kfifo_in_r(__kfifo, (((((&raw mut (__val))) as *mut u32)) as *const core::ffi::c_void), (((4u64)) as u32), __recsize);
} else {
    __ret = (((!(({ let mut __tmpq: *mut __anon_rec_8ced87e60761 = __tmp;
(((({ let mut __tmpl: *mut __anon_rec_8ced87e60761 = __tmpq;
((((*(__tmpl)).kfifo).r#in).wrapping_sub(((*(__tmpl)).kfifo).out)) }) > (((*(__tmpq)).kfifo).mask))) as i32) }) != 0))) as u32);
    if (__ret) != 0 {
        (*((((&raw mut (*(__tmp)).buf)) as *mut u32)).wrapping_offset(((((*(__kfifo)).r#in) & (((*(__tmp)).kfifo).mask))) as isize)) = (*((((&raw mut (__val))) as *mut u32)));
        {
            {
            }
            core::arch::asm!("dmb ishst", options(nostack));
        }
        { let __lp = ((&raw mut (*(__kfifo)).r#in)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
}
__ret };
            kthread_park((*(hdcp)).thread);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            (*(hdcp)).no_stored_km = ((0 as i32)) != 0;
            (*(hdcp)).repeater_flag = ((0 as i32)) != 0;
            (*(hdcp)).update_stream = ((0 as i32)) != 0;
            (*(hdcp)).authenticated = ((0 as i32)) != 0;
            (*(hdcp)).last_msg = (0 as i32);
            (*(hdcp)).timeout_left = (0 as u32);
            atomic_set((((&raw mut (*(hdcp)).hdcp_off)) as *mut atomic_t), (0 as i32));
            { let mut __tmp: *mut __anon_rec_8ced87e60761 = (((&raw mut (*(hdcp)).cmd_q)) as *mut __anon_rec_8ced87e60761);
let mut __val: u32 = (*(data)).cmd;
let mut __ret: u32 = 0 as u32;
let mut __recsize: u64 = (0u64);
let mut __kfifo: *mut __kfifo = (((&raw mut (*(__tmp)).kfifo)) as *mut __kfifo);
if (__recsize) != 0 {
    __ret = __kfifo_in_r(__kfifo, (((((&raw mut (__val))) as *mut u32)) as *const core::ffi::c_void), (((4u64)) as u32), __recsize);
} else {
    __ret = (((!(({ let mut __tmpq: *mut __anon_rec_8ced87e60761 = __tmp;
(((({ let mut __tmpl: *mut __anon_rec_8ced87e60761 = __tmpq;
((((*(__tmpl)).kfifo).r#in).wrapping_sub(((*(__tmpl)).kfifo).out)) }) > (((*(__tmpq)).kfifo).mask))) as i32) }) != 0))) as u32);
    if (__ret) != 0 {
        (*((((&raw mut (*(__tmp)).buf)) as *mut u32)).wrapping_offset(((((*(__kfifo)).r#in) & (((*(__tmp)).kfifo).mask))) as isize)) = (*((((&raw mut (__val))) as *mut u32)));
        {
            {
            }
            core::arch::asm!("dmb ishst", options(nostack));
        }
        { let __lp = ((&raw mut (*(__kfifo)).r#in)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
}
__ret };
            kthread_unpark((*(hdcp)).thread);
            __wake_up((((&raw mut (*(hdcp)).wait_q)) as *mut wait_queue_head), (((3 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            break '__kf_sw_1;
        },
        15 => '__kf_sw_1: {
            if sde_hdcp_2x_add_streams(hdcp, (*(data)).streams, (*(data)).num_streams) {
                { let mut __tmp: *mut __anon_rec_8ced87e60761 = (((&raw mut (*(hdcp)).cmd_q)) as *mut __anon_rec_8ced87e60761);
let mut __val: u32 = (*(data)).cmd;
let mut __ret: u32 = 0 as u32;
let mut __recsize: u64 = (0u64);
let mut __kfifo: *mut __kfifo = (((&raw mut (*(__tmp)).kfifo)) as *mut __kfifo);
if (__recsize) != 0 {
    __ret = __kfifo_in_r(__kfifo, (((((&raw mut (__val))) as *mut u32)) as *const core::ffi::c_void), (((4u64)) as u32), __recsize);
} else {
    __ret = (((!(({ let mut __tmpq: *mut __anon_rec_8ced87e60761 = __tmp;
(((({ let mut __tmpl: *mut __anon_rec_8ced87e60761 = __tmpq;
((((*(__tmpl)).kfifo).r#in).wrapping_sub(((*(__tmpl)).kfifo).out)) }) > (((*(__tmpq)).kfifo).mask))) as i32) }) != 0))) as u32);
    if (__ret) != 0 {
        (*((((&raw mut (*(__tmp)).buf)) as *mut u32)).wrapping_offset(((((*(__kfifo)).r#in) & (((*(__tmp)).kfifo).mask))) as isize)) = (*((((&raw mut (__val))) as *mut u32)));
        {
            {
            }
            core::arch::asm!("dmb ishst", options(nostack));
        }
        { let __lp = ((&raw mut (*(__kfifo)).r#in)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
}
__ret };
                __wake_up((((&raw mut (*(hdcp)).wait_q)) as *mut wait_queue_head), (((3 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            }
            break '__kf_sw_1;
        },
        16 => '__kf_sw_1: {
            if sde_hdcp_2x_remove_streams(hdcp, (*(data)).streams, (*(data)).num_streams) {
                { let mut __tmp: *mut __anon_rec_8ced87e60761 = (((&raw mut (*(hdcp)).cmd_q)) as *mut __anon_rec_8ced87e60761);
let mut __val: u32 = (*(data)).cmd;
let mut __ret: u32 = 0 as u32;
let mut __recsize: u64 = (0u64);
let mut __kfifo: *mut __kfifo = (((&raw mut (*(__tmp)).kfifo)) as *mut __kfifo);
if (__recsize) != 0 {
    __ret = __kfifo_in_r(__kfifo, (((((&raw mut (__val))) as *mut u32)) as *const core::ffi::c_void), (((4u64)) as u32), __recsize);
} else {
    __ret = (((!(({ let mut __tmpq: *mut __anon_rec_8ced87e60761 = __tmp;
(((({ let mut __tmpl: *mut __anon_rec_8ced87e60761 = __tmpq;
((((*(__tmpl)).kfifo).r#in).wrapping_sub(((*(__tmpl)).kfifo).out)) }) > (((*(__tmpq)).kfifo).mask))) as i32) }) != 0))) as u32);
    if (__ret) != 0 {
        (*((((&raw mut (*(__tmp)).buf)) as *mut u32)).wrapping_offset(((((*(__kfifo)).r#in) & (((*(__tmp)).kfifo).mask))) as isize)) = (*((((&raw mut (__val))) as *mut u32)));
        {
            {
            }
            core::arch::asm!("dmb ishst", options(nostack));
        }
        { let __lp = ((&raw mut (*(__kfifo)).r#in)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
}
__ret };
                __wake_up((((&raw mut (*(hdcp)).wait_q)) as *mut wait_queue_head), (((3 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            }
            break '__kf_sw_1;
        },
        14 => '__kf_sw_1: {
            if (((((*(hdcp)).min_enc_level) as i32)) != ((((*(data)).min_enc_level) as i32))) {
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_hdcp_2x_wakeup\0".as_ptr()) as *const u8), (934 as i32), (8 as i32), (*(data)).cmd, (((*(hdcp)).min_enc_level) as i32), (((*(data)).min_enc_level) as i32), (3235823343 as u32));
            }
            (*(hdcp)).min_enc_level = (*(data)).min_enc_level;
            if (*(hdcp)).authenticated {
                { let mut __tmp: *mut __anon_rec_8ced87e60761 = (((&raw mut (*(hdcp)).cmd_q)) as *mut __anon_rec_8ced87e60761);
let mut __val: u32 = (*(data)).cmd;
let mut __ret: u32 = 0 as u32;
let mut __recsize: u64 = (0u64);
let mut __kfifo: *mut __kfifo = (((&raw mut (*(__tmp)).kfifo)) as *mut __kfifo);
if (__recsize) != 0 {
    __ret = __kfifo_in_r(__kfifo, (((((&raw mut (__val))) as *mut u32)) as *const core::ffi::c_void), (((4u64)) as u32), __recsize);
} else {
    __ret = (((!(({ let mut __tmpq: *mut __anon_rec_8ced87e60761 = __tmp;
(((({ let mut __tmpl: *mut __anon_rec_8ced87e60761 = __tmpq;
((((*(__tmpl)).kfifo).r#in).wrapping_sub(((*(__tmpl)).kfifo).out)) }) > (((*(__tmpq)).kfifo).mask))) as i32) }) != 0))) as u32);
    if (__ret) != 0 {
        (*((((&raw mut (*(__tmp)).buf)) as *mut u32)).wrapping_offset(((((*(__kfifo)).r#in) & (((*(__tmp)).kfifo).mask))) as isize)) = (*((((&raw mut (__val))) as *mut u32)));
        {
            {
            }
            core::arch::asm!("dmb ishst", options(nostack));
        }
        { let __lp = ((&raw mut (*(__kfifo)).r#in)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
}
__ret };
                __wake_up((((&raw mut (*(hdcp)).wait_q)) as *mut wait_queue_head), (((3 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { let mut __tmp: *mut __anon_rec_8ced87e60761 = (((&raw mut (*(hdcp)).cmd_q)) as *mut __anon_rec_8ced87e60761);
let mut __val: u32 = (*(data)).cmd;
let mut __ret: u32 = 0 as u32;
let mut __recsize: u64 = (0u64);
let mut __kfifo: *mut __kfifo = (((&raw mut (*(__tmp)).kfifo)) as *mut __kfifo);
if (__recsize) != 0 {
    __ret = __kfifo_in_r(__kfifo, (((((&raw mut (__val))) as *mut u32)) as *const core::ffi::c_void), (((4u64)) as u32), __recsize);
} else {
    __ret = (((!(({ let mut __tmpq: *mut __anon_rec_8ced87e60761 = __tmp;
(((({ let mut __tmpl: *mut __anon_rec_8ced87e60761 = __tmpq;
((((*(__tmpl)).kfifo).r#in).wrapping_sub(((*(__tmpl)).kfifo).out)) }) > (((*(__tmpq)).kfifo).mask))) as i32) }) != 0))) as u32);
    if (__ret) != 0 {
        (*((((&raw mut (*(__tmp)).buf)) as *mut u32)).wrapping_offset(((((*(__kfifo)).r#in) & (((*(__tmp)).kfifo).mask))) as isize)) = (*((((&raw mut (__val))) as *mut u32)));
        {
            {
            }
            core::arch::asm!("dmb ishst", options(nostack));
        }
        { let __lp = ((&raw mut (*(__kfifo)).r#in)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
}
__ret };
            __wake_up((((&raw mut (*(hdcp)).wait_q)) as *mut wait_queue_head), (((3 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            break '__kf_sw_1;
        },
    }
    return rc;
}

// source line 950
unsafe extern "C" fn sde_hdcp_2x_enable(mut hdcp: *mut sde_hdcp_2x_ctrl) {
    if (!(!(hdcp).is_null())) {
        return;
    }
    if !((*(hdcp)).hdcp2_ctx).is_null() {
        (0 as i32);
        return;
    }
    (*(hdcp)).hdcp2_ctx = hdcp2_init((*(hdcp)).device_type);
    if (!(!((*(hdcp)).hdcp2_ctx).is_null())) {
        { {
}
_printk(((b"\x013[sde-hdcp-2x] %s: Unable to acquire HDCP library handle\n\0".as_ptr()) as *const u8), ((b"sde_hdcp_2x_enable\0".as_ptr()) as *const u8)) };
    }
}

// source line 965
unsafe extern "C" fn sde_hdcp_2x_disable(mut hdcp: *mut sde_hdcp_2x_ctrl) {
    if (!(!((*(hdcp)).hdcp2_ctx).is_null())) {
        return;
    }
    hdcp2_deinit((*(hdcp)).hdcp2_ctx);
    (*(hdcp)).hdcp2_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
}

// source line 974
unsafe extern "C" fn sde_hdcp_2x_main(mut data: *mut core::ffi::c_void) -> i32 {
    let mut hdcp: *mut sde_hdcp_2x_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hdcp_2x_ctrl);
    let mut cmd: u32 = 0 as u32;
    let mut __tmpq: *mut __anon_rec_8ced87e60761 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __anon_rec_8ced87e60761);
    let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret: i64 = 0 as i64;
    let mut __int: i64 = 0 as i64;
    let mut __tmpq__1: *mut __anon_rec_8ced87e60761 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __anon_rec_8ced87e60761);
    let mut __tmpq__2: *mut __anon_rec_8ced87e60761 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __anon_rec_8ced87e60761);
    let mut __tmpq__3: *mut __anon_rec_8ced87e60761 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __anon_rec_8ced87e60761);
    let mut __tmp: *mut __anon_rec_8ced87e60761 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __anon_rec_8ced87e60761);
    let mut __val: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __ret__4: u32 = 0 as u32;
    let mut __recsize: u64 = 0 as u64;
    let mut __kfifo: *mut __kfifo = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __kfifo);
    let mut __tmpq__5: *mut __anon_rec_8ced87e60761 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __anon_rec_8ced87e60761);
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                hdcp = ((data) as *mut sde_hdcp_2x_ctrl);
                '__kf_loop_1: while ((1 as i32)) != 0 {
                    {
                        {
                            {
                            }
                        }
                        if (!((((((!(({ let mut __tmpq: *mut __anon_rec_8ced87e60761 = (((&raw mut (*(hdcp)).cmd_q)) as *mut __anon_rec_8ced87e60761);
((((((*(__tmpq)).kfifo).r#in) == (((*(__tmpq)).kfifo).out))) as i32) }) != 0))) || ((((kthread_should_stop()) as i32)) != 0))) || ((((kthread_should_park()) as i32)) != 0)))) {
                            { let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
let mut __ret: i64 = 0 as i64;
let mut __int: i64 = 0 as i64;
let mut __tmpq__1: *mut __anon_rec_8ced87e60761 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __anon_rec_8ced87e60761);
let mut __tmpq__2: *mut __anon_rec_8ced87e60761 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __anon_rec_8ced87e60761);
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
{
}
__ret = (0 as i64);
init_wait_entry((((&raw mut (__wq_entry))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_102: loop {
        __int = prepare_to_wait_event((((&raw mut (*(hdcp)).wait_q)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (1026 as i32));
        if (((((!(({ let mut __tmpq__1: *mut __anon_rec_8ced87e60761 = (((&raw mut (*(hdcp)).cmd_q)) as *mut __anon_rec_8ced87e60761);
((((((*(__tmpq__1)).kfifo).r#in) == (((*(__tmpq__1)).kfifo).out))) as i32) }) != 0))) || ((((kthread_should_stop()) as i32)) != 0))) || ((((kthread_should_park()) as i32)) != 0)) {
            break '__kf_loop_102;
        }
        if ((((false) || (((0 as i32)) != 0))) && ((__int) != 0)) {
            __ret = __int;
            __kforge_lbl_1 = 1; continue '__kforge_sm_1;
        }
        schedule();
        if (((((!(({ let mut __tmpq__2: *mut __anon_rec_8ced87e60761 = (((&raw mut (*(hdcp)).cmd_q)) as *mut __anon_rec_8ced87e60761);
((((((*(__tmpq__2)).kfifo).r#in) == (((*(__tmpq__2)).kfifo).out))) as i32) }) != 0))) || ((((kthread_should_stop()) as i32)) != 0))) || ((((kthread_should_park()) as i32)) != 0)) {
            break '__kf_loop_102;
        }
    }
}
finish_wait((((&raw mut (*(hdcp)).wait_q)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
__kforge_lbl_1 = 1; continue '__kforge_sm_1;
}
1 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__ret };
                        }
                    }
                    if kthread_should_stop() {
                        break '__kf_loop_1;
                    }
                    if ((({ let mut __tmpq__3: *mut __anon_rec_8ced87e60761 = (((&raw mut (*(hdcp)).cmd_q)) as *mut __anon_rec_8ced87e60761);
((((((*(__tmpq__3)).kfifo).r#in) == (((*(__tmpq__3)).kfifo).out))) as i32) }) != 0) && ((((kthread_should_park()) as i32)) != 0)) {
                        kthread_parkme();
                        continue '__kf_loop_1;
                    }
                    if (!((__kfifo_uint_must_check_helper({ let mut __tmp: *mut __anon_rec_8ced87e60761 = (((&raw mut (*(hdcp)).cmd_q)) as *mut __anon_rec_8ced87e60761);
let mut __val: *mut u32 = (((&raw mut (cmd))) as *mut u32);
let mut __ret__4: u32 = 0 as u32;
let mut __recsize: u64 = (0u64);
let mut __kfifo: *mut __kfifo = (((&raw mut (*(__tmp)).kfifo)) as *mut __kfifo);
if (__recsize) != 0 {
    __ret__4 = __kfifo_out_r(__kfifo, ((__val) as *mut core::ffi::c_void), (((4u64)) as u32), __recsize);
} else {
    __ret__4 = (((!(({ let mut __tmpq__5: *mut __anon_rec_8ced87e60761 = __tmp;
((((((*(__tmpq__5)).kfifo).r#in) == (((*(__tmpq__5)).kfifo).out))) as i32) }) != 0))) as u32);
    if (__ret__4) != 0 {
        (*(__val)) = (*((((&raw mut (*(__tmp)).buf)) as *mut u32)).wrapping_offset(((((*(__kfifo)).out) & (((*(__tmp)).kfifo).mask))) as isize));
        {
            {
            }
            core::arch::asm!("dmb ishst", options(nostack));
        }
        { let __lp = ((&raw mut (*(__kfifo)).out)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
}
__ret__4 })) != 0)) {
                        continue '__kf_loop_1;
                    }
                    match ((cmd) as i128) {
                        1 => '__kf_sw_2: {
                            sde_hdcp_2x_enable(hdcp);
                            atomic_set((((&raw mut (*(hdcp)).enable_pending)) as *mut atomic_t), (0 as i32));
                            break '__kf_sw_2;
                        },
                        2 => '__kf_sw_2: {
                            sde_hdcp_2x_disable(hdcp);
                            break '__kf_sw_2;
                        },
                        3 => '__kf_sw_2: {
                            sde_hdcp_2x_init(hdcp);
                            break '__kf_sw_2;
                        },
                        5 => '__kf_sw_2: {
                            sde_hdcp_2x_clean(hdcp);
                            break '__kf_sw_2;
                        },
                        4 => '__kf_sw_2: {
                            sde_hdcp_2x_start_auth(hdcp);
                            break '__kf_sw_2;
                        },
                        6 => '__kf_sw_2: {
                            sde_hdcp_2x_msg_sent(hdcp);
                            break '__kf_sw_2;
                        },
                        7 | 10 | 13 => '__kf_sw_2: {
                            sde_hdcp_2x_clean(hdcp);
                            break '__kf_sw_2;
                        },
                        9 => '__kf_sw_2: {
                            sde_hdcp_2x_msg_recvd(hdcp);
                            break '__kf_sw_2;
                        },
                        11 => '__kf_sw_2: {
                            sde_hdcp_2x_timeout(hdcp);
                            break '__kf_sw_2;
                        },
                        12 => '__kf_sw_2: {
                            sde_hdcp_2x_query_stream(hdcp);
                            break '__kf_sw_2;
                        },
                        14 => '__kf_sw_2: {
                            if (!((*(hdcp)).repeater_flag)) {
                                sde_hdcp_2x_send_type(hdcp);
                                break '__kf_sw_2;
                            }
                            sde_hdcp_2x_query_stream(hdcp);
                            break '__kf_sw_2;
                        },
                        15 | 16 => '__kf_sw_2: {
                            sde_hdcp_2x_manage_stream(hdcp);
                            break '__kf_sw_2;
                        },
                        _ => '__kf_sw_2: {
                            break '__kf_sw_2;
                        },
                    }
                }
                return (0 as i32);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 1049
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_hdcp_2x_register(mut data: *mut sde_hdcp_2x_register_data) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut hdcp: *mut sde_hdcp_2x_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hdcp_2x_ctrl);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut __tmp: *mut __anon_rec_8ced87e60761 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __anon_rec_8ced87e60761);
    let mut __kfifo: *mut __kfifo = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __kfifo);
    let mut __k: *mut task_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut task_struct);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_unlock: {
        '__lbl_error: {
            rc = (0 as i32);
            hdcp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hdcp_2x_ctrl);
            if (!(!(data).is_null())) {
                { {
}
_printk(((b"\x013[sde-hdcp-2x] %s: invalid input\n\0".as_ptr()) as *const u8), ((b"sde_hdcp_2x_register\0".as_ptr()) as *const u8)) };
                return ((22 as i32)).wrapping_neg();
            }
            if (!(!((*(data)).ops).is_null())) {
                { {
}
_printk(((b"\x013[sde-hdcp-2x] %s: invalid input: txmtr context\n\0".as_ptr()) as *const u8), ((b"sde_hdcp_2x_register\0".as_ptr()) as *const u8)) };
                return ((22 as i32)).wrapping_neg();
            }
            if (!(!((*(data)).client_ops).is_null())) {
                { {
}
_printk(((b"\x013[sde-hdcp-2x] %s: invalid input: client_ops\n\0".as_ptr()) as *const u8), ((b"sde_hdcp_2x_register\0".as_ptr()) as *const u8)) };
                return ((22 as i32)).wrapping_neg();
            }
            if (!(!((*(data)).hdcp_data).is_null())) {
                { {
}
_printk(((b"\x013[sde-hdcp-2x] %s: invalid input: hdcp_data\n\0".as_ptr()) as *const u8), ((b"sde_hdcp_2x_register\0".as_ptr()) as *const u8)) };
                return ((22 as i32)).wrapping_neg();
            }
            (*((*(data)).ops)).feature_supported = Some(sde_hdcp_2x_client_feature_supported);
            (*((*(data)).ops)).wakeup = Some(sde_hdcp_2x_wakeup);
            (*((*(data)).ops)).force_encryption = Some(sde_hdcp_2x_force_encryption);
            hdcp = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((256u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((256u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut sde_hdcp_2x_ctrl);
            if (!(!(hdcp).is_null())) {
                rc = ((12 as i32)).wrapping_neg();
                break '__lbl_unlock;
            }
            INIT_LIST_HEAD((((&raw mut (*(hdcp)).stream_handles)) as *mut list_head));
            (*(hdcp)).client_data = (*(data)).client_data;
            (*(hdcp)).client_ops = (*(data)).client_ops;
            { let mut __tmp: *mut __anon_rec_8ced87e60761 = (((&raw mut (*(hdcp)).cmd_q)) as *mut __anon_rec_8ced87e60761);
let mut __kfifo: *mut __kfifo = (((&raw mut (*(__tmp)).kfifo)) as *mut __kfifo);
(*(__kfifo)).r#in = (0 as u32);
(*(__kfifo)).out = (0 as u32);
(*(__kfifo)).mask = (((7 as u64)) as u32);
(*(__kfifo)).esize = (((4u64)) as u32);
{ let __lp = ((&raw mut (*(__kfifo)).data)) as *mut *mut core::ffi::c_void; let __v: *mut core::ffi::c_void = (((((&raw mut (*(__tmp)).buf)) as *mut u32)) as *mut core::ffi::c_void); *__lp = __v; __v } };
            {
                __init_waitqueue_head((((&raw mut (*(hdcp)).wait_q)) as *mut wait_queue_head), ((b"&hdcp->wait_q\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
            }
            atomic_set((((&raw mut (*(hdcp)).hdcp_off)) as *mut atomic_t), (1 as i32));
            atomic_set((((&raw mut (*(hdcp)).enable_pending)) as *mut atomic_t), (0 as i32));
            init_completion((((&raw mut (*(hdcp)).response_completion)) as *mut completion));
            (*((*(data)).hdcp_data)) = ((hdcp) as *mut core::ffi::c_void);
            (*(hdcp)).thread = { let mut __k: *mut task_struct = kthread_create_on_node(Some(sde_hdcp_2x_main), ((hdcp) as *mut core::ffi::c_void), ((1 as i32)).wrapping_neg(), ((b"hdcp_2x\0".as_ptr()) as *mut u8));
if (!(__kforge_is_err(((__k) as *const core::ffi::c_void)))) {
    wake_up_process(__k);
}
__k };
            if __kforge_is_err((((*(hdcp)).thread) as *const core::ffi::c_void)) {
                { {
}
_printk(((b"\x013[sde-hdcp-2x] %s: unable to start lib thread\n\0".as_ptr()) as *const u8), ((b"sde_hdcp_2x_register\0".as_ptr()) as *const u8)) };
                rc = ((__kforge_ptr_err((((*(hdcp)).thread) as *const core::ffi::c_void))) as i32);
                (*(hdcp)).thread = (core::ptr::null_mut::<core::ffi::c_void>() as *mut task_struct);
                break '__lbl_error;
            }
            (*(hdcp)).force_encryption = ((0 as i32)) != 0;
            return (0 as i32);
        } // label: error
        kfree(((hdcp) as *const core::ffi::c_void));
        hdcp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hdcp_2x_ctrl);
    } // label: unlock
    return rc;
    0 as i32
}

// source line 1118
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_hdcp_2x_deregister(mut data: *mut core::ffi::c_void) {
    let mut hdcp: *mut sde_hdcp_2x_ctrl = ((data) as *mut sde_hdcp_2x_ctrl);
    if (!(!(hdcp).is_null())) {
        return;
    }
    kthread_stop((*(hdcp)).thread);
    sde_hdcp_2x_disable(((data) as *mut sde_hdcp_2x_ctrl));
    kfree(((hdcp) as *const core::ffi::c_void));
}

