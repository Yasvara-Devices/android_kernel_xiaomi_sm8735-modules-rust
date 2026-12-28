// ===========================================================================
// LAYER 1: Module Core Logic — dfc_qmap
// Source: qcom/opensource/datarmnet/core/dfc_qmap.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_rmnet_core_t13_trace_dfc_client_state_down"]
    fn trace_dfc_client_state_down(idx: i32, from_cb: i32);
    #[link_name = "__kabi_wrap_rmnet_core_t13_trace_dfc_client_state_up"]
    fn trace_dfc_client_state_up(idx: i32, instance: u32, ep_type: u32, iface: u32);
    #[link_name = "__kabi_wrap_rmnet_core_t13_trace_dfc_set_powersave_mode"]
    fn trace_dfc_set_powersave_mode(enable: i32);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut qmap_flow_ind: dfc_flow_status_ind_msg_v01 = unsafe { core::mem::zeroed() };
    pub static mut qmap_tx_ind: dfc_tx_link_status_ind_msg_v01 = unsafe { core::mem::zeroed() };
    pub static mut qmap_dfc_data: *mut dfc_qmi_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dfc_qmi_data);
    pub static mut dfc_config_acked: bool = false;
}
use __globals::qmap_flow_ind;
use __globals::qmap_tx_ind;
use __globals::qmap_dfc_data;
use __globals::dfc_config_acked;

// source line 146
unsafe extern "C" fn dfc_qmap_handle_ind(mut dfc: *mut dfc_qmi_data, mut skb: *mut sk_buff) -> i32 {
    let mut cmd: *mut qmap_dfc_ind = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qmap_dfc_ind);
    '__lbl_done: {
        if (((((*(skb)).len) as u64)) < ((32u64))) {
            return (3 as i32);
        }
        cmd = (((*(skb)).data) as *mut qmap_dfc_ind);
        if (qmap_dfc_ind::__bf_get_tx_info_valid(((cmd) as *const qmap_dfc_ind))) != 0 {
            memset((((((&raw mut (qmap_tx_ind))) as *mut dfc_tx_link_status_ind_msg_v01)) as *mut core::ffi::c_void), (0 as i32), (132u64));
            (qmap_tx_ind).tx_status = qmap_dfc_ind::__bf_get_tx_info(((cmd) as *const qmap_dfc_ind));
            (qmap_tx_ind).bearer_info_valid = (((1 as i32)) as u8);
            (qmap_tx_ind).bearer_info_len = (((1 as i32)) as u8);
            ((*((((&raw mut (qmap_tx_ind).bearer_info)) as *mut dfc_bearer_info_type_v01)).wrapping_offset(((0 as i32)) as isize))).mux_id = ((*(cmd)).hdr).mux_id;
            ((*((((&raw mut (qmap_tx_ind).bearer_info)) as *mut dfc_bearer_info_type_v01)).wrapping_offset(((0 as i32)) as isize))).bearer_id = (*(cmd)).bearer_id;
            dfc_handle_tx_link_status_ind(dfc, (((&raw mut (qmap_tx_ind))) as *mut dfc_tx_link_status_ind_msg_v01));
            break '__lbl_done;
        }
        memset((((((&raw mut (qmap_flow_ind))) as *mut dfc_flow_status_ind_msg_v01)) as *mut core::ffi::c_void), (0 as i32), (776u64));
        (qmap_flow_ind).flow_status_valid = (((1 as i32)) as u8);
        (qmap_flow_ind).flow_status_len = (((1 as i32)) as u8);
        ((*((((&raw mut (qmap_flow_ind).flow_status)) as *mut dfc_flow_status_info_type_v01)).wrapping_offset(((0 as i32)) as isize))).mux_id = ((*(cmd)).hdr).mux_id;
        ((*((((&raw mut (qmap_flow_ind).flow_status)) as *mut dfc_flow_status_info_type_v01)).wrapping_offset(((0 as i32)) as isize))).bearer_id = (*(cmd)).bearer_id;
        ((*((((&raw mut (qmap_flow_ind).flow_status)) as *mut dfc_flow_status_info_type_v01)).wrapping_offset(((0 as i32)) as isize))).num_bytes = __fswab32((*(cmd)).grant);
        ((*((((&raw mut (qmap_flow_ind).flow_status)) as *mut dfc_flow_status_info_type_v01)).wrapping_offset(((0 as i32)) as isize))).seq_num = ((((__fswab16((*(cmd)).seq_num)) as i32)) as u16);
        ((*((((&raw mut (qmap_flow_ind).flow_status)) as *mut dfc_flow_status_info_type_v01)).wrapping_offset(((0 as i32)) as isize))).ll_status = qmap_dfc_ind::__bf_get_ll_status(((cmd) as *const qmap_dfc_ind));
        if (qmap_dfc_ind::__bf_get_rx_bytes_valid(((cmd) as *const qmap_dfc_ind))) != 0 {
            ((*((((&raw mut (qmap_flow_ind).flow_status)) as *mut dfc_flow_status_info_type_v01)).wrapping_offset(((0 as i32)) as isize))).rx_bytes_valid = (((1 as i32)) as u8);
            ((*((((&raw mut (qmap_flow_ind).flow_status)) as *mut dfc_flow_status_info_type_v01)).wrapping_offset(((0 as i32)) as isize))).rx_bytes = __fswab32((*(cmd)).rx_bytes);
        }
        if (qmap_dfc_ind::__bf_get_tcp_bidir(((cmd) as *const qmap_dfc_ind))) != 0 {
            (qmap_flow_ind).ancillary_info_valid = (((1 as i32)) as u8);
            (qmap_flow_ind).ancillary_info_len = (((1 as i32)) as u8);
            ((*((((&raw mut (qmap_flow_ind).ancillary_info)) as *mut dfc_ancillary_info_type_v01)).wrapping_offset(((0 as i32)) as isize))).mux_id = ((*(cmd)).hdr).mux_id;
            ((*((((&raw mut (qmap_flow_ind).ancillary_info)) as *mut dfc_ancillary_info_type_v01)).wrapping_offset(((0 as i32)) as isize))).bearer_id = (*(cmd)).bearer_id;
            ((*((((&raw mut (qmap_flow_ind).ancillary_info)) as *mut dfc_ancillary_info_type_v01)).wrapping_offset(((0 as i32)) as isize))).reserved = (((1 as i32)) as u32);
        }
        dfc_do_burst_flow_control(dfc, (((&raw mut (qmap_flow_ind))) as *mut dfc_flow_status_ind_msg_v01), ((0 as i32)) != 0);
    } // label: done
    return (1 as i32);
    0 as i32
}

// source line 198
unsafe extern "C" fn dfc_qmap_handle_query_resp(mut dfc: *mut dfc_qmi_data, mut skb: *mut sk_buff) -> i32 {
    let mut cmd: *mut qmap_dfc_query_resp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qmap_dfc_query_resp);
    if (((((*(skb)).len) as u64)) < ((28u64))) {
        return ((1 as i32)).wrapping_neg();
    }
    cmd = (((*(skb)).data) as *mut qmap_dfc_query_resp);
    if (qmap_dfc_query_resp::__bf_get_invalid(((cmd) as *const qmap_dfc_query_resp))) != 0 {
        return ((1 as i32)).wrapping_neg();
    }
    memset((((((&raw mut (qmap_flow_ind))) as *mut dfc_flow_status_ind_msg_v01)) as *mut core::ffi::c_void), (0 as i32), (776u64));
    (qmap_flow_ind).flow_status_valid = (((1 as i32)) as u8);
    (qmap_flow_ind).flow_status_len = (((1 as i32)) as u8);
    ((*((((&raw mut (qmap_flow_ind).flow_status)) as *mut dfc_flow_status_info_type_v01)).wrapping_offset(((0 as i32)) as isize))).mux_id = ((*(cmd)).hdr).mux_id;
    ((*((((&raw mut (qmap_flow_ind).flow_status)) as *mut dfc_flow_status_info_type_v01)).wrapping_offset(((0 as i32)) as isize))).bearer_id = (*(cmd)).bearer_id;
    ((*((((&raw mut (qmap_flow_ind).flow_status)) as *mut dfc_flow_status_info_type_v01)).wrapping_offset(((0 as i32)) as isize))).num_bytes = __fswab32((*(cmd)).grant);
    ((*((((&raw mut (qmap_flow_ind).flow_status)) as *mut dfc_flow_status_info_type_v01)).wrapping_offset(((0 as i32)) as isize))).seq_num = (((65535 as i32)) as u16);
    if (qmap_dfc_query_resp::__bf_get_rx_bytes_valid(((cmd) as *const qmap_dfc_query_resp))) != 0 {
        ((*((((&raw mut (qmap_flow_ind).flow_status)) as *mut dfc_flow_status_info_type_v01)).wrapping_offset(((0 as i32)) as isize))).rx_bytes_valid = (((1 as i32)) as u8);
        ((*((((&raw mut (qmap_flow_ind).flow_status)) as *mut dfc_flow_status_info_type_v01)).wrapping_offset(((0 as i32)) as isize))).rx_bytes = __fswab32((*(cmd)).rx_bytes);
    }
    if (qmap_dfc_query_resp::__bf_get_tcp_bidir(((cmd) as *const qmap_dfc_query_resp))) != 0 {
        (qmap_flow_ind).ancillary_info_valid = (((1 as i32)) as u8);
        (qmap_flow_ind).ancillary_info_len = (((1 as i32)) as u8);
        ((*((((&raw mut (qmap_flow_ind).ancillary_info)) as *mut dfc_ancillary_info_type_v01)).wrapping_offset(((0 as i32)) as isize))).mux_id = ((*(cmd)).hdr).mux_id;
        ((*((((&raw mut (qmap_flow_ind).ancillary_info)) as *mut dfc_ancillary_info_type_v01)).wrapping_offset(((0 as i32)) as isize))).bearer_id = (*(cmd)).bearer_id;
        ((*((((&raw mut (qmap_flow_ind).ancillary_info)) as *mut dfc_ancillary_info_type_v01)).wrapping_offset(((0 as i32)) as isize))).reserved = (((1 as i32)) as u32);
    }
    dfc_do_burst_flow_control(dfc, (((&raw mut (qmap_flow_ind))) as *mut dfc_flow_status_ind_msg_v01), ((1 as i32)) != 0);
    return ((1 as i32)).wrapping_neg();
}

// source line 238
unsafe extern "C" fn dfc_qmap_set_end_marker(mut dfc: *mut dfc_qmi_data, mut mux_id: u8, mut bearer_id: u8, mut seq_num: u16, mut tx_id: u32) -> i32 {
    let mut dev: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    let mut qos: *mut qos_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qos_info);
    let mut bearer: *mut rmnet_bearer_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_bearer_map);
    let mut rc: i32 = (1 as i32);
    dev = rmnet_get_rmnet_dev((*(dfc)).rmnet_port, mux_id);
    if (!(!(dev).is_null())) {
        return rc;
    }
    qos = ((rmnet_get_qos_pt(dev)) as *mut qos_info);
    if (!(!(qos).is_null())) {
        return rc;
    }
    spin_lock_bh((((&raw mut (*(qos)).qos_lock)) as *mut spinlock));
    bearer = qmi_rmnet_get_bearer_map(qos, bearer_id);
    if (!(!(bearer).is_null())) {
        spin_unlock_bh((((&raw mut (*(qos)).qos_lock)) as *mut spinlock));
        return rc;
    }
    if (((((((*(bearer)).last_seq) as i32)) == (((seq_num) as i32)))) && (((*(bearer)).grant_size) != 0)) {
        (*(bearer)).ack_req = (((1 as i32)) as u8);
        (*(bearer)).ack_txid = tx_id;
    } else {
        dfc_qmap_send_end_marker_cnf(qos, bearer, seq_num, tx_id);
    }
    spin_unlock_bh((((&raw mut (*(qos)).qos_lock)) as *mut spinlock));
    return ((1 as i32)).wrapping_neg();
}

// source line 274
unsafe extern "C" fn dfc_qmap_handle_end_marker_req(mut dfc: *mut dfc_qmi_data, mut skb: *mut sk_buff) -> i32 {
    let mut cmd: *mut qmap_dfc_end_marker_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qmap_dfc_end_marker_req);
    if (((((*(skb)).len) as u64)) < ((24u64))) {
        return (3 as i32);
    }
    cmd = (((*(skb)).data) as *mut qmap_dfc_end_marker_req);
    return dfc_qmap_set_end_marker(dfc, ((*(cmd)).hdr).mux_id, (*(cmd)).bearer_id, ((((__fswab16((*(cmd)).seq_num)) as i32)) as u16), __fswab32(((*(cmd)).hdr).tx_id));
}

// source line 288
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfc_qmap_cmd_handler(mut skb: *mut sk_buff) -> i32 {
    let mut cmd: *mut qmap_cmd_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qmap_cmd_hdr);
    let mut dfc: *mut dfc_qmi_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dfc_qmi_data);
    let mut rc: i32 = ((1 as i32)).wrapping_neg();
    cmd = (((*(skb)).data) as *mut qmap_cmd_hdr);
    if (((((*(cmd)).cmd_name) as i32)) == ((12 as i32))) {
        if ((((qmap_cmd_hdr::__bf_get_cmd_type(((cmd) as *const qmap_cmd_hdr))) as i32)) != ((1 as i32))) {
            return rc;
        }
    } else {
        if ((((qmap_cmd_hdr::__bf_get_cmd_type(((cmd) as *const qmap_cmd_hdr))) as i32)) != ((0 as i32))) {
            if ((((((qmap_cmd_hdr::__bf_get_cmd_type(((cmd) as *const qmap_cmd_hdr))) as i32)) == ((1 as i32)))) && ((((((*(cmd)).cmd_name) as i32)) == ((10 as i32))))) {
                dfc_config_acked = ((1 as i32)) != 0;
            }
            return rc;
        }
    }
    dfc = { let mut __UNIQUE_ID_rcu_820: *mut dfc_qmi_data = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (qmap_dfc_data))) as *mut *mut dfc_qmi_data)) as *const *mut dfc_qmi_data)) as *const *mut dfc_qmi_data) };
{
}
__UNIQUE_ID_rcu_820 };
    if (((!(!(dfc).is_null()))) || (({ {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(dfc)).restart_state)) as *mut i32)) as *const i32)) as *const i32) }) != 0)) {
        return rc;
    }
    if core::hint::unlikely((!(dfc_config_acked))) {
        dfc_qmap_send_config(dfc);
        dfc_config_acked = ((1 as i32)) != 0;
    }
    match (((((*(cmd)).cmd_name) as i32)) as i128) {
        11 => '__kf_sw_1: {
            rc = dfc_qmap_handle_ind(dfc, skb);
            qmi_rmnet_set_dl_msg_active((*(dfc)).rmnet_port);
            break '__kf_sw_1;
        },
        12 => '__kf_sw_1: {
            rc = dfc_qmap_handle_query_resp(dfc, skb);
            break '__kf_sw_1;
        },
        13 => '__kf_sw_1: {
            rc = dfc_qmap_handle_end_marker_req(dfc, skb);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            if ((((qmap_cmd_hdr::__bf_get_cmd_type(((cmd) as *const qmap_cmd_hdr))) as i32)) == ((0 as i32))) {
                rc = (2 as i32);
            }
        },
    }
    return rc;
}

// source line 338
unsafe extern "C" fn dfc_qmap_send_config(mut data: *mut dfc_qmi_data) {
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut dfc_config: *mut qmap_dfc_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qmap_dfc_config);
    let mut len: u32 = (((28u64)) as u32);
    skb = alloc_skb(len, (2080 as u32));
    if (!(!(skb).is_null())) {
        return;
    }
    (*(skb)).protocol = (((((((63744 as i32)) as u16)) as i32)) as u16);
    dfc_config = ((skb_put(skb, len)) as *mut qmap_dfc_config);
    memset(((dfc_config) as *mut core::ffi::c_void), (0 as i32), ((len) as u64));
    qmap_cmd_hdr::__bf_set_cd_bit((((&raw mut (*(dfc_config)).hdr)) as *mut qmap_cmd_hdr), (((1 as i32)) as u8));
    ((*(dfc_config)).hdr).mux_id = (0 as u8);
    ((*(dfc_config)).hdr).pkt_len = ((((__fswab16(((((((len) as u64)).wrapping_sub((4u64)))) as u16))) as i32)) as u16);
    ((*(dfc_config)).hdr).cmd_name = (((10 as i32)) as u8);
    qmap_cmd_hdr::__bf_set_cmd_type((((&raw mut (*(dfc_config)).hdr)) as *mut qmap_cmd_hdr), (0 as u8));
    ((*(dfc_config)).hdr).tx_id = __fswab32(((rmnet_qmap_next_txid()) as u32));
    (*(dfc_config)).cmd_ver = (((1 as i32)) as u8);
    (*(dfc_config)).cmd_id = (((11 as i32)) as u8);
    qmap_dfc_config::__bf_set_tx_info(((dfc_config) as *mut qmap_dfc_config), (((1 as i32)) as u8));
    (*(dfc_config)).ep_type = __fswab32(((*(data)).svc).ep_type);
    (*(dfc_config)).iface_id = __fswab32(((*(data)).svc).iface_id);
    rmnet_qmap_send(skb, (((255 as i32)) as u8), ((0 as i32)) != 0);
}

// source line 368
unsafe extern "C" fn dfc_qmap_send_query(mut mux_id: u8, mut bearer_id: u8) {
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut dfc_query: *mut qmap_dfc_query = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qmap_dfc_query);
    let mut len: u32 = (((20u64)) as u32);
    skb = alloc_skb(len, (2080 as u32));
    if (!(!(skb).is_null())) {
        return;
    }
    (*(skb)).protocol = (((((((63744 as i32)) as u16)) as i32)) as u16);
    dfc_query = ((skb_put(skb, len)) as *mut qmap_dfc_query);
    memset(((dfc_query) as *mut core::ffi::c_void), (0 as i32), ((len) as u64));
    qmap_cmd_hdr::__bf_set_cd_bit((((&raw mut (*(dfc_query)).hdr)) as *mut qmap_cmd_hdr), (((1 as i32)) as u8));
    ((*(dfc_query)).hdr).mux_id = mux_id;
    ((*(dfc_query)).hdr).pkt_len = ((((__fswab16(((((((len) as u64)).wrapping_sub((4u64)))) as u16))) as i32)) as u16);
    ((*(dfc_query)).hdr).cmd_name = (((12 as i32)) as u8);
    qmap_cmd_hdr::__bf_set_cmd_type((((&raw mut (*(dfc_query)).hdr)) as *mut qmap_cmd_hdr), (0 as u8));
    ((*(dfc_query)).hdr).tx_id = __fswab32(((rmnet_qmap_next_txid()) as u32));
    (*(dfc_query)).cmd_ver = (((1 as i32)) as u8);
    (*(dfc_query)).bearer_id = bearer_id;
    rmnet_qmap_send(skb, (((255 as i32)) as u8), ((0 as i32)) != 0);
}

// source line 395
unsafe extern "C" fn dfc_qmap_send_end_marker_cnf(mut qos: *mut qos_info, mut bearer: *mut rmnet_bearer_map, mut seq: u16, mut tx_id: u32) {
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut em_cnf: *mut qmapv5_dfc_end_marker_cnf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qmapv5_dfc_end_marker_cnf);
    let mut len: u32 = (((28u64)) as u32);
    skb = alloc_skb(len, (2080 as u32));
    if (!(!(skb).is_null())) {
        return;
    }
    em_cnf = ((skb_put(skb, len)) as *mut qmapv5_dfc_end_marker_cnf);
    memset(((em_cnf) as *mut core::ffi::c_void), (0 as i32), ((len) as u64));
    qmapv5_cmd_hdr::__bf_set_cd_bit((((&raw mut (*(em_cnf)).hdr)) as *mut qmapv5_cmd_hdr), (((1 as i32)) as u8));
    qmapv5_cmd_hdr::__bf_set_next_hdr((((&raw mut (*(em_cnf)).hdr)) as *mut qmapv5_cmd_hdr), (((1 as i32)) as u8));
    ((*(em_cnf)).hdr).mux_id = (*(qos)).mux_id;
    ((*(em_cnf)).hdr).pkt_len = ((((__fswab16(((((((len) as u64)).wrapping_sub((8 as u64)))) as u16))) as i32)) as u16);
    rmnet_map_v5_csum_header::__bf_set_header_type((((&raw mut ((*(em_cnf)).hdr).csum_hdr)) as *mut rmnet_map_v5_csum_header), (((2 as i32)) as u8));
    ((*(em_cnf)).hdr).cmd_name = (((13 as i32)) as u8);
    qmapv5_cmd_hdr::__bf_set_cmd_type((((&raw mut (*(em_cnf)).hdr)) as *mut qmapv5_cmd_hdr), (((1 as i32)) as u8));
    ((*(em_cnf)).hdr).tx_id = __fswab32(tx_id);
    (*(em_cnf)).cmd_ver = (((1 as i32)) as u8);
    (*(em_cnf)).bearer_id = (*(bearer)).bearer_id;
    (*(em_cnf)).seq_num = ((((__fswab16(seq)) as i32)) as u16);
    rmnet_qmap_send(skb, ((*(bearer)).ch_switch).current_ch, ((1 as i32)) != 0);
}

// source line 428
unsafe extern "C" fn dfc_qmap_send_powersave(mut enable: u8, mut num_bearers: u8, mut bearer_id: *mut u8) -> i32 {
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut dfc_powersave: *mut qmap_dfc_powersave_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qmap_dfc_powersave_req);
    let mut len: u32 = (((60u64)) as u32);
    let mut dfc: *mut dfc_qmi_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dfc_qmi_data);
    let mut ep_type: u32 = (0 as u32);
    let mut iface_id: u32 = (0 as u32);
    rcu_read_lock();
    dfc = { let mut __UNIQUE_ID_rcu_823: *mut dfc_qmi_data = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (qmap_dfc_data))) as *mut *mut dfc_qmi_data)) as *const *mut dfc_qmi_data)) as *const *mut dfc_qmi_data) };
{
}
__UNIQUE_ID_rcu_823 };
    if !(dfc).is_null() {
        ep_type = ((*(dfc)).svc).ep_type;
        iface_id = ((*(dfc)).svc).iface_id;
    } else {
        rcu_read_unlock();
        return ((22 as i32)).wrapping_neg();
    }
    rcu_read_unlock();
    skb = alloc_skb(len, (2080 as u32));
    if (!(!(skb).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(skb)).protocol = (((((((63744 as i32)) as u16)) as i32)) as u16);
    dfc_powersave = ((skb_put(skb, len)) as *mut qmap_dfc_powersave_req);
    memset(((dfc_powersave) as *mut core::ffi::c_void), (0 as i32), ((len) as u64));
    qmap_cmd_hdr::__bf_set_cd_bit((((&raw mut (*(dfc_powersave)).hdr)) as *mut qmap_cmd_hdr), (((1 as i32)) as u8));
    ((*(dfc_powersave)).hdr).mux_id = (0 as u8);
    ((*(dfc_powersave)).hdr).pkt_len = ((((__fswab16(((((((len) as u64)).wrapping_sub((4u64)))) as u16))) as i32)) as u16);
    ((*(dfc_powersave)).hdr).cmd_name = (((14 as i32)) as u8);
    qmap_cmd_hdr::__bf_set_cmd_type((((&raw mut (*(dfc_powersave)).hdr)) as *mut qmap_cmd_hdr), (0 as u8));
    ((*(dfc_powersave)).hdr).tx_id = __fswab32(((rmnet_qmap_next_txid()) as u32));
    (*(dfc_powersave)).cmd_ver = (((3 as i32)) as u8);
    qmap_dfc_powersave_req::__bf_set_mode(((dfc_powersave) as *mut qmap_dfc_powersave_req), (((if (((enable) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) as u8));
    if (((((enable) as i32)) != 0) && ((((num_bearers) as i32)) != 0)) {
        if core::hint::unlikely(((((num_bearers) as i32)) > ((32 as i32)))) {
            num_bearers = (((32 as i32)) as u8);
        }
        qmap_dfc_powersave_req::__bf_set_allow(((dfc_powersave) as *mut qmap_dfc_powersave_req), (((1 as i32)) as u8));
        qmap_dfc_powersave_req::__bf_set_autoshut(((dfc_powersave) as *mut qmap_dfc_powersave_req), (((1 as i32)) as u8));
        (*(dfc_powersave)).num_bearers = num_bearers;
        memcpy((((((&raw mut (*(dfc_powersave)).bearer_id)) as *mut u8)) as *mut core::ffi::c_void), ((bearer_id) as *const core::ffi::c_void), ((num_bearers) as u64));
    }
    (*(dfc_powersave)).ep_type = __fswab32(ep_type);
    (*(dfc_powersave)).iface_id = __fswab32(iface_id);
    return rmnet_qmap_send(skb, (((255 as i32)) as u8), ((0 as i32)) != 0);
}

// source line 481
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfc_qmap_set_powersave(mut enable: u8, mut num_bearers: u8, mut bearer_id: *mut u8) -> i32 {
    trace_dfc_set_powersave_mode(((enable) as i32));
    return dfc_qmap_send_powersave(enable, num_bearers, bearer_id);
}

// source line 487
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfc_qmap_send_ack(mut qos: *mut qos_info, mut bearer_id: u8, mut seq: u16, mut r#type: u8) {
    let mut bearer: *mut rmnet_bearer_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_bearer_map);
    if ((((r#type) as i32)) == ((1 as i32))) {
        bearer = qmi_rmnet_get_bearer_map(qos, bearer_id);
        if !(bearer).is_null() {
            dfc_qmap_send_end_marker_cnf(qos, bearer, seq, (*(bearer)).ack_txid);
        }
    } else {
        if ((((r#type) as i32)) == ((2 as i32))) {
            dfc_qmap_send_query((*(qos)).mux_id, bearer_id);
        }
    }
}

// source line 501
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfc_qmap_client_init(mut port: *mut core::ffi::c_void, mut index: i32, mut psvc: *mut svc_info, mut qmi: *mut qmi_info) -> i32 {
    let mut data: *mut dfc_qmi_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dfc_qmi_data);
    if (((!(!(port).is_null()))) || ((!(!(qmi).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    data = { let mut __UNIQUE_ID_rcu_825: *mut dfc_qmi_data = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (qmap_dfc_data))) as *mut *mut dfc_qmi_data)) as *const *mut dfc_qmi_data)) as *const *mut dfc_qmi_data) };
{
}
__UNIQUE_ID_rcu_825 };
    if !(data).is_null() {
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
    memcpy((((((&raw mut (*(data)).svc)) as *mut svc_info)) as *mut core::ffi::c_void), ((psvc) as *const core::ffi::c_void), (12u64));
    (*((((&raw mut (*(qmi)).dfc_clients)) as *mut *mut core::ffi::c_void)).wrapping_offset((index) as isize)) = ((data) as *mut core::ffi::c_void);
    { let mut _r_a_p__v: u64 = ((data) as u64);
{
    {
    }
    {
        let mut __p: *mut *mut dfc_qmi_data = (((&raw mut (qmap_dfc_data))) as *mut *mut dfc_qmi_data);
        let mut __u: __anon_rec_73333a061ad6 = { let mut __init: __anon_rec_73333a061ad6 = core::mem::zeroed();
__init.__val = ((_r_a_p__v) as *mut dfc_qmi_data);
__init };
        {
            {
            }
        }
        kasan_check_write(((__p) as *const core::ffi::c_void), (((8u64)) as u32));
        {
            __kabi_asm_rmnet_core_dfc_qmap_14(((__p) as *mut (*mut core::ffi::c_void)), (*((((((&raw mut (__u).__c)) as *mut u8)) as *mut u64))));
        }
    }
}
 };
    rmnet_qmap_init(port);
    trace_dfc_client_state_up((*(data)).index, ((*(data)).svc).instance, ((*(data)).svc).ep_type, ((*(data)).svc).iface_id);
    { {
}
_printk(((b"\x016DFC QMAP init\n\0".as_ptr()) as *const u8)) };
    if ((*(qmi)).ps_ext) != 0 {
        dfc_config_acked = ((1 as i32)) != 0;
    } else {
        dfc_config_acked = ((0 as i32)) != 0;
        dfc_qmap_send_config(data);
    }
    return (0 as i32);
}

// source line 544
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfc_qmap_client_exit(mut dfc_data: *mut core::ffi::c_void) {
    let mut data: *mut dfc_qmi_data = ((dfc_data) as *mut dfc_qmi_data);
    if (!(!(data).is_null())) {
        { {
}
_printk(((b"\x013%s() data is null\n\0".as_ptr()) as *const u8), ((b"dfc_qmap_client_exit\0".as_ptr()) as *const u8)) };
        return;
    }
    trace_dfc_client_state_down((*(data)).index, (0 as i32));
    rmnet_qmap_exit();
    {
        {
            {
            }
        }
        {
            core::ptr::write_volatile(((((((&raw mut (*(data)).restart_state)) as *mut i32)) as *mut i32)) as *mut i32, (1 as i32));
        }
    }
    { {
    {
        {
        }
    }
    {
        core::ptr::write_volatile(((((((&raw mut (qmap_dfc_data))) as *mut *mut dfc_qmi_data)) as *mut *mut dfc_qmi_data)) as *mut *mut dfc_qmi_data, (((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *mut dfc_qmi_data));
    }
}
 };
    synchronize_rcu();
    kfree(((data) as *const core::ffi::c_void));
    { {
}
_printk(((b"\x016DFC QMAP exit\n\0".as_ptr()) as *const u8)) };
}

