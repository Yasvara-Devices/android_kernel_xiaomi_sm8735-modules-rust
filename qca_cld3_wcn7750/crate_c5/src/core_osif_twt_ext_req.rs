// ===========================================================================
// LAYER 1: Module Core Logic — osif_twt_ext_req
// Source: qcom/opensource/wlan/qcacld-3.0/os_if/twt/src/osif_twt_ext_req.c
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
    pub static qca_wlan_vendor_twt_add_dialog_policy: [nla_policy; 33] = unsafe { { let mut __init: [nla_policy; 33] = core::mem::zeroed();
__init[6].r#type = (((1 as i32)) as u8);
__init[1].r#type = (((6 as i32)) as u8);
__init[2].r#type = (((1 as i32)) as u8);
__init[3].r#type = (((6 as i32)) as u8);
__init[5].r#type = (((1 as i32)) as u8);
__init[4].r#type = (((1 as i32)) as u8);
__init[7].r#type = (((6 as i32)) as u8);
__init[8].r#type = (((3 as i32)) as u8);
__init[9].r#type = (((3 as i32)) as u8);
__init[10].r#type = (((3 as i32)) as u8);
__init[18].r#type = (((3 as i32)) as u8);
__init[19].r#type = (((3 as i32)) as u8);
__init[16].r#type = (((3 as i32)) as u8);
__init[17].r#type = (((3 as i32)) as u8);
__init[21].r#type = (((3 as i32)) as u8);
__init[15].r#type = (((11 as i32)) as u8);
__init[15].validation_type = (((1 as i32)) as u8);
nla_policy::__fld_set_min(&raw mut __init[15], (((6 as i32)) as i16));
nla_policy::__fld_set_max(&raw mut __init[15], (((6 as i32)) as i16));
__init[22].r#type = (((1 as i32)) as u8);
__init[23].r#type = (((1 as i32)) as u8);
__init[24].r#type = (((1 as i32)) as u8);
__init[13].r#type = (((4 as i32)) as u8);
__init[26].r#type = (((3 as i32)) as u8);
__init[25].r#type = (((1 as i32)) as u8);
__init } };
    pub static qca_wlan_vendor_twt_resume_dialog_policy: [nla_policy; 6] = unsafe { { let mut __init: [nla_policy; 6] = core::mem::zeroed();
__init[3].r#type = (((1 as i32)) as u8);
__init[1].r#type = (((1 as i32)) as u8);
__init[2].r#type = (((3 as i32)) as u8);
__init[4].r#type = (((3 as i32)) as u8);
__init } };
    pub static qca_wlan_vendor_twt_nudge_dialog_policy: [nla_policy; 7] = unsafe { { let mut __init: [nla_policy; 7] = core::mem::zeroed();
__init[1].r#type = (((1 as i32)) as u8);
__init[2].r#type = (((3 as i32)) as u8);
__init[3].r#type = (((3 as i32)) as u8);
__init[4].r#type = (((11 as i32)) as u8);
__init[4].validation_type = (((1 as i32)) as u8);
nla_policy::__fld_set_min(&raw mut __init[4], (((6 as i32)) as i16));
nla_policy::__fld_set_max(&raw mut __init[4], (((6 as i32)) as i16));
__init[6].r#type = (((14 as i32)) as u8);
__init } };
    pub static qca_wlan_vendor_twt_set_param_policy: [nla_policy; 3] = unsafe { { let mut __init: [nla_policy; 3] = core::mem::zeroed();
__init[1].r#type = (((1 as i32)) as u8);
__init[2].r#type = (((6 as i32)) as u8);
__init } };
    pub static qca_wlan_vendor_twt_stats_dialog_policy: [nla_policy; 15] = unsafe { { let mut __init: [nla_policy; 15] = core::mem::zeroed();
__init[1].r#type = (((1 as i32)) as u8);
__init } };
}
use __globals::qca_wlan_vendor_twt_add_dialog_policy;
use __globals::qca_wlan_vendor_twt_resume_dialog_policy;
use __globals::qca_wlan_vendor_twt_nudge_dialog_policy;
use __globals::qca_wlan_vendor_twt_set_param_policy;
use __globals::qca_wlan_vendor_twt_stats_dialog_policy;

// source line 107
unsafe extern "C" fn osif_twt_setup_conc_allowed(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut vdev_id: u8 = wlan_vdev_get_id(vdev);
    return (!((((((policy_mgr_current_concurrency_is_mcc(psoc)) as i32)) != 0) || ((((policy_mgr_is_scc_with_this_vdev_id(psoc, vdev_id)) as i32)) != 0))));
}

// source line 116
unsafe extern "C" fn osif_is_twt_command_allowed(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut cmd: u32) -> i32 {
    let mut mode: u32 = wlan_vdev_mlme_get_opmode(vdev);
    let mut vdev_id: u8 = wlan_vdev_get_id(vdev);
    if ((((mode) == ((((3 as i32)) as u32)))) || (((mode) == ((((1 as i32)) as u32))))) {
        return (0 as i32);
    }
    if ((((mode) != ((0 as u32)))) && (((mode) != ((((2 as i32)) as u32))))) {
        return ((95 as i32)).wrapping_neg();
    }
    if (!(wlan_cm_is_vdev_connected(vdev))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Not associated!, vdev %d mode %d\0".as_ptr()) as *const u8), ((b"osif_is_twt_command_allowed\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), mode);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((11 as i32)).wrapping_neg();
    }
    if wlan_cm_host_roam_in_progress(psoc, vdev_id) {
        return ((16 as i32)).wrapping_neg();
    }
    if (wlan_get_vdev_status(vdev)) != 0 {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev:%d Scan in progress\0".as_ptr()) as *const u8), ((b"osif_is_twt_command_allowed\0".as_ptr()) as *const u8), ((vdev_id) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((16 as i32)).wrapping_neg();
    }
    if ((((cmd) == ((((1 as i32)) as u32)))) && ((!(osif_twt_setup_conc_allowed(psoc, vdev))))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TWT setup reject: SCC or MCC concurrency exists\0".as_ptr()) as *const u8), ((b"osif_is_twt_command_allowed\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((11 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 161
unsafe extern "C" fn osif_twt_setup_req_type_to_cmd(mut req_type: u8, mut twt_cmd: *mut u32) -> u32 {
    if ((((req_type) as i32)) == ((1 as i32))) {
        (*(twt_cmd)) = (0 as u32);
    } else {
        if ((((req_type) as i32)) == ((2 as i32))) {
            (*(twt_cmd)) = (((1 as i32)) as u32);
        } else {
            if ((((req_type) as i32)) == ((3 as i32))) {
                (*(twt_cmd)) = (((2 as i32)) as u32);
            } else {
                { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid TWT_SETUP_REQ_TYPE %d\0".as_ptr()) as *const u8), ((b"osif_twt_setup_req_type_to_cmd\0".as_ptr()) as *const u8), ((req_type) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                return (((4 as i32)) as u32);
            }
        }
    }
    return (0 as u32);
}

// source line 187
unsafe extern "C" fn osif_twt_parse_add_dialog_attrs(mut tb: *mut *mut nlattr, mut params: *mut twt_add_dialog_param) -> i32 {
    let mut wake_intvl_exp: u32 = 0 as u32;
    let mut result: u32 = 0 as u32;
    let mut cmd_id: i32 = 0 as i32;
    let mut qdf_status: u32 = 0 as u32;
    cmd_id = (5 as i32);
    if !((*(tb).wrapping_offset((cmd_id) as isize))).is_null() {
        (*(params)).dialog_id = ((nla_get_u8((((*(tb).wrapping_offset((cmd_id) as isize))) as *const nlattr))) as u32);
        if (((*(params)).dialog_id) > ((((254 as i32)) as u32))) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Flow id (%u) invalid\0".as_ptr()) as *const u8), ((b"osif_twt_parse_add_dialog_attrs\0".as_ptr()) as *const u8), (*(params)).dialog_id);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return ((22 as i32)).wrapping_neg();
        }
    } else {
        (*(params)).dialog_id = (0 as u32);
        __qdf_trace_noop((((72 as i32)) as u32), ((b"TWT_SETUP_FLOW_ID not specified. set to zero\0".as_ptr()) as *const u8));
    }
    cmd_id = (6 as i32);
    if (!(!((*(tb).wrapping_offset((cmd_id) as isize))).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TWT_SETUP_WAKE_INTVL_EXP is must\0".as_ptr()) as *const u8), ((b"osif_twt_parse_add_dialog_attrs\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((22 as i32)).wrapping_neg();
    }
    wake_intvl_exp = ((nla_get_u8((((*(tb).wrapping_offset((cmd_id) as isize))) as *const nlattr))) as u32);
    if ((wake_intvl_exp) > ((((31 as i32)) as u32))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wake_intvl_exp %u > %u\0".as_ptr()) as *const u8), ((b"osif_twt_parse_add_dialog_attrs\0".as_ptr()) as *const u8), wake_intvl_exp, (31 as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((22 as i32)).wrapping_neg();
    }
    cmd_id = (1 as i32);
    twt_add_dialog_param::__bf_set_flag_bcast(((params) as *mut twt_add_dialog_param), ((nla_get_flag((((*(tb).wrapping_offset((cmd_id) as isize))) as *const nlattr))) as u32));
    cmd_id = (22 as i32);
    if !((*(tb).wrapping_offset((cmd_id) as isize))).is_null() {
        (*(params)).dialog_id = ((nla_get_u8((((*(tb).wrapping_offset((cmd_id) as isize))) as *const nlattr))) as u32);
        __qdf_trace_noop((((72 as i32)) as u32), ((b"TWT_SETUP_BCAST_ID %d\0".as_ptr()) as *const u8), (*(params)).dialog_id);
    }
    cmd_id = (23 as i32);
    if !((*(tb).wrapping_offset((cmd_id) as isize))).is_null() {
        twt_add_dialog_param::__bf_set_b_twt_recommendation(((params) as *mut twt_add_dialog_param), ((nla_get_u8((((*(tb).wrapping_offset((cmd_id) as isize))) as *const nlattr))) as u32));
        __qdf_trace_noop((((72 as i32)) as u32), ((b"TWT_SETUP_BCAST_RECOMM %d\0".as_ptr()) as *const u8), ((twt_add_dialog_param::__bf_get_b_twt_recommendation(((params) as *const twt_add_dialog_param))) as i32));
    }
    cmd_id = (24 as i32);
    if !((*(tb).wrapping_offset((cmd_id) as isize))).is_null() {
        twt_add_dialog_param::__bf_set_b_twt_persistence(((params) as *mut twt_add_dialog_param), ((nla_get_u8((((*(tb).wrapping_offset((cmd_id) as isize))) as *const nlattr))) as u32));
        __qdf_trace_noop((((72 as i32)) as u32), ((b"TWT_SETUP_BCAST_PERSIS %d\0".as_ptr()) as *const u8), ((twt_add_dialog_param::__bf_get_b_twt_persistence(((params) as *const twt_add_dialog_param))) as i32));
    }
    cmd_id = (2 as i32);
    if (!(!((*(tb).wrapping_offset((cmd_id) as isize))).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TWT_SETUP_REQ_TYPE is must\0".as_ptr()) as *const u8), ((b"osif_twt_parse_add_dialog_attrs\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((22 as i32)).wrapping_neg();
    }
    qdf_status = osif_twt_setup_req_type_to_cmd(nla_get_u8((((*(tb).wrapping_offset((cmd_id) as isize))) as *const nlattr)), (((&raw mut (*(params)).twt_cmd)) as *mut u32));
    if (((0 as u32)) != (qdf_status)) {
        return qdf_status_to_os_return(qdf_status);
    }
    cmd_id = (3 as i32);
    twt_add_dialog_param::__bf_set_flag_trigger(((params) as *mut twt_add_dialog_param), ((nla_get_flag((((*(tb).wrapping_offset((cmd_id) as isize))) as *const nlattr))) as u32));
    cmd_id = (4 as i32);
    if (!(!((*(tb).wrapping_offset((cmd_id) as isize))).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TWT_SETUP_FLOW_TYPE is must\0".as_ptr()) as *const u8), ((b"osif_twt_parse_add_dialog_attrs\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((22 as i32)).wrapping_neg();
    }
    twt_add_dialog_param::__bf_set_flag_flow_type(((params) as *mut twt_add_dialog_param), ((nla_get_u8((((*(tb).wrapping_offset((cmd_id) as isize))) as *const nlattr))) as u32));
    if ((((((twt_add_dialog_param::__bf_get_flag_flow_type(((params) as *const twt_add_dialog_param))) as i32)) != ((0 as i32)))) && (((((twt_add_dialog_param::__bf_get_flag_flow_type(((params) as *const twt_add_dialog_param))) as i32)) != ((1 as i32))))) {
        return ((22 as i32)).wrapping_neg();
    }
    cmd_id = (7 as i32);
    twt_add_dialog_param::__bf_set_flag_protection(((params) as *mut twt_add_dialog_param), ((nla_get_flag((((*(tb).wrapping_offset((cmd_id) as isize))) as *const nlattr))) as u32));
    cmd_id = (8 as i32);
    if !((*(tb).wrapping_offset((cmd_id) as isize))).is_null() {
        (*(params)).sp_offset_us = nla_get_u32((((*(tb).wrapping_offset((cmd_id) as isize))) as *const nlattr));
    }
    cmd_id = (9 as i32);
    if (!(!((*(tb).wrapping_offset((cmd_id) as isize))).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TWT_SETUP_WAKE_DURATION is must\0".as_ptr()) as *const u8), ((b"osif_twt_parse_add_dialog_attrs\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((22 as i32)).wrapping_neg();
    }
    (*(params)).wake_dura_us = (((((256 as i32)) as u32)).wrapping_mul(nla_get_u32((((*(tb).wrapping_offset((cmd_id) as isize))) as *const nlattr))));
    if (((*(params)).wake_dura_us) > ((((65535 as i32)) as u32))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wake_dura_us %u\0".as_ptr()) as *const u8), ((b"osif_twt_parse_add_dialog_attrs\0".as_ptr()) as *const u8), (*(params)).wake_dura_us);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((22 as i32)).wrapping_neg();
    }
    cmd_id = (18 as i32);
    if !((*(tb).wrapping_offset((cmd_id) as isize))).is_null() {
        (*(params)).min_wake_dura_us = nla_get_u32((((*(tb).wrapping_offset((cmd_id) as isize))) as *const nlattr));
    }
    cmd_id = (19 as i32);
    if !((*(tb).wrapping_offset((cmd_id) as isize))).is_null() {
        (*(params)).max_wake_dura_us = nla_get_u32((((*(tb).wrapping_offset((cmd_id) as isize))) as *const nlattr));
    }
    if (((*(params)).min_wake_dura_us) > ((*(params)).max_wake_dura_us)) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wake duration range min:%d max:%d. Reset to zero\0".as_ptr()) as *const u8), ((b"osif_twt_parse_add_dialog_attrs\0".as_ptr()) as *const u8), (*(params)).min_wake_dura_us, (*(params)).max_wake_dura_us);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        (*(params)).min_wake_dura_us = (0 as u32);
        (*(params)).max_wake_dura_us = (0 as u32);
    }
    cmd_id = (10 as i32);
    if (!(!((*(tb).wrapping_offset((cmd_id) as isize))).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: SETUP_WAKE_INTVL_MANTISSA is must\0".as_ptr()) as *const u8), ((b"osif_twt_parse_add_dialog_attrs\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((22 as i32)).wrapping_neg();
    }
    (*(params)).wake_intvl_mantis = nla_get_u32((((*(tb).wrapping_offset((cmd_id) as isize))) as *const nlattr));
    cmd_id = (21 as i32);
    if !((*(tb).wrapping_offset((cmd_id) as isize))).is_null() {
        (*(params)).wake_intvl_mantis = nla_get_u32((((*(tb).wrapping_offset((cmd_id) as isize))) as *const nlattr));
    }
    if (((*(params)).wake_intvl_mantis) > ((((65535 as i32)) as u32))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wake_intvl_mantis %u\0".as_ptr()) as *const u8), ((b"osif_twt_parse_add_dialog_attrs\0".as_ptr()) as *const u8), (*(params)).wake_intvl_mantis);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((22 as i32)).wrapping_neg();
    }
    if (((wake_intvl_exp) != 0) && (((*(params)).wake_intvl_mantis) != 0)) {
        result = (((((2 as i32)) << ((((wake_intvl_exp).wrapping_sub((((1 as i32)) as u32)))) as u32))) as u32);
        if ((result) > ({ let __a: u32 = (!((0 as u32))); let __b: u32 = (*(params)).wake_intvl_mantis; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid exp %d mantissa %d\0".as_ptr()) as *const u8), ((b"osif_twt_parse_add_dialog_attrs\0".as_ptr()) as *const u8), wake_intvl_exp, (*(params)).wake_intvl_mantis);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return ((22 as i32)).wrapping_neg();
        }
        (*(params)).wake_intvl_us = (((*(params)).wake_intvl_mantis).wrapping_mul(result));
    } else {
        (*(params)).wake_intvl_us = (*(params)).wake_intvl_mantis;
    }
    cmd_id = (16 as i32);
    if !((*(tb).wrapping_offset((cmd_id) as isize))).is_null() {
        (*(params)).min_wake_intvl_us = nla_get_u32((((*(tb).wrapping_offset((cmd_id) as isize))) as *const nlattr));
    }
    cmd_id = (17 as i32);
    if !((*(tb).wrapping_offset((cmd_id) as isize))).is_null() {
        (*(params)).max_wake_intvl_us = nla_get_u32((((*(tb).wrapping_offset((cmd_id) as isize))) as *const nlattr));
    }
    if (((*(params)).min_wake_intvl_us) > ((*(params)).max_wake_intvl_us)) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wake intvl range min:%d max:%d. Reset to zero\0".as_ptr()) as *const u8), ((b"osif_twt_parse_add_dialog_attrs\0".as_ptr()) as *const u8), (*(params)).min_wake_intvl_us, (*(params)).max_wake_intvl_us);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        (*(params)).min_wake_dura_us = (0 as u32);
        (*(params)).max_wake_dura_us = (0 as u32);
    }
    cmd_id = (13 as i32);
    if !((*(tb).wrapping_offset((cmd_id) as isize))).is_null() {
        (*(params)).wake_time_tsf = nla_get_u64((((*(tb).wrapping_offset((cmd_id) as isize))) as *const nlattr));
    } else {
        (*(params)).wake_time_tsf = (0 as u64);
    }
    cmd_id = (26 as i32);
    if !((*(tb).wrapping_offset((cmd_id) as isize))).is_null() {
        (*(params)).announce_timeout_us = nla_get_u32((((*(tb).wrapping_offset((cmd_id) as isize))) as *const nlattr));
    } else {
        (*(params)).announce_timeout_us = (0 as u32);
    }
    __qdf_trace_noop((((72 as i32)) as u32), ((b"twt: dialog_id %d, vdev %d, wake intvl_us %d, min %d, max %d, mantis %d\0".as_ptr()) as *const u8), (*(params)).dialog_id, (*(params)).vdev_id, (*(params)).wake_intvl_us, (*(params)).min_wake_intvl_us, (*(params)).max_wake_intvl_us, (*(params)).wake_intvl_mantis);
    __qdf_trace_noop((((72 as i32)) as u32), ((b"twt: wake dura %d, min %d, max %d, sp_offset %d, cmd %d\0".as_ptr()) as *const u8), (*(params)).wake_dura_us, (*(params)).min_wake_dura_us, (*(params)).max_wake_dura_us, (*(params)).sp_offset_us, (*(params)).twt_cmd);
    __qdf_trace_noop((((72 as i32)) as u32), ((b"twt: bcast %d, trigger %d, flow_type %d, prot %d wake_tsf 0x%llx\0".as_ptr()) as *const u8), ((twt_add_dialog_param::__bf_get_flag_bcast(((params) as *const twt_add_dialog_param))) as i32), ((twt_add_dialog_param::__bf_get_flag_trigger(((params) as *const twt_add_dialog_param))) as i32), ((twt_add_dialog_param::__bf_get_flag_flow_type(((params) as *const twt_add_dialog_param))) as i32), ((twt_add_dialog_param::__bf_get_flag_protection(((params) as *const twt_add_dialog_param))) as i32), (*(params)).wake_time_tsf);
    __qdf_trace_noop((((72 as i32)) as u32), ((b"twt: announce timeout(in us) %u\0".as_ptr()) as *const u8), (*(params)).announce_timeout_us);
    return (0 as i32);
}

// source line 395
unsafe extern "C" fn osif_twt_parse_del_dialog_attrs(mut tb: *mut *mut nlattr, mut params: *mut twt_del_dialog_param) -> i32 {
    let mut cmd_id: i32 = (5 as i32);
    if !((*(tb).wrapping_offset((cmd_id) as isize))).is_null() {
        (*(params)).dialog_id = ((nla_get_u8((((*(tb).wrapping_offset((cmd_id) as isize))) as *const nlattr))) as u32);
    } else {
        (*(params)).dialog_id = (0 as u32);
        __qdf_trace_noop((((72 as i32)) as u32), ((b"TWT_TERMINATE_FLOW_ID not specified. set to zero\0".as_ptr()) as *const u8));
    }
    cmd_id = (22 as i32);
    if !((*(tb).wrapping_offset((cmd_id) as isize))).is_null() {
        (*(params)).dialog_id = ((nla_get_u8((((*(tb).wrapping_offset((cmd_id) as isize))) as *const nlattr))) as u32);
        __qdf_trace_noop((((72 as i32)) as u32), ((b"TWT_SETUP_BCAST_ID %d\0".as_ptr()) as *const u8), (*(params)).dialog_id);
    }
    __qdf_trace_noop((((72 as i32)) as u32), ((b"twt: dialog_id %d vdev %d peer mac_addr %pM\0".as_ptr()) as *const u8), (*(params)).dialog_id, (*(params)).vdev_id, (((&raw mut ((*(params)).peer_macaddr).bytes)) as *mut u8));
    return (0 as i32);
}

// source line 421
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_fill_peer_macaddr(mut vdev: *mut wlan_objmgr_vdev, mut mac_addr: *mut u8) -> i32 {
    let mut peer: *mut wlan_objmgr_peer = wlan_objmgr_vdev_try_get_bsspeer(vdev, (((94 as i32)) as u32));
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer is null\0".as_ptr()) as *const u8), ((b"osif_fill_peer_macaddr\0".as_ptr()) as *const u8));
        return ((11 as i32)).wrapping_neg();
    }
    wlan_peer_obj_lock(peer);
    qdf_mem_copy(((mac_addr) as *mut core::ffi::c_void), ((wlan_peer_get_macaddr(peer)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    wlan_peer_obj_unlock(peer);
    wlan_objmgr_peer_release_ref(peer, (((94 as i32)) as u32));
    return (0 as i32);
}

// source line 447
unsafe extern "C" fn osif_twt_ack_wait_response(mut psoc: *mut wlan_objmgr_psoc, mut request: *mut osif_request, mut twt_cmd: i32) -> u32 {
    let mut ack_priv: *mut twt_ack_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut twt_ack_context);
    let mut ret: i32 = (0 as i32);
    let mut twt_ack_cap: bool = false;
    ucfg_twt_get_twt_ack_supported(psoc, (((&raw mut (twt_ack_cap))) as *mut bool));
    if (!(twt_ack_cap)) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TWT ack is not supported. No need to wait\0".as_ptr()) as *const u8), ((b"osif_twt_ack_wait_response\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    ack_priv = ((osif_request_priv(request)) as *mut twt_ack_context);
    (*(ack_priv)).twt_cmd_ack = ((twt_cmd) as u32);
    ret = osif_request_wait_for_response(request);
    if (ret) != 0 {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TWT ack response timed out\0".as_ptr()) as *const u8), ((b"osif_twt_ack_wait_response\0".as_ptr()) as *const u8));
        return (((15 as i32)) as u32);
    }
    __qdf_trace_noop((((72 as i32)) as u32), ((b"TWT ack info: vdev_id %d dialog_id %d twt_cmd %d status %d peer_macaddr %pM\0".as_ptr()) as *const u8), (*(ack_priv)).vdev_id, (*(ack_priv)).dialog_id, (*(ack_priv)).twt_cmd_ack, (*(ack_priv)).status, (((&raw mut ((*(ack_priv)).peer_macaddr).bytes)) as *mut u8));
    return (0 as u32);
}

// source line 479
unsafe extern "C" fn osif_send_twt_delete_cmd(mut vdev: *mut wlan_objmgr_vdev, mut peer_mac: *mut qdf_mac_addr, mut dialog_id: u8, mut is_ps_disabled: bool) {
    let mut twt_next_action: u32 = (((1 as i32)) as u32);
    ucfg_twt_set_work_params(vdev, peer_mac, dialog_id, is_ps_disabled, twt_next_action);
    qdf_sched_work((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((&raw mut (*(vdev)).twt_work)) as *mut __qdf_work_t));
}

// source line 491
unsafe extern "C" fn osif_send_twt_setup_req(mut vdev: *mut wlan_objmgr_vdev, mut psoc: *mut wlan_objmgr_psoc, mut twt_params: *mut twt_add_dialog_param) -> i32 {
    let mut status: u32 = 0 as u32;
    let mut twt_cmd: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut ack_priv: *mut twt_ack_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut twt_ack_context);
    let mut opmode: u32 = 0 as u32;
    let mut context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    static params: osif_request_params = unsafe { { let mut __init: osif_request_params = core::mem::zeroed();
__init.priv_size = (((24u64)) as u32);
__init.timeout_ms = (((1000 as i32)) as u32);
__init } };
    '__lbl_cleanup: {
        ret = (0 as i32);
        request = osif_request_alloc((((&raw const (params))) as *const osif_request_params));
        if (!(!(request).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Request allocation failure\0".as_ptr()) as *const u8), ((b"osif_send_twt_setup_req\0".as_ptr()) as *const u8));
            return ((12 as i32)).wrapping_neg();
        }
        context = osif_request_cookie(request);
        status = ucfg_twt_setup_req(psoc, twt_params, context);
        if (((0 as u32)) != (status)) {
            ret = qdf_status_to_os_return(status);
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send add dialog command\0".as_ptr()) as *const u8), ((b"osif_send_twt_setup_req\0".as_ptr()) as *const u8));
            break '__lbl_cleanup;
        }
        opmode = wlan_vdev_mlme_get_opmode(vdev);
        if (((((twt_add_dialog_param::__bf_get_flag_bcast(((twt_params) as *const twt_add_dialog_param))) as i32)) != 0) && (((((opmode) == ((((3 as i32)) as u32)))) || (((opmode) == ((((1 as i32)) as u32))))))) {
            ret = (0 as i32);
            break '__lbl_cleanup;
        }
        twt_cmd = (0 as i32);
        status = osif_twt_ack_wait_response(psoc, request, twt_cmd);
        if (((0 as u32)) != (status)) {
            ucfg_twt_init_context(psoc, (((&raw mut (*(twt_params)).peer_macaddr)) as *mut qdf_mac_addr), (((*(twt_params)).dialog_id) as u8));
            ret = qdf_status_to_os_return(status);
            break '__lbl_cleanup;
        }
        ack_priv = ((osif_request_priv(request)) as *mut twt_ack_context);
        if ((*(ack_priv)).status) != 0 {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Received TWT ack error: %d. Reset twt command\0".as_ptr()) as *const u8), ((b"osif_send_twt_setup_req\0".as_ptr()) as *const u8), (*(ack_priv)).status);
            if ucfg_twt_is_setup_done(psoc, (((&raw mut (*(twt_params)).peer_macaddr)) as *mut qdf_mac_addr), (((*(twt_params)).dialog_id) as u8)) {
                __qdf_trace_noop((((72 as i32)) as u32), ((b"setup_done set, renego failure\0".as_ptr()) as *const u8));
                osif_send_twt_delete_cmd(vdev, (((&raw mut (*(twt_params)).peer_macaddr)) as *mut qdf_mac_addr), (((*(twt_params)).dialog_id) as u8), ((0 as i32)) != 0);
            } else {
                ucfg_twt_init_context(psoc, (((&raw mut (*(twt_params)).peer_macaddr)) as *mut qdf_mac_addr), (((*(twt_params)).dialog_id) as u8));
            }
            match (((*(ack_priv)).status) as i128) {
                3 | 9 | 2 => '__kf_sw_1: {
                    ret = ((22 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                },
                12 | 13 | 14 | 15 | 16 => '__kf_sw_1: {
                    ret = ((16 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                },
                1 => '__kf_sw_1: {
                    ret = ((95 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                },
                4 => '__kf_sw_1: {
                    ret = ((11 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                },
                5 => '__kf_sw_1: {
                    ret = ((12 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                },
                _ => '__kf_sw_1: {
                    ret = ((22 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                },
            }
        }
    } // label: cleanup
    osif_request_put(request);
    return ret;
    0 as i32
}

// source line 606
unsafe extern "C" fn osif_send_twt_pause_req(mut vdev: *mut wlan_objmgr_vdev, mut psoc: *mut wlan_objmgr_psoc, mut twt_params: *mut twt_pause_dialog_cmd_param) -> i32 {
    let mut status: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut twt_cmd: i32 = 0 as i32;
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut ack_priv: *mut twt_ack_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut twt_ack_context);
    let mut context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    static params: osif_request_params = unsafe { { let mut __init: osif_request_params = core::mem::zeroed();
__init.priv_size = (((24u64)) as u32);
__init.timeout_ms = (((1000 as i32)) as u32);
__init } };
    '__lbl_cleanup: {
        ret = (0 as i32);
        request = osif_request_alloc((((&raw const (params))) as *const osif_request_params));
        if (!(!(request).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Request allocation failure\0".as_ptr()) as *const u8), ((b"osif_send_twt_pause_req\0".as_ptr()) as *const u8));
            return ((12 as i32)).wrapping_neg();
        }
        context = osif_request_cookie(request);
        status = ucfg_twt_pause_req(psoc, twt_params, context);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send pause dialog command\0".as_ptr()) as *const u8), ((b"osif_send_twt_pause_req\0".as_ptr()) as *const u8));
            ret = qdf_status_to_os_return(status);
            break '__lbl_cleanup;
        }
        twt_cmd = (2 as i32);
        status = osif_twt_ack_wait_response(psoc, request, twt_cmd);
        if (((0 as u32)) != (status)) {
            ret = qdf_status_to_os_return(status);
            break '__lbl_cleanup;
        }
        ack_priv = ((osif_request_priv(request)) as *mut twt_ack_context);
        if (((*(ack_priv)).status) != ((0 as u32))) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Received TWT ack error:%d. Reset twt command\0".as_ptr()) as *const u8), ((b"osif_send_twt_pause_req\0".as_ptr()) as *const u8), (*(ack_priv)).status);
            match (((*(ack_priv)).status) as i128) {
                2 | 7 | 6 => '__kf_sw_1: {
                    ret = ((22 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                },
                1 => '__kf_sw_1: {
                    ret = ((11 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                },
                3 => '__kf_sw_1: {
                    ret = ((115 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                },
                4 => '__kf_sw_1: {
                    ret = ((12 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                },
                8 | 9 | 10 => '__kf_sw_1: {
                    ret = ((16 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                },
                _ => '__kf_sw_1: {
                    ret = ((11 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                },
            }
        }
    } // label: cleanup
    osif_request_put(request);
    return ret;
    0 as i32
}

// source line 679
unsafe extern "C" fn osif_send_sta_twt_teardown_req(mut vdev: *mut wlan_objmgr_vdev, mut psoc: *mut wlan_objmgr_psoc, mut twt_params: *mut twt_del_dialog_param) -> i32 {
    let mut status: u32 = 0 as u32;
    let mut twt_cmd: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut ack_priv: *mut twt_ack_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut twt_ack_context);
    let mut context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    static params: osif_request_params = unsafe { { let mut __init: osif_request_params = core::mem::zeroed();
__init.priv_size = (((24u64)) as u32);
__init.timeout_ms = (((1000 as i32)) as u32);
__init } };
    '__lbl_cleanup: {
        ret = (0 as i32);
        request = osif_request_alloc((((&raw const (params))) as *const osif_request_params));
        if (!(!(request).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Request allocation failure\0".as_ptr()) as *const u8), ((b"osif_send_sta_twt_teardown_req\0".as_ptr()) as *const u8));
            return ((12 as i32)).wrapping_neg();
        }
        context = osif_request_cookie(request);
        status = ucfg_twt_teardown_req(psoc, twt_params, context);
        if (((0 as u32)) != (status)) {
            ret = qdf_status_to_os_return(status);
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send del dialog command\0".as_ptr()) as *const u8), ((b"osif_send_sta_twt_teardown_req\0".as_ptr()) as *const u8));
            break '__lbl_cleanup;
        }
        twt_cmd = (1 as i32);
        status = osif_twt_ack_wait_response(psoc, request, twt_cmd);
        if (((0 as u32)) != (status)) {
            ucfg_twt_reset_active_command(psoc, (((&raw mut (*(twt_params)).peer_macaddr)) as *mut qdf_mac_addr), (((*(twt_params)).dialog_id) as u8));
            ret = qdf_status_to_os_return(status);
            break '__lbl_cleanup;
        }
        ack_priv = ((osif_request_priv(request)) as *mut twt_ack_context);
        if (((*(ack_priv)).status) != ((0 as u32))) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Received TWT ack error:%d. Reset twt command\0".as_ptr()) as *const u8), ((b"osif_send_sta_twt_teardown_req\0".as_ptr()) as *const u8), (*(ack_priv)).status);
            match (((*(ack_priv)).status) as i128) {
                2 | 6 => '__kf_sw_1: {
                    ret = ((22 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                },
                1 => '__kf_sw_1: {
                    ret = ((11 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                },
                3 => '__kf_sw_1: {
                    ret = ((115 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                },
                4 => '__kf_sw_1: {
                    ret = ((12 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                },
                8 | 10 | 11 => '__kf_sw_1: {
                    ret = ((16 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                },
                9 => '__kf_sw_1: {
                    ret = ((11 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                },
                _ => '__kf_sw_1: {
                    ret = ((11 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                },
            }
        }
    } // label: cleanup
    osif_request_put(request);
    return ret;
    0 as i32
}

// source line 765
unsafe extern "C" fn osif_send_twt_resume_req(mut vdev: *mut wlan_objmgr_vdev, mut psoc: *mut wlan_objmgr_psoc, mut twt_params: *mut twt_resume_dialog_cmd_param) -> i32 {
    let mut status: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut twt_cmd: i32 = 0 as i32;
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut ack_priv: *mut twt_ack_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut twt_ack_context);
    let mut context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    static params: osif_request_params = unsafe { { let mut __init: osif_request_params = core::mem::zeroed();
__init.priv_size = (((24u64)) as u32);
__init.timeout_ms = (((1000 as i32)) as u32);
__init } };
    '__lbl_cleanup: {
        ret = (0 as i32);
        request = osif_request_alloc((((&raw const (params))) as *const osif_request_params));
        if (!(!(request).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Request allocation failure\0".as_ptr()) as *const u8), ((b"osif_send_twt_resume_req\0".as_ptr()) as *const u8));
            return ((12 as i32)).wrapping_neg();
        }
        context = osif_request_cookie(request);
        status = ucfg_twt_resume_req(psoc, twt_params, context);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send resume dialog command\0".as_ptr()) as *const u8), ((b"osif_send_twt_resume_req\0".as_ptr()) as *const u8));
            ret = qdf_status_to_os_return(status);
            break '__lbl_cleanup;
        }
        twt_cmd = (3 as i32);
        status = osif_twt_ack_wait_response(psoc, request, twt_cmd);
        if (((0 as u32)) != (status)) {
            ret = qdf_status_to_os_return(status);
            break '__lbl_cleanup;
        }
        ack_priv = ((osif_request_priv(request)) as *mut twt_ack_context);
        if (((*(ack_priv)).status) != ((0 as u32))) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Received TWT ack error:%d. Reset twt command\0".as_ptr()) as *const u8), ((b"osif_send_twt_resume_req\0".as_ptr()) as *const u8), (*(ack_priv)).status);
            match (((*(ack_priv)).status) as i128) {
                2 | 7 => '__kf_sw_1: {
                    ret = ((22 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                },
                1 | 4 => '__kf_sw_1: {
                    ret = ((11 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                },
                3 => '__kf_sw_1: {
                    ret = ((115 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                },
                5 => '__kf_sw_1: {
                    ret = ((12 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                },
                8 | 9 | 10 => '__kf_sw_1: {
                    ret = ((16 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                },
                _ => '__kf_sw_1: {
                    ret = ((22 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                },
            }
        }
    } // label: cleanup
    osif_request_put(request);
    return ret;
    0 as i32
}

// source line 846
unsafe extern "C" fn osif_send_twt_nudge_req(mut vdev: *mut wlan_objmgr_vdev, mut psoc: *mut wlan_objmgr_psoc, mut twt_params: *mut twt_nudge_dialog_cmd_param) -> i32 {
    let mut status: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut twt_cmd: i32 = 0 as i32;
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut ack_priv: *mut twt_ack_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut twt_ack_context);
    let mut context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    static params: osif_request_params = unsafe { { let mut __init: osif_request_params = core::mem::zeroed();
__init.priv_size = (((24u64)) as u32);
__init.timeout_ms = (((1000 as i32)) as u32);
__init } };
    '__lbl_cleanup: {
        ret = (0 as i32);
        request = osif_request_alloc((((&raw const (params))) as *const osif_request_params));
        if (!(!(request).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Request allocation failure\0".as_ptr()) as *const u8), ((b"osif_send_twt_nudge_req\0".as_ptr()) as *const u8));
            return ((12 as i32)).wrapping_neg();
        }
        context = osif_request_cookie(request);
        status = ucfg_twt_nudge_req(psoc, twt_params, context);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send nudge dialog command\0".as_ptr()) as *const u8), ((b"osif_send_twt_nudge_req\0".as_ptr()) as *const u8));
            ret = qdf_status_to_os_return(status);
            break '__lbl_cleanup;
        }
        twt_cmd = (4 as i32);
        status = osif_twt_ack_wait_response(psoc, request, twt_cmd);
        if (((0 as u32)) != (status)) {
            ret = qdf_status_to_os_return(status);
            break '__lbl_cleanup;
        }
        ack_priv = ((osif_request_priv(request)) as *mut twt_ack_context);
        if (((*(ack_priv)).status) != ((0 as u32))) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Received TWT ack error:%d. Reset twt command\0".as_ptr()) as *const u8), ((b"osif_send_twt_nudge_req\0".as_ptr()) as *const u8), (*(ack_priv)).status);
            match (((*(ack_priv)).status) as i128) {
                2 | 6 => '__kf_sw_1: {
                    ret = ((22 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                },
                1 => '__kf_sw_1: {
                    ret = ((11 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                },
                3 => '__kf_sw_1: {
                    ret = ((115 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                },
                4 => '__kf_sw_1: {
                    ret = ((12 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                },
                8 | 9 | 10 => '__kf_sw_1: {
                    ret = ((16 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                },
                _ => '__kf_sw_1: {
                    ret = ((22 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                },
            }
        }
    } // label: cleanup
    osif_request_put(request);
    return ret;
    0 as i32
}

// source line 918
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_twt_send_requestor_enable_cmd(mut psoc: *mut wlan_objmgr_psoc, mut pdev_id: u8) -> i32 {
    let mut req: twt_enable_param = { let mut __init: twt_enable_param = core::mem::zeroed();
__init.pdev_id = (0 as u32);
__init };
    let mut ret: i32 = (0 as i32);
    let mut status: u32 = 0 as u32;
    (req).pdev_id = ((pdev_id) as u32);
    (req).ext_conf_present = ((1 as i32)) != 0;
    status = ucfg_twt_set_requestor_enable_cmd_in_progress(psoc);
    if (((0 as u32)) != (status)) {
        if ((status) == ((((6 as i32)) as u32))) {
            return ret;
        }
        return qdf_status_to_os_return(status);
    }
    ret = osif_twt_requestor_enable(psoc, (((&raw mut (req))) as *mut twt_enable_param));
    ucfg_twt_reset_requestor_enable_cmd_in_progress(psoc);
    return ret;
}

// source line 941
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_twt_send_responder_enable_cmd(mut psoc: *mut wlan_objmgr_psoc, mut pdev_id: u8) -> i32 {
    let mut req: twt_enable_param = { let mut __init: twt_enable_param = core::mem::zeroed();
__init.pdev_id = (0 as u32);
__init };
    (req).pdev_id = ((pdev_id) as u32);
    (req).ext_conf_present = ((1 as i32)) != 0;
    return osif_twt_responder_enable(psoc, (((&raw mut (req))) as *mut twt_enable_param));
}

// source line 952
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_twt_send_requestor_disable_cmd(mut psoc: *mut wlan_objmgr_psoc, mut pdev_id: u8, mut reason: u32) -> i32 {
    let mut req: twt_disable_param = { let mut __init: twt_disable_param = core::mem::zeroed();
__init.pdev_id = (0 as u32);
__init };
    (req).pdev_id = ((pdev_id) as u32);
    (req).ext_conf_present = ((1 as i32)) != 0;
    (req).dis_reason_code = reason;
    return osif_twt_requestor_disable(psoc, (((&raw mut (req))) as *mut twt_disable_param));
}

// source line 964
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_twt_send_responder_disable_cmd(mut psoc: *mut wlan_objmgr_psoc, mut pdev_id: u8, mut reason: u32) -> i32 {
    let mut req: twt_disable_param = { let mut __init: twt_disable_param = core::mem::zeroed();
__init.pdev_id = (0 as u32);
__init };
    (req).pdev_id = ((pdev_id) as u32);
    (req).ext_conf_present = ((1 as i32)) != 0;
    (req).dis_reason_code = reason;
    return osif_twt_responder_disable(psoc, (((&raw mut (req))) as *mut twt_disable_param));
}

// source line 976
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_twt_teardown_in_ps_disable(mut psoc: *mut wlan_objmgr_psoc, mut mac_addr: *mut qdf_mac_addr, mut vdev_id: u8) {
    let mut params: twt_del_dialog_param = { let mut __init: twt_del_dialog_param = core::mem::zeroed();
__init.vdev_id = (0 as u32);
__init };
    let mut ret: i32 = 0 as i32;
    let mut vdev: *mut wlan_objmgr_vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((94 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"osif_twt_teardown_in_ps_disable\0".as_ptr()) as *const u8));
        return;
    }
    (params).dialog_id = (((255 as i32)) as u32);
    (params).vdev_id = ((vdev_id) as u32);
    qdf_copy_macaddr((((&raw mut (params).peer_macaddr)) as *mut qdf_mac_addr), ((mac_addr) as *const qdf_mac_addr));
    if ucfg_twt_is_setup_done(psoc, mac_addr, (((params).dialog_id) as u8)) {
        __qdf_trace_noop((((72 as i32)) as u32), ((b"vdev%d: Terminate existing TWT session %d due to ps disable\0".as_ptr()) as *const u8), (params).vdev_id, (params).dialog_id);
        ret = osif_send_sta_twt_teardown_req(vdev, psoc, (((&raw mut (params))) as *mut twt_del_dialog_param));
        if (ret) != 0 {
            __qdf_trace_noop((((72 as i32)) as u32), ((b"TWT teardown is failed on vdev: %d\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            osif_send_twt_delete_cmd(vdev, mac_addr, (((params).dialog_id) as u8), ((1 as i32)) != 0);
        }
    }
    wlan_objmgr_vdev_release_ref(vdev, (((94 as i32)) as u32));
}

// source line 1008
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_twt_get_capabilities(mut vdev: *mut wlan_objmgr_vdev) -> i32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut mode: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    mode = wlan_vdev_mlme_get_opmode(vdev);
    if ((((mode) != ((0 as u32)))) && (((mode) != ((((2 as i32)) as u32))))) {
        return ((95 as i32)).wrapping_neg();
    }
    status = osif_twt_send_get_capabilities_response(psoc, vdev);
    if (((0 as u32)) != (status)) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TWT: Get capabilities failed\0".as_ptr()) as *const u8), ((b"osif_twt_get_capabilities\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
    }
    return qdf_status_to_os_return(status);
}

// source line 1029
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_twt_setup_req(mut vdev: *mut wlan_objmgr_vdev, mut twt_param_attr: *mut nlattr) -> i32 {
    let mut tb2: [*mut nlattr; 33] = core::mem::zeroed::<[*mut nlattr; 33]>();
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut ret: i32 = (0 as i32);
    let mut vdev_id: u8 = 0 as u8;
    let mut pdev_id: u8 = 0 as u8;
    let mut params: twt_add_dialog_param = { let mut __init: twt_add_dialog_param = core::mem::zeroed();
__init.vdev_id = (0 as u32);
__init };
    let mut mode: u32 = wlan_vdev_mlme_get_opmode(vdev);
    let mut congestion_timeout: u32 = (0 as u32);
    let mut reason: u32 = 0 as u32;
    let mut peer_cap: u8 = 0 as u8;
    let mut qdf_status: u32 = 0 as u32;
    let mut bss_chan: *mut wlan_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_channel);
    let mut band: u8 = 0 as u8;
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL psoc\0".as_ptr()) as *const u8), ((b"osif_twt_setup_req\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    ret = wlan_cfg80211_nla_parse_nested((((&raw mut (tb2))) as *mut *mut nlattr), (32 as i32), ((twt_param_attr) as *const nlattr), (((&raw const (qca_wlan_vendor_twt_add_dialog_policy))) as *const nla_policy));
    if (ret) != 0 {
        return ret;
    }
    vdev_id = wlan_vdev_get_id(vdev);
    (params).vdev_id = ((vdev_id) as u32);
    pdev_id = ((wlan_get_pdev_id_from_vdev_id(psoc, vdev_id, (((94 as i32)) as u32))) as u8);
    ret = osif_twt_parse_add_dialog_attrs((((&raw mut (tb2))) as *mut *mut nlattr), (((&raw mut (params))) as *mut twt_add_dialog_param));
    if (ret) != 0 {
        return ret;
    }
    if ((((mode) == ((0 as u32)))) || (((mode) == ((((2 as i32)) as u32))))) {
        bss_chan = wlan_vdev_mlme_get_bss_chan(vdev);
        if (!(!(bss_chan).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to find bss chan\0".as_ptr()) as *const u8), ((b"osif_twt_setup_req\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        band = ((wlan_reg_freq_to_band((((*(bss_chan)).ch_freq) as u32))) as u8);
        if ((((band) as i32)) == ((3 as i32))) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid bss freq\0".as_ptr()) as *const u8), ((b"osif_twt_setup_req\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        ret = osif_fill_peer_macaddr(vdev, (((&raw mut ((params).peer_macaddr).bytes)) as *mut u8));
        if (ret) != 0 {
            return ret;
        }
        qdf_status = ucfg_twt_get_peer_capabilities(psoc, (((&raw mut (params).peer_macaddr)) as *mut qdf_mac_addr), (((&raw mut (peer_cap))) as *mut u8));
        if (((0 as u32)) != (qdf_status)) {
            return ((22 as i32)).wrapping_neg();
        }
        if (((((twt_add_dialog_param::__bf_get_flag_bcast((((&raw mut (params))) as *const twt_add_dialog_param))) as i32)) != 0) && ((!((((((peer_cap) as i32)) & ((4 as i32)))) != 0)))) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev:%d TWT setup reject: TWT Broadcast not supported\0".as_ptr()) as *const u8), ((b"osif_twt_setup_req\0".as_ptr()) as *const u8), ((vdev_id) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return ((93 as i32)).wrapping_neg();
        }
        if (((!((twt_add_dialog_param::__bf_get_flag_bcast((((&raw mut (params))) as *const twt_add_dialog_param))) != 0))) && ((!((((((peer_cap) as i32)) & ((2 as i32)))) != 0)))) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev:%d TWT setup reject: TWT responder not supported\0".as_ptr()) as *const u8), ((b"osif_twt_setup_req\0".as_ptr()) as *const u8), ((vdev_id) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return ((93 as i32)).wrapping_neg();
        }
    } else {
        qdf_mem_copy((((((&raw mut ((params).peer_macaddr).bytes)) as *mut u8)) as *mut core::ffi::c_void), ((wlan_vdev_mlme_get_macaddr(vdev)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    }
    ret = osif_is_twt_command_allowed(psoc, vdev, (((1 as i32)) as u32));
    if (ret) != 0 {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TWT setup command not allowed\0".as_ptr()) as *const u8), ((b"osif_twt_setup_req\0".as_ptr()) as *const u8));
        return ((95 as i32)).wrapping_neg();
    }
    if ((((mode) == ((((3 as i32)) as u32)))) || (((mode) == ((((1 as i32)) as u32))))) {
        return osif_send_twt_setup_req(vdev, psoc, (((&raw mut (params))) as *mut twt_add_dialog_param));
    }
    ucfg_twt_cfg_get_congestion_timeout(psoc, (((&raw mut (congestion_timeout))) as *mut u32));
    if (congestion_timeout) != 0 {
        reason = (((3 as i32)) as u32);
        ret = osif_twt_send_requestor_disable_cmd(psoc, pdev_id, reason);
        if (ret) != 0 {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to disable TWT\0".as_ptr()) as *const u8), ((b"osif_twt_setup_req\0".as_ptr()) as *const u8));
            return ((95 as i32)).wrapping_neg();
        }
    }
    ucfg_twt_cfg_set_congestion_timeout(psoc, (0 as u32));
    ret = osif_twt_send_requestor_enable_cmd(psoc, pdev_id);
    if (ret) != 0 {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to Enable TWT\0".as_ptr()) as *const u8), ((b"osif_twt_setup_req\0".as_ptr()) as *const u8));
        return ((95 as i32)).wrapping_neg();
    }
    return osif_send_twt_setup_req(vdev, psoc, (((&raw mut (params))) as *mut twt_add_dialog_param));
}

// source line 1153
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_twt_handle_renego_failure(mut psoc: *mut wlan_objmgr_psoc, mut event: *mut twt_add_dialog_complete_event) {
    let mut pdev_id: u8 = 0 as u8;
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut vdev_id: u32 = 0 as u32;
    '__lbl_end: {
        if (!(!(event).is_null())) {
            return;
        }
        vdev_id = ((*(event)).params).vdev_id;
        pdev_id = ((wlan_get_pdev_id_from_vdev_id(psoc, ((vdev_id) as u8), (((94 as i32)) as u32))) as u8);
        if ((((pdev_id) as u32)) == ((4294967295 as u32))) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid pdev id\0".as_ptr()) as *const u8), ((b"osif_twt_handle_renego_failure\0".as_ptr()) as *const u8));
            return;
        }
        pdev = wlan_objmgr_get_pdev_by_id(psoc, pdev_id, (((94 as i32)) as u32));
        if (!(!(pdev).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid pdev\0".as_ptr()) as *const u8), ((b"osif_twt_handle_renego_failure\0".as_ptr()) as *const u8));
            return;
        }
        vdev = wlan_objmgr_get_vdev_by_id_from_pdev(pdev, ((vdev_id) as u8), (((94 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev object is NULL\0".as_ptr()) as *const u8), ((b"osif_twt_handle_renego_failure\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        osif_send_twt_delete_cmd(vdev, (((&raw mut ((*(event)).params).peer_macaddr)) as *mut qdf_mac_addr), ((((*(event)).params).dialog_id) as u8), ((0 as i32)) != 0);
        wlan_objmgr_vdev_release_ref(vdev, (((94 as i32)) as u32));
    } // label: end
    wlan_objmgr_pdev_release_ref(pdev, (((94 as i32)) as u32));
}

// source line 1194
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_twt_sap_teardown_req(mut vdev: *mut wlan_objmgr_vdev, mut twt_param_attr: *mut nlattr) -> i32 {
    let mut tb: [*mut nlattr; 33] = core::mem::zeroed::<[*mut nlattr; 33]>();
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut id: i32 = 0 as i32;
    let mut id1: i32 = 0 as i32;
    let mut ret: i32 = (0 as i32);
    let mut vdev_id: u8 = 0 as u8;
    let mut params: twt_del_dialog_param = { let mut __init: twt_del_dialog_param = core::mem::zeroed();
__init.vdev_id = (0 as u32);
__init };
    let mut status: u32 = 0 as u32;
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL psoc\0".as_ptr()) as *const u8), ((b"osif_twt_sap_teardown_req\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    vdev_id = wlan_vdev_get_id(vdev);
    (params).vdev_id = ((vdev_id) as u32);
    ret = wlan_cfg80211_nla_parse_nested((((&raw mut (tb))) as *mut *mut nlattr), (32 as i32), ((twt_param_attr) as *const nlattr), (((&raw const (qca_wlan_vendor_twt_add_dialog_policy))) as *const nla_policy));
    if (ret) != 0 {
        return ret;
    }
    id = (5 as i32);
    id1 = (15 as i32);
    if ((!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((id) as isize))).is_null()) && (!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((id1) as isize))).is_null())) {
        (params).dialog_id = ((nla_get_u8((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((id) as isize))) as *const nlattr))) as u32);
        nla_memcpy((((((&raw mut ((params).peer_macaddr).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((id1) as isize))) as *const nlattr), (6 as i32));
    } else {
        if (((!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((id) as isize))).is_null()))) && ((!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((id1) as isize))).is_null())))) {
            let mut bcast_addr: qdf_mac_addr = { let mut __init: qdf_mac_addr = core::mem::zeroed();
__init.bytes[0] = (((255 as i32)) as u8);
__init.bytes[1] = (((255 as i32)) as u8);
__init.bytes[2] = (((255 as i32)) as u8);
__init.bytes[3] = (((255 as i32)) as u8);
__init.bytes[4] = (((255 as i32)) as u8);
__init.bytes[5] = (((255 as i32)) as u8);
__init };
            (params).dialog_id = (((255 as i32)) as u32);
            qdf_copy_macaddr((((&raw mut (params).peer_macaddr)) as *mut qdf_mac_addr), (((((&raw mut (bcast_addr))) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
        } else {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: get_params dialog_id or mac_addr is missing\0".as_ptr()) as *const u8), ((b"osif_twt_sap_teardown_req\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return ((22 as i32)).wrapping_neg();
        }
    }
    if (!(((params).dialog_id) != 0)) {
        (params).dialog_id = (((255 as i32)) as u32);
    }
    if (((((params).dialog_id) != ((((255 as i32)) as u32)))) && ((((qdf_is_macaddr_broadcast((((((&raw mut (params).peer_macaddr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr))) as i32)) != 0)) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Bcast MAC valid with dlg_id:%d but here dlg_id is:%d\0".as_ptr()) as *const u8), ((b"osif_twt_sap_teardown_req\0".as_ptr()) as *const u8), (255 as i32), (params).dialog_id);
        return ((22 as i32)).wrapping_neg();
    }
    __qdf_trace_noop((((72 as i32)) as u32), ((b"vdev_id %d dialog_id %d peer mac_addr %pM\0".as_ptr()) as *const u8), (params).vdev_id, (params).dialog_id, (((&raw mut ((params).peer_macaddr).bytes)) as *mut u8));
    status = ucfg_twt_teardown_req(psoc, (((&raw mut (params))) as *mut twt_del_dialog_param), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send del dialog command\0".as_ptr()) as *const u8), ((b"osif_twt_sap_teardown_req\0".as_ptr()) as *const u8));
        ret = qdf_status_to_os_return(status);
    }
    return ret;
}

// source line 1259
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_twt_sta_teardown_req(mut vdev: *mut wlan_objmgr_vdev, mut twt_param_attr: *mut nlattr) -> i32 {
    let mut tb2: [*mut nlattr; 33] = core::mem::zeroed::<[*mut nlattr; 33]>();
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut ret: i32 = (0 as i32);
    let mut vdev_id: u8 = 0 as u8;
    let mut pdev_id: u8 = 0 as u8;
    let mut params: twt_del_dialog_param = { let mut __init: twt_del_dialog_param = core::mem::zeroed();
__init.vdev_id = (0 as u32);
__init };
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL psoc\0".as_ptr()) as *const u8), ((b"osif_twt_sta_teardown_req\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    vdev_id = wlan_vdev_get_id(vdev);
    if (!(wlan_cm_is_vdev_connected(vdev))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Not associated!, vdev %d\0".as_ptr()) as *const u8), ((b"osif_twt_sta_teardown_req\0".as_ptr()) as *const u8), ((vdev_id) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (0 as i32);
    }
    if wlan_cm_host_roam_in_progress(psoc, vdev_id) {
        return ((16 as i32)).wrapping_neg();
    }
    if (wlan_get_vdev_status(vdev)) != 0 {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Scan in progress\0".as_ptr()) as *const u8), ((b"osif_twt_sta_teardown_req\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((16 as i32)).wrapping_neg();
    }
    ret = wlan_cfg80211_nla_parse_nested((((&raw mut (tb2))) as *mut *mut nlattr), (32 as i32), ((twt_param_attr) as *const nlattr), (((&raw const (qca_wlan_vendor_twt_add_dialog_policy))) as *const nla_policy));
    if (ret) != 0 {
        return ret;
    }
    ret = osif_fill_peer_macaddr(vdev, (((&raw mut ((params).peer_macaddr).bytes)) as *mut u8));
    if (ret) != 0 {
        return ret;
    }
    (params).vdev_id = ((vdev_id) as u32);
    pdev_id = ((wlan_get_pdev_id_from_vdev_id(psoc, vdev_id, (((94 as i32)) as u32))) as u8);
    ret = osif_twt_parse_del_dialog_attrs((((&raw mut (tb2))) as *mut *mut nlattr), (((&raw mut (params))) as *mut twt_del_dialog_param));
    if (ret) != 0 {
        return ret;
    }
    return osif_send_sta_twt_teardown_req(vdev, psoc, (((&raw mut (params))) as *mut twt_del_dialog_param));
}

// source line 1315
unsafe extern "C" fn osif_twt_concurrency_update_on_scc(mut pdev: *mut wlan_objmgr_pdev, mut object: *mut core::ffi::c_void, mut arg: *mut core::ffi::c_void) {
    let mut vdev: *mut wlan_objmgr_vdev = ((object) as *mut wlan_objmgr_vdev);
    let mut twt_arg: *mut twt_conc_context = ((arg) as *mut twt_conc_context);
    let mut status: u32 = 0 as u32;
    let mut mac_id: u8 = 0 as u8;
    let mut reason: u32 = 0 as u32;
    let mut vdev_id: u8 = wlan_vdev_get_id(vdev);
    mac_id = ((policy_mgr_mode_get_macid_by_vdev_id((*(twt_arg)).psoc, ((vdev_id) as u32))) as u8);
    if ((((((*(vdev)).vdev_mlme).vdev_opmode) == ((((1 as i32)) as u32)))) && (((((*(vdev)).vdev_mlme).mlme_state) == ((((3 as i32)) as u32))))) {
        if policy_mgr_is_vdev_ll_lt_sap((*(twt_arg)).psoc, ((vdev_id) as u32)) {
            return;
        }
        __qdf_trace_noop((((72 as i32)) as u32), ((b"Concurrency exist on SAP vdev\0".as_ptr()) as *const u8));
        reason = (((1 as i32)) as u32);
        status = ((osif_twt_send_responder_disable_cmd((*(twt_arg)).psoc, mac_id, reason)) as u32);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TWT responder disable cmd to fw failed\0".as_ptr()) as *const u8), ((b"osif_twt_concurrency_update_on_scc\0".as_ptr()) as *const u8));
            return;
        }
        ucfg_twt_update_beacon_template();
    }
    if ((((((*(vdev)).vdev_mlme).vdev_opmode) == ((0 as u32)))) && (((((*(vdev)).vdev_mlme).mlme_state) == ((((3 as i32)) as u32))))) {
        __qdf_trace_noop((((72 as i32)) as u32), ((b"Concurrency exist on STA vdev\0".as_ptr()) as *const u8));
        reason = (((1 as i32)) as u32);
        status = ((osif_twt_send_requestor_disable_cmd((*(twt_arg)).psoc, mac_id, reason)) as u32);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TWT requestor disable cmd to fw failed\0".as_ptr()) as *const u8), ((b"osif_twt_concurrency_update_on_scc\0".as_ptr()) as *const u8));
            return;
        }
    }
}

// source line 1358
unsafe extern "C" fn osif_twt_concurrency_update_on_mcc(mut pdev: *mut wlan_objmgr_pdev, mut object: *mut core::ffi::c_void, mut arg: *mut core::ffi::c_void) {
    let mut vdev: *mut wlan_objmgr_vdev = ((object) as *mut wlan_objmgr_vdev);
    let mut twt_arg: *mut twt_conc_context = ((arg) as *mut twt_conc_context);
    let mut status: u32 = 0 as u32;
    let mut mac_id: u8 = ((policy_mgr_mode_get_macid_by_vdev_id(((*(pdev)).pdev_objmgr).wlan_psoc, ((wlan_vdev_get_id(vdev)) as u32))) as u8);
    let mut reason: u32 = 0 as u32;
    let mut vdev_id: u8 = 0 as u8;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    vdev_id = wlan_vdev_get_id(vdev);
    psoc = wlan_pdev_get_psoc(pdev);
    if ((((((*(vdev)).vdev_mlme).vdev_opmode) == ((((1 as i32)) as u32)))) && (((((*(vdev)).vdev_mlme).mlme_state) == ((((3 as i32)) as u32))))) {
        if policy_mgr_is_vdev_ll_lt_sap(psoc, ((vdev_id) as u32)) {
            return;
        }
        __qdf_trace_noop((((72 as i32)) as u32), ((b"Concurrency exist on SAP vdev\0".as_ptr()) as *const u8));
        reason = (((2 as i32)) as u32);
        status = ((osif_twt_send_responder_disable_cmd((*(twt_arg)).psoc, mac_id, reason)) as u32);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TWT responder disable cmd to fw failed\0".as_ptr()) as *const u8), ((b"osif_twt_concurrency_update_on_mcc\0".as_ptr()) as *const u8));
            return;
        }
        ucfg_twt_update_beacon_template();
    }
    if ((((((*(vdev)).vdev_mlme).vdev_opmode) == ((0 as u32)))) && (((((*(vdev)).vdev_mlme).mlme_state) == ((((3 as i32)) as u32))))) {
        __qdf_trace_noop((((72 as i32)) as u32), ((b"Concurrency exist on STA vdev\0".as_ptr()) as *const u8));
        reason = (((2 as i32)) as u32);
        status = ((osif_twt_send_requestor_disable_cmd((*(twt_arg)).psoc, mac_id, reason)) as u32);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TWT requestor disable cmd to fw failed\0".as_ptr()) as *const u8), ((b"osif_twt_concurrency_update_on_mcc\0".as_ptr()) as *const u8));
            return;
        }
    }
}

// source line 1404
unsafe extern "C" fn osif_twt_concurrency_update_on_dbs(mut pdev: *mut wlan_objmgr_pdev, mut object: *mut core::ffi::c_void, mut arg: *mut core::ffi::c_void) {
    let mut vdev: *mut wlan_objmgr_vdev = ((object) as *mut wlan_objmgr_vdev);
    let mut twt_arg: *mut twt_conc_context = ((arg) as *mut twt_conc_context);
    let mut status: u32 = 0 as u32;
    let mut mac_id: u8 = ((policy_mgr_mode_get_macid_by_vdev_id(((*(pdev)).pdev_objmgr).wlan_psoc, ((wlan_vdev_get_id(vdev)) as u32))) as u8);
    if ((((((*(vdev)).vdev_mlme).vdev_opmode) == ((((1 as i32)) as u32)))) && (((((*(vdev)).vdev_mlme).mlme_state) == ((((3 as i32)) as u32))))) {
        __qdf_trace_noop((((72 as i32)) as u32), ((b"SAP vdev exist\0".as_ptr()) as *const u8));
        status = ((osif_twt_send_responder_enable_cmd((*(twt_arg)).psoc, mac_id)) as u32);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TWT responder enable cmd to firmware failed\0".as_ptr()) as *const u8), ((b"osif_twt_concurrency_update_on_dbs\0".as_ptr()) as *const u8));
            return;
        }
        ucfg_twt_update_beacon_template();
    }
    if ((((((*(vdev)).vdev_mlme).vdev_opmode) == ((0 as u32)))) && (((((*(vdev)).vdev_mlme).mlme_state) == ((((3 as i32)) as u32))))) {
        __qdf_trace_noop((((72 as i32)) as u32), ((b"STA vdev exist\0".as_ptr()) as *const u8));
        status = ((osif_twt_send_requestor_enable_cmd((*(twt_arg)).psoc, mac_id)) as u32);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TWT requestor enable cmd to firmware failed\0".as_ptr()) as *const u8), ((b"osif_twt_concurrency_update_on_dbs\0".as_ptr()) as *const u8));
            return;
        }
    }
}

// source line 1468
#[inline(always)]
unsafe extern "C" fn osif_twt_is_p2p_go_wfd_r2_mode(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return ((0 as i32)) != 0;
}

// source line 1474
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_twt_concurrency_update_handler(mut psoc: *mut wlan_objmgr_psoc, mut pdev: *mut wlan_objmgr_pdev) {
    let mut num_connections: u32 = 0 as u32;
    let mut sap_count: u32 = 0 as u32;
    let mut sta_count: u32 = 0 as u32;
    let mut p2p_cli_count: u32 = 0 as u32;
    let mut p2p_go_count: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut twt_arg: twt_conc_context = core::mem::zeroed::<twt_conc_context>();
    let mut reason: u32 = 0 as u32;
    let mut vdev_id_list: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut freq_list: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut mac_id: u8 = 0 as u8;
    let mut is_p2p_go_conc_support: bool = false;
    let mut p2p_go_sta_conc: bool = ((0 as i32)) != 0;
    num_connections = policy_mgr_get_connection_count(psoc);
    sta_count = policy_mgr_mode_specific_connection_count(psoc, (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32));
    sap_count = policy_mgr_get_sap_mode_count(psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32));
    p2p_cli_count = policy_mgr_mode_specific_connection_count(psoc, (((2 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32));
    p2p_go_count = policy_mgr_mode_specific_connection_count(psoc, (((3 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32));
    (twt_arg).psoc = psoc;
    __qdf_trace_noop((((72 as i32)) as u32), ((b"Total connection %d, sta_count %d, sap_count %d p2p_cli_count %d p2p_go_count %d\0".as_ptr()) as *const u8), num_connections, sta_count, sap_count, p2p_cli_count, p2p_go_count);
    match ((num_connections) as i128) {
        1 => '__kf_sw_1: {
            if (((sta_count) != 0) || ((p2p_cli_count) != 0)) {
                if (sta_count) != 0 {
                    policy_mgr_get_mode_specific_conn_info(psoc, (((&raw mut (freq_list))) as *mut u32), (((&raw mut (vdev_id_list))) as *mut u8), (0 as u32));
                } else {
                    policy_mgr_get_mode_specific_conn_info(psoc, (((&raw mut (freq_list))) as *mut u32), (((&raw mut (vdev_id_list))) as *mut u8), (((2 as i32)) as u32));
                }
                mac_id = ((policy_mgr_mode_get_macid_by_vdev_id(((*(pdev)).pdev_objmgr).wlan_psoc, (((*((((&raw mut (vdev_id_list))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as u32))) as u8);
                osif_twt_send_requestor_enable_cmd(psoc, mac_id);
            } else {
                if (((sap_count) != 0) || ((((p2p_go_count) != 0) && ((((osif_twt_is_p2p_go_wfd_r2_mode(psoc)) as i32)) != 0)))) {
                    if (sap_count) != 0 {
                        policy_mgr_get_sap_mode_info(psoc, (((&raw mut (freq_list))) as *mut u32), (((&raw mut (vdev_id_list))) as *mut u8));
                    } else {
                        policy_mgr_get_mode_specific_conn_info(psoc, (((&raw mut (freq_list))) as *mut u32), (((&raw mut (vdev_id_list))) as *mut u8), (((3 as i32)) as u32));
                    }
                    mac_id = ((policy_mgr_mode_get_macid_by_vdev_id(((*(pdev)).pdev_objmgr).wlan_psoc, (((*((((&raw mut (vdev_id_list))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as u32))) as u8);
                    osif_twt_send_responder_enable_cmd(psoc, mac_id);
                    reason = (0 as u32);
                    osif_twt_send_requestor_disable_cmd(psoc, mac_id, reason);
                    ucfg_twt_update_beacon_template();
                }
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            status = ucfg_twt_tgt_caps_get_p2p_go_concurrency_support(psoc, (((&raw mut (is_p2p_go_conc_support))) as *mut bool));
            if (((0 as u32)) != (status)) {
                return;
            }
            if (((((((((is_p2p_go_conc_support) as i32)) != 0) && ((p2p_go_count) != 0))) && ((sta_count) != 0))) && ((((osif_twt_is_p2p_go_wfd_r2_mode(psoc)) as i32)) != 0)) {
                p2p_go_sta_conc = ((1 as i32)) != 0;
            }
            __qdf_trace_noop((((72 as i32)) as u32), ((b"p2p_go_conc_support %d, p2p_go_sta_conc %d\0".as_ptr()) as *const u8), ((is_p2p_go_conc_support) as i32), ((p2p_go_sta_conc) as i32));
            if (((((policy_mgr_current_concurrency_is_scc(psoc)) as i32)) != 0) && ((!(p2p_go_sta_conc)))) {
                status = wlan_objmgr_pdev_iterate_obj_list(pdev, (((2 as i32)) as u32), Some(osif_twt_concurrency_update_on_scc), (((((&raw mut (twt_arg))) as *mut twt_conc_context)) as *mut core::ffi::c_void), (0 as u8), (((94 as i32)) as u32));
                if (((0 as u32)) != (status)) {
                    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: 2port conc: SAP/STA not in SCC\0".as_ptr()) as *const u8), ((b"osif_twt_concurrency_update_handler\0".as_ptr()) as *const u8));
                    return;
                }
            } else {
                if (((((policy_mgr_current_concurrency_is_mcc(psoc)) as i32)) != 0) && ((!(p2p_go_sta_conc)))) {
                    status = wlan_objmgr_pdev_iterate_obj_list(pdev, (((2 as i32)) as u32), Some(osif_twt_concurrency_update_on_mcc), (((((&raw mut (twt_arg))) as *mut twt_conc_context)) as *mut core::ffi::c_void), (0 as u8), (((94 as i32)) as u32));
                    if (((0 as u32)) != (status)) {
                        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: 2port conc: SAP/STA not in MCC\0".as_ptr()) as *const u8), ((b"osif_twt_concurrency_update_handler\0".as_ptr()) as *const u8));
                        return;
                    }
                } else {
                    if (((((policy_mgr_is_current_hwmode_dbs(psoc)) as i32)) != 0) && ((((p2p_go_sta_conc) as i32)) != 0)) {
                        status = wlan_objmgr_pdev_iterate_obj_list(pdev, (((2 as i32)) as u32), Some(osif_twt_concurrency_update_on_dbs), (((((&raw mut (twt_arg))) as *mut twt_conc_context)) as *mut core::ffi::c_void), (0 as u8), (((94 as i32)) as u32));
                        if (((0 as u32)) != (status)) {
                            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: SAP not in DBS case\0".as_ptr()) as *const u8), ((b"osif_twt_concurrency_update_handler\0".as_ptr()) as *const u8));
                            return;
                        }
                    }
                }
            }
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            if policy_mgr_current_concurrency_is_scc(psoc) {
                status = wlan_objmgr_pdev_iterate_obj_list(pdev, (((2 as i32)) as u32), Some(osif_twt_concurrency_update_on_scc), (((((&raw mut (twt_arg))) as *mut twt_conc_context)) as *mut core::ffi::c_void), (0 as u8), (((94 as i32)) as u32));
                if (((0 as u32)) != (status)) {
                    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: 3port conc: SAP/STA not in SCC\0".as_ptr()) as *const u8), ((b"osif_twt_concurrency_update_handler\0".as_ptr()) as *const u8));
                    return;
                }
            } else {
                if policy_mgr_current_concurrency_is_mcc(psoc) {
                    status = wlan_objmgr_pdev_iterate_obj_list(pdev, (((2 as i32)) as u32), Some(osif_twt_concurrency_update_on_mcc), (((((&raw mut (twt_arg))) as *mut twt_conc_context)) as *mut core::ffi::c_void), (0 as u8), (((94 as i32)) as u32));
                    if (((0 as u32)) != (status)) {
                        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: 3port conc: SAP/STA not in MCC\0".as_ptr()) as *const u8), ((b"osif_twt_concurrency_update_handler\0".as_ptr()) as *const u8));
                        return;
                    }
                }
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            __qdf_trace_noop((((72 as i32)) as u32), ((b"Unexpected number of connections: %d\0".as_ptr()) as *const u8), num_connections);
            break '__kf_sw_1;
        },
    }
}

// source line 1633
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_twt_pause_req(mut vdev: *mut wlan_objmgr_vdev, mut twt_param_attr: *mut nlattr) -> i32 {
    let mut tb: [*mut nlattr; 33] = core::mem::zeroed::<[*mut nlattr; 33]>();
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut ret: i32 = (0 as i32);
    let mut id: i32 = 0 as i32;
    let mut vdev_id: u32 = 0 as u32;
    let mut params: twt_pause_dialog_cmd_param = { let mut __init: twt_pause_dialog_cmd_param = core::mem::zeroed();
__init.vdev_id = (0 as u32);
__init };
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL psoc\0".as_ptr()) as *const u8), ((b"osif_twt_pause_req\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    vdev_id = ((wlan_vdev_get_id(vdev)) as u32);
    ret = osif_is_twt_command_allowed(psoc, vdev, (((4 as i32)) as u32));
    if (ret) != 0 {
        return ret;
    }
    ret = osif_fill_peer_macaddr(vdev, (((&raw mut ((params).peer_macaddr).bytes)) as *mut u8));
    if (ret) != 0 {
        return ret;
    }
    if !(twt_param_attr).is_null() {
        ret = wlan_cfg80211_nla_parse_nested((((&raw mut (tb))) as *mut *mut nlattr), (32 as i32), ((twt_param_attr) as *const nlattr), (((&raw const (qca_wlan_vendor_twt_add_dialog_policy))) as *const nla_policy));
        if (ret) != 0 {
            return ret;
        }
        id = (5 as i32);
        if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((id) as isize))).is_null() {
            (params).dialog_id = ((nla_get_u8((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((id) as isize))) as *const nlattr))) as u32);
        } else {
            __qdf_trace_noop((((72 as i32)) as u32), ((b"TWT: FLOW_ID not specified. set to zero\0".as_ptr()) as *const u8));
        }
    } else {
        __qdf_trace_noop((((72 as i32)) as u32), ((b"TWT param not present. flow id set to zero\0".as_ptr()) as *const u8));
    }
    (params).vdev_id = vdev_id;
    __qdf_trace_noop((((72 as i32)) as u32), ((b"twt_pause: vdev_id %d dialog_id %d peer mac_addr %pM\0".as_ptr()) as *const u8), vdev_id, (params).dialog_id, (((&raw mut ((params).peer_macaddr).bytes)) as *mut u8));
    return osif_send_twt_pause_req(vdev, psoc, (((&raw mut (params))) as *mut twt_pause_dialog_cmd_param));
}

// source line 1682
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_twt_resume_req(mut vdev: *mut wlan_objmgr_vdev, mut twt_param_attr: *mut nlattr) -> i32 {
    let mut tb: [*mut nlattr; 33] = core::mem::zeroed::<[*mut nlattr; 33]>();
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut ret: i32 = (0 as i32);
    let mut vdev_id: u32 = 0 as u32;
    let mut id: i32 = 0 as i32;
    let mut id2: i32 = 0 as i32;
    let mut params: twt_resume_dialog_cmd_param = { let mut __init: twt_resume_dialog_cmd_param = core::mem::zeroed();
__init.vdev_id = (0 as u32);
__init };
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL psoc\0".as_ptr()) as *const u8), ((b"osif_twt_resume_req\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    vdev_id = ((wlan_vdev_get_id(vdev)) as u32);
    ret = osif_is_twt_command_allowed(psoc, vdev, (((8 as i32)) as u32));
    if (ret) != 0 {
        return ret;
    }
    ret = osif_fill_peer_macaddr(vdev, (((&raw mut ((params).peer_macaddr).bytes)) as *mut u8));
    if (ret) != 0 {
        return ret;
    }
    ret = wlan_cfg80211_nla_parse_nested((((&raw mut (tb))) as *mut *mut nlattr), (5 as i32), ((twt_param_attr) as *const nlattr), (((&raw const (qca_wlan_vendor_twt_resume_dialog_policy))) as *const nla_policy));
    if (ret) != 0 {
        return ret;
    }
    (params).vdev_id = vdev_id;
    id = (3 as i32);
    if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((id) as isize))).is_null() {
        (params).dialog_id = ((nla_get_u8((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((id) as isize))) as *const nlattr))) as u32);
    } else {
        __qdf_trace_noop((((72 as i32)) as u32), ((b"TWT_RESUME_FLOW_ID not specified. set to zero\0".as_ptr()) as *const u8));
    }
    id = (1 as i32);
    id2 = (4 as i32);
    if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((id2) as isize))).is_null() {
        (params).sp_offset_us = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((id2) as isize))) as *const nlattr));
    } else {
        if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((id) as isize))).is_null() {
            (params).sp_offset_us = ((nla_get_u8((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((id) as isize))) as *const nlattr))) as u32);
        } else {
            (params).sp_offset_us = (0 as u32);
        }
    }
    id = (2 as i32);
    if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((id) as isize))).is_null() {
        (params).next_twt_size = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((id) as isize))) as *const nlattr));
    } else {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TWT_RESUME NEXT_TWT_SIZE is must\0".as_ptr()) as *const u8), ((b"osif_twt_resume_req\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((22 as i32)).wrapping_neg();
    }
    if (((params).next_twt_size) > ((((3 as i32)) as u32))) {
        return ((22 as i32)).wrapping_neg();
    }
    __qdf_trace_noop((((72 as i32)) as u32), ((b"twt_resume: vdev_id %d dialog_id %d peer mac_addr %pM\0".as_ptr()) as *const u8), vdev_id, (params).dialog_id, (((&raw mut ((params).peer_macaddr).bytes)) as *mut u8));
    return osif_send_twt_resume_req(vdev, psoc, (((&raw mut (params))) as *mut twt_resume_dialog_cmd_param));
}

// source line 1748
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_twt_nudge_req(mut vdev: *mut wlan_objmgr_vdev, mut twt_param_attr: *mut nlattr) -> i32 {
    let mut tb: [*mut nlattr; 33] = core::mem::zeroed::<[*mut nlattr; 33]>();
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut ret: i32 = (0 as i32);
    let mut id: i32 = 0 as i32;
    let mut vdev_id: u32 = 0 as u32;
    let mut params: twt_nudge_dialog_cmd_param = { let mut __init: twt_nudge_dialog_cmd_param = core::mem::zeroed();
__init.vdev_id = (0 as u32);
__init };
    let mut status: u32 = 0 as u32;
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL psoc\0".as_ptr()) as *const u8), ((b"osif_twt_nudge_req\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    vdev_id = ((wlan_vdev_get_id(vdev)) as u32);
    ret = osif_is_twt_command_allowed(psoc, vdev, (((16 as i32)) as u32));
    if (ret) != 0 {
        return ret;
    }
    ret = wlan_cfg80211_nla_parse_nested((((&raw mut (tb))) as *mut *mut nlattr), (6 as i32), ((twt_param_attr) as *const nlattr), (((&raw const (qca_wlan_vendor_twt_nudge_dialog_policy))) as *const nla_policy));
    if (ret) != 0 {
        return ret;
    }
    (params).vdev_id = vdev_id;
    id = (4 as i32);
    if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((id) as isize))).is_null() {
        nla_memcpy((((((&raw mut ((params).peer_macaddr).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((id) as isize))) as *const nlattr), (6 as i32));
    } else {
        ret = osif_fill_peer_macaddr(vdev, (((&raw mut ((params).peer_macaddr).bytes)) as *mut u8));
        if (ret) != 0 {
            return ret;
        }
    }
    id = (1 as i32);
    if (!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((id) as isize))).is_null())) {
        __qdf_trace_noop((((72 as i32)) as u32), ((b"TWT: FLOW_ID not specified\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    (params).dialog_id = ((nla_get_u8((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((id) as isize))) as *const nlattr))) as u32);
    id = (2 as i32);
    if (!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((id) as isize))).is_null())) {
        __qdf_trace_noop((((72 as i32)) as u32), ((b"TWT: NEXT_TWT_SIZE not specified\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    (params).suspend_duration = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((id) as isize))) as *const nlattr));
    id = (3 as i32);
    if (!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((id) as isize))).is_null())) {
        __qdf_trace_noop((((72 as i32)) as u32), ((b"TWT: NEXT_TWT_SIZE not specified\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    (params).next_twt_size = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((id) as isize))) as *const nlattr));
    id = (6 as i32);
    if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((id) as isize))).is_null() {
        let mut peer_cap: u8 = (0 as u8);
        status = ucfg_twt_get_peer_capabilities(psoc, (((&raw mut (params).peer_macaddr)) as *mut qdf_mac_addr), (((&raw mut (peer_cap))) as *mut u8));
        if (((((0 as u32)) == (status))) && ((((((peer_cap) as i32)) & ((8 as i32)))) != 0)) {
            (params).sp_start_offset = nla_get_s32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((id) as isize))) as *const nlattr));
        }
    }
    __qdf_trace_noop((((72 as i32)) as u32), ((b"twt_nudge: vdev_id %d dialog_id %d \0".as_ptr()) as *const u8), (params).vdev_id, (params).dialog_id);
    __qdf_trace_noop((((72 as i32)) as u32), ((b"twt_nudge: suspend_duration %d next_twt_size %d\0".as_ptr()) as *const u8), (params).suspend_duration, (params).next_twt_size);
    __qdf_trace_noop((((72 as i32)) as u32), ((b"peer mac_addr %pM\0".as_ptr()) as *const u8), (((&raw mut ((params).peer_macaddr).bytes)) as *mut u8));
    __qdf_trace_noop((((72 as i32)) as u32), ((b"twt_nudge: sp_start_offset %d\0".as_ptr()) as *const u8), (params).sp_start_offset);
    return osif_send_twt_nudge_req(vdev, psoc, (((&raw mut (params))) as *mut twt_nudge_dialog_cmd_param));
}

// source line 1834
unsafe extern "C" fn osif_twt_get_params_resp_len(mut params: *mut twt_session_stats_info) -> u32 {
    let mut len: u32 = ((nla_total_size((0 as i32))) as u32);
    { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((6 as i32))) as u32)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((1u64)) as i32))) as u32)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((1u64)) as i32))) as u32)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((1u64)) as i32))) as u32)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((1u64)) as i32))) as u32)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((1u64)) as i32))) as u32)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((1u64)) as i32))) as u32)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((4u64)) as i32))) as u32)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((4u64)) as i32))) as u32)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((1u64)) as i32))) as u32)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((8u64)) as i32))) as u32)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((4u64)) as i32))) as u32)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((1u64)) as i32))) as u32)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((4u64)) as i32))) as u32)); len = __nv; __nv };
    if (twt_session_stats_info::__bf_get_pm_responder_bit_valid(((params) as *const twt_session_stats_info))) != 0 {
        { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((1u64)) as i32))) as u32)); len = __nv; __nv };
    }
    return len;
}

// source line 1888
unsafe extern "C" fn osif_get_converted_twt_state(mut state: u32) -> u32 {
    match ((state) as i128) {
        0 => '__kf_sw_1: {
            return (0 as u32);
        },
        1 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (0 as u32);
        },
    }
    0 as u32
}

// source line 1903
unsafe extern "C" fn osif_twt_pack_get_params_resp_nlmsg(mut psoc: *mut wlan_objmgr_psoc, mut reply_skb: *mut sk_buff, mut params: *mut twt_session_stats_info, mut num_twt_session: i32) -> u32 {
    let mut config_attr: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut nla_params: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut state: u32 = 0 as u32;
    let mut converted_state: u32 = 0 as u32;
    let mut tsf_val: u64 = 0 as u64;
    let mut wake_duration: u32 = 0 as u32;
    let mut wake_intvl_mantis_us: u32 = 0 as u32;
    let mut wake_intvl_mantis_tu: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    let mut attr: i32 = 0 as i32;
    config_attr = nla_nest_start(reply_skb, (2 as i32));
    if (!(!(config_attr).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TWT: get_params nla_nest_start error\0".as_ptr()) as *const u8), ((b"osif_twt_pack_get_params_resp_nlmsg\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (num_twt_session))) { break '__kf_loop_1; }
            if ((((((*(params).wrapping_offset((i) as isize))).event_type) != ((((1 as i32)) as u32)))) && (((((*(params).wrapping_offset((i) as isize))).event_type) != ((((3 as i32)) as u32))))) {
                continue '__kf_loop_1;
            }
            nla_params = nla_nest_start(reply_skb, i);
            if (!(!(nla_params).is_null())) {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TWT: get_params nla_nest_start error\0".as_ptr()) as *const u8), ((b"osif_twt_pack_get_params_resp_nlmsg\0".as_ptr()) as *const u8));
                return (((4 as i32)) as u32);
            }
            attr = (15 as i32);
            if (nla_put(reply_skb, attr, (6 as i32), (((((&raw mut (((*(params).wrapping_offset((i) as isize))).peer_mac).bytes)) as *mut u8)) as *const core::ffi::c_void))) != 0 {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TWT: get_params failed to put mac_addr\0".as_ptr()) as *const u8), ((b"osif_twt_pack_get_params_resp_nlmsg\0".as_ptr()) as *const u8));
                return (((4 as i32)) as u32);
            }
            __qdf_trace_noop((((72 as i32)) as u32), ((b"TWT: get_params peer mac_addr %pM\0".as_ptr()) as *const u8), (((&raw mut (((*(params).wrapping_offset((i) as isize))).peer_mac).bytes)) as *mut u8));
            attr = (5 as i32);
            if (nla_put_u8(reply_skb, attr, ((((*(params).wrapping_offset((i) as isize))).dialog_id) as u8))) != 0 {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TWT: get_params failed to put dialog_id\0".as_ptr()) as *const u8), ((b"osif_twt_pack_get_params_resp_nlmsg\0".as_ptr()) as *const u8));
                return (((4 as i32)) as u32);
            }
            if (twt_session_stats_info::__bf_get_bcast(((((params).wrapping_offset((i) as isize))) as *const twt_session_stats_info))) != 0 {
                attr = (1 as i32);
                if (nla_put_flag(reply_skb, attr)) != 0 {
                    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TWT: get_params fail to put bcast\0".as_ptr()) as *const u8), ((b"osif_twt_pack_get_params_resp_nlmsg\0".as_ptr()) as *const u8));
                    return (((4 as i32)) as u32);
                }
            }
            if (twt_session_stats_info::__bf_get_trig(((((params).wrapping_offset((i) as isize))) as *const twt_session_stats_info))) != 0 {
                attr = (3 as i32);
                if (nla_put_flag(reply_skb, attr)) != 0 {
                    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TWT: get_params fail to put Trigger\0".as_ptr()) as *const u8), ((b"osif_twt_pack_get_params_resp_nlmsg\0".as_ptr()) as *const u8));
                    return (((4 as i32)) as u32);
                }
            }
            if (twt_session_stats_info::__bf_get_announ(((((params).wrapping_offset((i) as isize))) as *const twt_session_stats_info))) != 0 {
                attr = (4 as i32);
                if (nla_put_flag(reply_skb, attr)) != 0 {
                    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TWT: get_params fail to put Announce\0".as_ptr()) as *const u8), ((b"osif_twt_pack_get_params_resp_nlmsg\0".as_ptr()) as *const u8));
                    return (((4 as i32)) as u32);
                }
            }
            if (twt_session_stats_info::__bf_get_protection(((((params).wrapping_offset((i) as isize))) as *const twt_session_stats_info))) != 0 {
                attr = (7 as i32);
                if (nla_put_flag(reply_skb, attr)) != 0 {
                    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TWT: get_params fail to put Protect\0".as_ptr()) as *const u8), ((b"osif_twt_pack_get_params_resp_nlmsg\0".as_ptr()) as *const u8));
                    return (((4 as i32)) as u32);
                }
            }
            if (twt_session_stats_info::__bf_get_pm_responder_bit_valid(((((params).wrapping_offset((i) as isize))) as *const twt_session_stats_info))) != 0 {
                attr = (25 as i32);
                if (nla_put_u8(reply_skb, attr, ((twt_session_stats_info::__bf_get_pm_responder_bit(((((params).wrapping_offset((i) as isize))) as *const twt_session_stats_info))) as u8))) != 0 {
                    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TWT: fail to put pm responder mode\0".as_ptr()) as *const u8), ((b"osif_twt_pack_get_params_resp_nlmsg\0".as_ptr()) as *const u8));
                    return (((4 as i32)) as u32);
                }
            }
            if (!((twt_session_stats_info::__bf_get_info_frame_disabled(((((params).wrapping_offset((i) as isize))) as *const twt_session_stats_info))) != 0)) {
                attr = (14 as i32);
                if (nla_put_flag(reply_skb, attr)) != 0 {
                    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TWT: get_params put Info Enable fail\0".as_ptr()) as *const u8), ((b"osif_twt_pack_get_params_resp_nlmsg\0".as_ptr()) as *const u8));
                    return (((4 as i32)) as u32);
                }
            }
            attr = (9 as i32);
            wake_duration = { let __a: u32 = ((*(params).wrapping_offset((i) as isize))).wake_dura_us; let __b: u32 = (((256 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            if (nla_put_u32(reply_skb, attr, wake_duration)) != 0 {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TWT: get_params failed to put Wake duration\0".as_ptr()) as *const u8), ((b"osif_twt_pack_get_params_resp_nlmsg\0".as_ptr()) as *const u8));
                return (((4 as i32)) as u32);
            }
            wake_intvl_mantis_us = ((*(params).wrapping_offset((i) as isize))).wake_intvl_us;
            attr = (21 as i32);
            if (nla_put_u32(reply_skb, attr, wake_intvl_mantis_us)) != 0 {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TWT: get_params failed to put Wake Interval in us\0".as_ptr()) as *const u8), ((b"osif_twt_pack_get_params_resp_nlmsg\0".as_ptr()) as *const u8));
                return (((4 as i32)) as u32);
            }
            wake_intvl_mantis_tu = { let __a: u32 = ((*(params).wrapping_offset((i) as isize))).wake_intvl_us; let __b: u32 = (((1024 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            attr = (10 as i32);
            if (nla_put_u32(reply_skb, attr, wake_intvl_mantis_tu)) != 0 {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TWT: get_params failed to put Wake Interval\0".as_ptr()) as *const u8), ((b"osif_twt_pack_get_params_resp_nlmsg\0".as_ptr()) as *const u8));
                return (((4 as i32)) as u32);
            }
            __qdf_trace_noop((((72 as i32)) as u32), ((b"TWT: Send mantissa_us:%d, mantissa_tu:%d to userspace\0".as_ptr()) as *const u8), wake_intvl_mantis_us, wake_intvl_mantis_tu);
            attr = (6 as i32);
            if (nla_put_u8(reply_skb, attr, (0 as u8))) != 0 {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TWT: get_params put Wake Interval Exp failed\0".as_ptr()) as *const u8), ((b"osif_twt_pack_get_params_resp_nlmsg\0".as_ptr()) as *const u8));
                return (((4 as i32)) as u32);
            }
            tsf_val = ((((((((*(params).wrapping_offset((i) as isize))).sp_tsf_us_hi) as u64)) << (((32 as i32)) as u32))) | (((((*(params).wrapping_offset((i) as isize))).sp_tsf_us_lo) as u64)));
            __qdf_trace_noop((((72 as i32)) as u32), ((b"TWT: get_params dialog_id %d TSF = 0x%llx\0".as_ptr()) as *const u8), ((*(params).wrapping_offset((i) as isize))).dialog_id, tsf_val);
            attr = (13 as i32);
            if (wlan_cfg80211_nla_put_u64(reply_skb, attr, tsf_val)) != 0 {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TWT: get_params failed to put TSF Value\0".as_ptr()) as *const u8), ((b"osif_twt_pack_get_params_resp_nlmsg\0".as_ptr()) as *const u8));
                return (((4 as i32)) as u32);
            }
            attr = (20 as i32);
            state = ucfg_twt_get_session_state(psoc, (((&raw mut ((*(params).wrapping_offset((i) as isize))).peer_mac)) as *mut qdf_mac_addr), ((((*(params).wrapping_offset((i) as isize))).dialog_id) as u8));
            converted_state = osif_get_converted_twt_state(state);
            if (nla_put_u32(reply_skb, attr, converted_state)) != 0 {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TWT: get_params failed to put TWT state\0".as_ptr()) as *const u8), ((b"osif_twt_pack_get_params_resp_nlmsg\0".as_ptr()) as *const u8));
                return (((4 as i32)) as u32);
            }
            nla_nest_end(reply_skb, nla_params);
        }
    }
    nla_nest_end(reply_skb, config_attr);
    return (0 as u32);
}

// source line 2055
unsafe extern "C" fn osif_twt_send_get_params_resp(mut vdev: *mut wlan_objmgr_vdev, mut params: *mut twt_session_stats_info, mut num_twt_session: i32) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut osif_priv: *mut vdev_osif_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_osif_priv);
    let mut reply_skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut skb_len: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut qdf_status: u32 = 0 as u32;
    let mut wdev: *mut wireless_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wireless_dev);
    '__lbl_fail: {
        skb_len = (((((16 as u64)) as i32)) as u32);
        psoc = wlan_vdev_get_psoc(vdev);
        if (!(!(psoc).is_null())) {
            return (((4 as i32)) as u32);
        }
        osif_priv = wlan_vdev_get_ospriv(vdev);
        if (!(!(osif_priv).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: osif_priv is null\0".as_ptr()) as *const u8), ((b"osif_twt_send_get_params_resp\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        wdev = (*(osif_priv)).wdev;
        if (!(!(wdev).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wireless dev is null\0".as_ptr()) as *const u8), ((b"osif_twt_send_get_params_resp\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        { let __old = skb_len; let __nv = __old.wrapping_add((((((4 as u64)) as i32)) as u32)); skb_len = __nv; __nv };
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (((num_twt_session) as u32)))) { break '__kf_loop_1; }
                if ((((((*(params).wrapping_offset((i) as isize))).event_type) == ((((1 as i32)) as u32)))) || (((((*(params).wrapping_offset((i) as isize))).event_type) == ((((3 as i32)) as u32))))) {
                    { let __old = skb_len; let __nv = __old.wrapping_add(osif_twt_get_params_resp_len((params).wrapping_offset((i) as isize))); skb_len = __nv; __nv };
                }
            }
        }
        reply_skb = cfg80211_vendor_cmd_alloc_reply_skb((*(wdev)).wiphy, ((skb_len) as i32));
        if (!(!(reply_skb).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TWT: get_params alloc reply skb failed\0".as_ptr()) as *const u8), ((b"osif_twt_send_get_params_resp\0".as_ptr()) as *const u8));
            return (((2 as i32)) as u32);
        }
        qdf_status = osif_twt_pack_get_params_resp_nlmsg(psoc, reply_skb, params, num_twt_session);
        if (((0 as u32)) != (qdf_status)) {
            break '__lbl_fail;
        }
        if (cfg80211_vendor_cmd_reply(reply_skb)) != 0 {
            qdf_status = (((4 as i32)) as u32);
        }
        return qdf_status;
    } // label: fail
    kfree_skb(reply_skb);
    return qdf_status;
    0 as u32
}

// source line 2114
unsafe extern "C" fn osif_twt_get_peer_session_params(mut vdev: *mut wlan_objmgr_vdev, mut params: *mut twt_session_stats_info) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut num_twt_session: i32 = (0 as i32);
    let mut qdf_status: u32 = (((4 as i32)) as u32);
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        return qdf_status;
    }
    num_twt_session = ucfg_cp_stats_twt_get_peer_session_params(psoc, params);
    if (num_twt_session) != 0 {
        qdf_status = osif_twt_send_get_params_resp(vdev, params, num_twt_session);
    }
    return qdf_status;
}

// source line 2137
unsafe extern "C" fn osif_send_inactive_session_reply(mut vdev: *mut wlan_objmgr_vdev, mut params: *mut twt_session_stats_info) -> u32 {
    let mut qdf_status: u32 = 0 as u32;
    let mut num_twt_session: i32 = (0 as i32);
    ((*(params).wrapping_offset((num_twt_session) as isize))).event_type = (((3 as i32)) as u32);
    { let __old = num_twt_session; let __nv = (__old).wrapping_add(1); num_twt_session = __nv; __old };
    qdf_status = osif_twt_send_get_params_resp(vdev, params, num_twt_session);
    return qdf_status;
}

// source line 2153
unsafe extern "C" fn osif_twt_sap_get_session_params(mut vdev: *mut wlan_objmgr_vdev, mut twt_param_attr: *mut nlattr) -> i32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut tb: [*mut nlattr; 33] = core::mem::zeroed::<[*mut nlattr; 33]>();
    let mut num_peer: u16 = 0 as u16;
    let mut params: *mut twt_session_stats_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut twt_session_stats_info);
    let mut ret: i32 = 0 as i32;
    let mut id: i32 = 0 as i32;
    let mut id1: i32 = 0 as i32;
    let mut qdf_status: u32 = 0 as u32;
    let mut vdev_id: u8 = 0 as u8;
    let mut __ticks: u64 = 0 as u64;
    let mut rate_limited: bool = false;
    let mut __ticks__2: u64 = 0 as u64;
    let mut rate_limited__3: bool = false;
    '__lbl_done: {
        qdf_status = (((4 as i32)) as u32);
        ret = wlan_cfg80211_nla_parse_nested((((&raw mut (tb))) as *mut *mut nlattr), (32 as i32), ((twt_param_attr) as *const nlattr), (((&raw const (qca_wlan_vendor_twt_add_dialog_policy))) as *const nla_policy));
        if (ret) != 0 {
            return ret;
        }
        psoc = wlan_vdev_get_psoc(vdev);
        if (!(!(psoc).is_null())) {
            return ((22 as i32)).wrapping_neg();
        }
        num_peer = wlan_vdev_get_peer_count(vdev);
        params = ((__qdf_mem_malloc((((((((1 as i32)).wrapping_mul(((num_peer) as i32)))) as u64)).wrapping_mul((52u64))), ((b"osif_twt_sap_get_session_params\0".as_ptr()) as *const u8), (((2178 as i32)) as u32))) as *mut twt_session_stats_info);
        if (!(!(params).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        vdev_id = wlan_vdev_get_id(vdev);
        ((*(params).wrapping_offset(((0 as i32)) as isize))).vdev_id = ((vdev_id) as u32);
        id = (5 as i32);
        id1 = (15 as i32);
        if (((!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((id) as isize))).is_null()))) || ((!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((id1) as isize))).is_null())))) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TWT: get_params dialog_id or mac_addr is missing\0".as_ptr()) as *const u8), ((b"osif_twt_sap_get_session_params\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            break '__lbl_done;
        }
        ((*(params).wrapping_offset(((0 as i32)) as isize))).dialog_id = ((nla_get_u8((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((id) as isize))) as *const nlattr))) as u32);
        nla_memcpy((((((&raw mut (((*(params).wrapping_offset(((0 as i32)) as isize))).peer_mac).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((id1) as isize))) as *const nlattr), (6 as i32));
        if (((((qdf_is_macaddr_broadcast((((((&raw mut ((*(params).wrapping_offset(((0 as i32)) as isize))).peer_mac)) as *mut qdf_mac_addr)) as *const qdf_mac_addr))) as i32)) != 0) && (((((*(params).wrapping_offset(((0 as i32)) as isize))).dialog_id) != ((((255 as i32)) as u32))))) {
            { static mut __last_ticks__1: u64 = 0 as u64;
let mut __ticks__2: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__3: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__1).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__2))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Bcast MAC valid with dlg_id:%d but here dlg_id is:%d\0".as_ptr()) as *const u8), ((b"osif_twt_sap_get_session_params\0".as_ptr()) as *const u8), (255 as i32), ((*(params).wrapping_offset(((0 as i32)) as isize))).dialog_id);
    __last_ticks__1 = __ticks__2;
    rate_limited__3 = ((0 as i32)) != 0;
}
rate_limited__3 };
            break '__lbl_done;
        }
        if (!((((*(params).wrapping_offset(((0 as i32)) as isize))).dialog_id) != 0)) {
            ((*(params).wrapping_offset(((0 as i32)) as isize))).dialog_id = (((255 as i32)) as u32);
        }
        __qdf_trace_noop((((72 as i32)) as u32), ((b"TWT: get_params dialog_id %d and mac_addr %pM\0".as_ptr()) as *const u8), ((*(params).wrapping_offset(((0 as i32)) as isize))).dialog_id, (((&raw mut (((*(params).wrapping_offset(((0 as i32)) as isize))).peer_mac).bytes)) as *mut u8));
        qdf_status = osif_twt_get_peer_session_params(vdev, params);
    } // label: done
    __qdf_mem_free(((params) as *mut core::ffi::c_void));
    return qdf_status_to_os_return(qdf_status);
    0 as i32
}

// source line 2217
unsafe extern "C" fn osif_twt_sta_get_session_params(mut vdev: *mut wlan_objmgr_vdev, mut twt_param_attr: *mut nlattr) -> i32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut tb: [*mut nlattr; 33] = core::mem::zeroed::<[*mut nlattr; 33]>();
    let mut params: [twt_session_stats_info; 1] = { let mut __init: [twt_session_stats_info; 1] = core::mem::zeroed();
__init[0].vdev_id = (0 as u32);
__init };
    let mut ret: i32 = 0 as i32;
    let mut id: i32 = 0 as i32;
    let mut qdf_status: u32 = 0 as u32;
    let mut bcast_addr: qdf_mac_addr = { let mut __init: qdf_mac_addr = core::mem::zeroed();
__init.bytes[0] = (((255 as i32)) as u8);
__init.bytes[1] = (((255 as i32)) as u8);
__init.bytes[2] = (((255 as i32)) as u8);
__init.bytes[3] = (((255 as i32)) as u8);
__init.bytes[4] = (((255 as i32)) as u8);
__init.bytes[5] = (((255 as i32)) as u8);
__init };
    let mut peer_mac: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut vdev_id: u8 = 0 as u8;
    ret = wlan_cfg80211_nla_parse_nested((((&raw mut (tb))) as *mut *mut nlattr), (32 as i32), ((twt_param_attr) as *const nlattr), (((&raw const (qca_wlan_vendor_twt_add_dialog_policy))) as *const nla_policy));
    if (ret) != 0 {
        return ret;
    }
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    vdev_id = wlan_vdev_get_id(vdev);
    ((*((((&raw mut (params))) as *mut twt_session_stats_info)).wrapping_offset(((0 as i32)) as isize))).vdev_id = ((vdev_id) as u32);
    id = (5 as i32);
    if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((id) as isize))).is_null() {
        ((*((((&raw mut (params))) as *mut twt_session_stats_info)).wrapping_offset(((0 as i32)) as isize))).dialog_id = ((nla_get_u8((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((id) as isize))) as *const nlattr))) as u32);
    } else {
        ((*((((&raw mut (params))) as *mut twt_session_stats_info)).wrapping_offset(((0 as i32)) as isize))).dialog_id = (0 as u32);
    }
    if (osif_fill_peer_macaddr(vdev, (((&raw mut (peer_mac).bytes)) as *mut u8))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    if ((((*((((&raw mut (params))) as *mut twt_session_stats_info)).wrapping_offset(((0 as i32)) as isize))).dialog_id) <= ((((254 as i32)) as u32))) {
        qdf_copy_macaddr((((&raw mut ((*((((&raw mut (params))) as *mut twt_session_stats_info)).wrapping_offset(((0 as i32)) as isize))).peer_mac)) as *mut qdf_mac_addr), (((((&raw mut (peer_mac))) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
        __qdf_trace_noop((((72 as i32)) as u32), ((b"TWT: get_params peer mac_addr %pM\0".as_ptr()) as *const u8), (((&raw mut (((*((((&raw mut (params))) as *mut twt_session_stats_info)).wrapping_offset(((0 as i32)) as isize))).peer_mac).bytes)) as *mut u8));
    } else {
        qdf_copy_macaddr((((&raw mut ((*((((&raw mut (params))) as *mut twt_session_stats_info)).wrapping_offset(((0 as i32)) as isize))).peer_mac)) as *mut qdf_mac_addr), (((((&raw mut (bcast_addr))) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
    }
    if (!(ucfg_twt_is_setup_done(psoc, (((&raw mut (peer_mac))) as *mut qdf_mac_addr), ((((*((((&raw mut (params))) as *mut twt_session_stats_info)).wrapping_offset(((0 as i32)) as isize))).dialog_id) as u8)))) {
        __qdf_trace_noop((((72 as i32)) as u32), ((b"vdev%d: TWT session %d setup incomplete\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((*((((&raw mut (params))) as *mut twt_session_stats_info)).wrapping_offset(((0 as i32)) as isize))).dialog_id);
        qdf_status = osif_send_inactive_session_reply(vdev, (((&raw mut (params))) as *mut twt_session_stats_info));
        return qdf_status_to_os_return(qdf_status);
    }
    __qdf_trace_noop((((72 as i32)) as u32), ((b"TWT: get_params dialog_id %d and mac_addr %pM\0".as_ptr()) as *const u8), ((*((((&raw mut (params))) as *mut twt_session_stats_info)).wrapping_offset(((0 as i32)) as isize))).dialog_id, (((&raw mut (((*((((&raw mut (params))) as *mut twt_session_stats_info)).wrapping_offset(((0 as i32)) as isize))).peer_mac).bytes)) as *mut u8));
    qdf_status = osif_twt_get_peer_session_params(vdev, (((&raw mut (params))) as *mut twt_session_stats_info));
    return qdf_status_to_os_return(qdf_status);
}

// source line 2287
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_twt_get_session_req(mut vdev: *mut wlan_objmgr_vdev, mut twt_param_attr: *mut nlattr) -> i32 {
    let mut device_mode: u32 = wlan_vdev_mlme_get_opmode(vdev);
    match ((device_mode) as i128) {
        0 => '__kf_sw_1: {
            return osif_twt_sta_get_session_params(vdev, twt_param_attr);
        },
        1 => '__kf_sw_1: {
            return osif_twt_sap_get_session_params(vdev, twt_param_attr);
        },
        _ => '__kf_sw_1: {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TWT get session params is not supported on %s\0".as_ptr()) as *const u8), ((b"osif_twt_get_session_req\0".as_ptr()) as *const u8), qdf_opmode_str(device_mode));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        },
    }
    return ((95 as i32)).wrapping_neg();
}

// source line 2317
unsafe extern "C" fn osif_twt_request_session_traffic_stats(mut vdev: *mut wlan_objmgr_vdev, mut dialog_id: u32, mut peer_mac: *mut u8) -> u32 {
    let mut errno: i32 = 0 as i32;
    let mut status: u32 = (((4 as i32)) as u32);
    let mut event: *mut infra_cp_stats_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut infra_cp_stats_event);
    if (!(!(peer_mac).is_null())) {
        return status;
    }
    event = wlan_cfg80211_mc_twt_get_infra_cp_stats(vdev, dialog_id, peer_mac, (((&raw mut (errno))) as *mut i32));
    if (!(!(event).is_null())) {
        return ((errno) as u32);
    }
    status = osif_twt_get_stats_response(vdev, (*(event)).twt_infra_cp_stats, (*(event)).num_twt_infra_cp_stats);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TWT: Get_traffic_stats failed status: %d\0".as_ptr()) as *const u8), ((b"osif_twt_request_session_traffic_stats\0".as_ptr()) as *const u8), status);
    }
    __qdf_mem_free((((*(event)).twt_infra_cp_stats) as *mut core::ffi::c_void));
    __qdf_mem_free(((event) as *mut core::ffi::c_void));
    return status;
}

// source line 2343
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_twt_get_session_traffic_stats(mut vdev: *mut wlan_objmgr_vdev, mut twt_param_attr: *mut nlattr) -> i32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut tb: [*mut nlattr; 15] = core::mem::zeroed::<[*mut nlattr; 15]>();
    let mut ret: i32 = 0 as i32;
    let mut id: i32 = 0 as i32;
    let mut qdf_status: u32 = 0 as u32;
    let mut dialog_id: u32 = 0 as u32;
    let mut is_stats_tgt_cap_enabled: bool = false;
    let mut peer_mac: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    ret = wlan_cfg80211_nla_parse_nested((((&raw mut (tb))) as *mut *mut nlattr), (14 as i32), ((twt_param_attr) as *const nlattr), (((&raw const (qca_wlan_vendor_twt_stats_dialog_policy))) as *const nla_policy));
    if (ret) != 0 {
        return ret;
    }
    ucfg_twt_get_twt_stats_enabled(psoc, (((&raw mut (is_stats_tgt_cap_enabled))) as *mut bool));
    if (!(is_stats_tgt_cap_enabled)) {
        __qdf_trace_noop((((72 as i32)) as u32), ((b"TWT Stats not supported by target\0".as_ptr()) as *const u8));
        return ((95 as i32)).wrapping_neg();
    }
    if (osif_fill_peer_macaddr(vdev, (((&raw mut (peer_mac).bytes)) as *mut u8))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    if (((((ucfg_twt_is_command_in_progress(psoc, (((&raw mut (peer_mac))) as *mut qdf_mac_addr), (((255 as i32)) as u8), (((32 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) as i32)) != 0) || ((((ucfg_twt_is_command_in_progress(psoc, (((&raw mut (peer_mac))) as *mut qdf_mac_addr), (((255 as i32)) as u8), (((64 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) as i32)) != 0)) {
        qdf_trace_msg((((72 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Already TWT statistics or clear statistics exists\0".as_ptr()) as *const u8), ((b"osif_twt_get_session_traffic_stats\0".as_ptr()) as *const u8));
        return ((114 as i32)).wrapping_neg();
    }
    id = (1 as i32);
    if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((id) as isize))).is_null() {
        dialog_id = ((nla_get_u8((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((id) as isize))) as *const nlattr))) as u32);
    } else {
        dialog_id = (0 as u32);
    }
    __qdf_trace_noop((((72 as i32)) as u32), ((b"get_stats dialog_id %d\0".as_ptr()) as *const u8), dialog_id);
    __qdf_trace_noop((((72 as i32)) as u32), ((b"get_stats peer mac_addr %pM\0".as_ptr()) as *const u8), (((&raw mut (peer_mac).bytes)) as *mut u8));
    if (!(ucfg_twt_is_setup_done(psoc, (((&raw mut (peer_mac))) as *mut qdf_mac_addr), ((dialog_id) as u8)))) {
        __qdf_trace_noop((((72 as i32)) as u32), ((b"TWT session %d setup incomplete\0".as_ptr()) as *const u8), dialog_id);
        return ((11 as i32)).wrapping_neg();
    }
    ucfg_twt_set_command_in_progress(psoc, (((&raw mut (peer_mac))) as *mut qdf_mac_addr), ((dialog_id) as u8), (((32 as i32)) as u32));
    qdf_status = osif_twt_request_session_traffic_stats(vdev, dialog_id, (((&raw mut (peer_mac).bytes)) as *mut u8));
    ucfg_twt_set_command_in_progress(psoc, (((&raw mut (peer_mac))) as *mut qdf_mac_addr), ((dialog_id) as u8), (0 as u32));
    return qdf_status_to_os_return(qdf_status);
}

// source line 2413
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_twt_clear_session_traffic_stats(mut vdev: *mut wlan_objmgr_vdev, mut twt_param_attr: *mut nlattr) -> i32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut tb: [*mut nlattr; 15] = core::mem::zeroed::<[*mut nlattr; 15]>();
    let mut ret: i32 = 0 as i32;
    let mut id: i32 = 0 as i32;
    let mut dialog_id: u32 = 0 as u32;
    let mut is_stats_tgt_cap_enabled: bool = false;
    let mut status: u32 = 0 as u32;
    let mut peer_mac: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    ret = wlan_cfg80211_nla_parse_nested((((&raw mut (tb))) as *mut *mut nlattr), (14 as i32), ((twt_param_attr) as *const nlattr), (((&raw const (qca_wlan_vendor_twt_stats_dialog_policy))) as *const nla_policy));
    if (ret) != 0 {
        return ret;
    }
    ucfg_twt_get_twt_stats_enabled(psoc, (((&raw mut (is_stats_tgt_cap_enabled))) as *mut bool));
    if (!(is_stats_tgt_cap_enabled)) {
        __qdf_trace_noop((((72 as i32)) as u32), ((b"TWT Stats not supported by target\0".as_ptr()) as *const u8));
        return ((95 as i32)).wrapping_neg();
    }
    id = (1 as i32);
    if (!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((id) as isize))).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TWT Clear stats - dialog id param is must\0".as_ptr()) as *const u8), ((b"osif_twt_clear_session_traffic_stats\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((22 as i32)).wrapping_neg();
    }
    if (osif_fill_peer_macaddr(vdev, (((&raw mut (peer_mac).bytes)) as *mut u8))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    dialog_id = ((nla_get_u8((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((id) as isize))) as *const nlattr))) as u32);
    __qdf_trace_noop((((72 as i32)) as u32), ((b"dialog_id %d peer mac_addr %pM\0".as_ptr()) as *const u8), dialog_id, (((&raw mut (peer_mac).bytes)) as *mut u8));
    status = ucfg_twt_check_all_twt_support(psoc, dialog_id);
    if (((0 as u32)) != (status)) {
        __qdf_trace_noop((((72 as i32)) as u32), ((b"All TWT sessions not supported by target\0".as_ptr()) as *const u8));
        return ((95 as i32)).wrapping_neg();
    }
    if (((((ucfg_twt_is_command_in_progress(psoc, (((&raw mut (peer_mac))) as *mut qdf_mac_addr), (((255 as i32)) as u8), (((32 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) as i32)) != 0) || ((((ucfg_twt_is_command_in_progress(psoc, (((&raw mut (peer_mac))) as *mut qdf_mac_addr), (((255 as i32)) as u8), (((64 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) as i32)) != 0)) {
        qdf_trace_msg((((72 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Already TWT statistics or clear statistics exists\0".as_ptr()) as *const u8), ((b"osif_twt_clear_session_traffic_stats\0".as_ptr()) as *const u8));
        return ((114 as i32)).wrapping_neg();
    }
    if (!(ucfg_twt_is_setup_done(psoc, (((&raw mut (peer_mac))) as *mut qdf_mac_addr), ((dialog_id) as u8)))) {
        __qdf_trace_noop((((72 as i32)) as u32), ((b"TWT session %d setup incomplete\0".as_ptr()) as *const u8), dialog_id);
        return ((11 as i32)).wrapping_neg();
    }
    ret = wlan_cfg80211_mc_twt_clear_infra_cp_stats(vdev, dialog_id, (((&raw mut (peer_mac).bytes)) as *mut u8));
    return ret;
}

// source line 2490
#[inline(always)]
unsafe extern "C" fn osif_twt_convert_ac_value(mut ac_value: u32) -> u32 {
    match ((ac_value) as i128) {
        0 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        1 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        3 => '__kf_sw_1: {
            return (0 as u32);
        },
        4 => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
        _ => {}
    }
    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid enum: %u\0".as_ptr()) as *const u8), ((b"osif_twt_convert_ac_value\0".as_ptr()) as *const u8), ac_value);
    return (((4 as i32)) as u32);
}

// source line 2515
unsafe extern "C" fn osif_twt_add_ac_config(mut vdev: *mut wlan_objmgr_vdev, mut twt_ac: u32) -> i32 {
    let mut is_responder_en: bool = false;
    let mut ret: i32 = (0 as i32);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut device_mode: u32 = 0 as u32;
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    device_mode = wlan_vdev_mlme_get_opmode(vdev);
    if ((((twt_ac) < ((0 as u32)))) || (((twt_ac) > ((((3 as i32)) as u32))))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid AC parameter. Value: %d\0".as_ptr()) as *const u8), ((b"osif_twt_add_ac_config\0".as_ptr()) as *const u8), twt_ac);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((22 as i32)).wrapping_neg();
    }
    ucfg_twt_cfg_get_responder(psoc, (((&raw mut (is_responder_en))) as *mut bool));
    if ((((device_mode) == ((((1 as i32)) as u32)))) && ((((is_responder_en) as i32)) != 0)) {
        ret = ((ucfg_twt_ac_pdev_param_send(psoc, osif_twt_convert_ac_value(twt_ac))) as i32);
        return ret;
    }
    { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Undesired device mode. Mode: %d and responder: %d\0".as_ptr()) as *const u8), ((b"osif_twt_add_ac_config\0".as_ptr()) as *const u8), device_mode, ((is_responder_en) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
    return ((22 as i32)).wrapping_neg();
}

// source line 2548
unsafe extern "C" fn osif_twt_send_unavailability_mode(mut vdev: *mut wlan_objmgr_vdev, mut unavailability_mode: bool) -> i32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut is_requestor_enabled: bool = false;
    let mut status: u32 = 0 as u32;
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    ucfg_twt_cfg_get_requestor(psoc, (((&raw mut (is_requestor_enabled))) as *mut bool));
    if (!(is_requestor_enabled)) {
        return ((22 as i32)).wrapping_neg();
    }
    status = ucfg_twt_send_unavailability_mode(psoc, vdev, unavailability_mode);
    if (((0 as u32)) != (status)) {
        return qdf_status_to_os_return(status);
    }
    return (0 as i32);
}

// source line 2571
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_twt_set_param(mut vdev: *mut wlan_objmgr_vdev, mut twt_param_attr: *mut nlattr) -> i32 {
    let mut tb: [*mut nlattr; 3] = core::mem::zeroed::<[*mut nlattr; 3]>();
    let mut ret: i32 = 0 as i32;
    let mut attr_id: i32 = 0 as i32;
    let mut twt_ac: u32 = 0 as u32;
    ret = wlan_cfg80211_nla_parse_nested((((&raw mut (tb))) as *mut *mut nlattr), (2 as i32), ((twt_param_attr) as *const nlattr), (((&raw const (qca_wlan_vendor_twt_set_param_policy))) as *const nla_policy));
    if (ret) != 0 {
        return ret;
    }
    attr_id = (1 as i32);
    if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((attr_id) as isize))).is_null() {
        twt_ac = ((nla_get_u8((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((attr_id) as isize))) as *const nlattr))) as u32);
        __qdf_trace_noop((((72 as i32)) as u32), ((b"TWT_AC_CONFIG_VALUE: %d\0".as_ptr()) as *const u8), twt_ac);
        ret = osif_twt_add_ac_config(vdev, twt_ac);
        if (ret) != 0 {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Fail to set TWT AC parameter, errno %d\0".as_ptr()) as *const u8), ((b"osif_twt_set_param\0".as_ptr()) as *const u8), ret);
            return ret;
        }
    }
    attr_id = (2 as i32);
    if ((!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((attr_id) as isize))).is_null()) && ((nla_get_flag((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((attr_id) as isize))) as *const nlattr))) != 0)) {
        __qdf_trace_noop((((72 as i32)) as u32), ((b"vdev:%d unavailability_mode set\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
        ret = osif_twt_send_unavailability_mode(vdev, ((1 as i32)) != 0);
        if (ret) != 0 {
            return ret;
        }
    }
    attr_id = (2 as i32);
    if ((!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((attr_id) as isize))).is_null()) && ((nla_get_flag((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((attr_id) as isize))) as *const nlattr))) != 0)) {
        __qdf_trace_noop((((72 as i32)) as u32), ((b"vdev:%d unavailability_mode set\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
        ret = osif_twt_send_unavailability_mode(vdev, ((1 as i32)) != 0);
        if (ret) != 0 {
            return ret;
        }
    }
    return ret;
}

// source line 2623
unsafe extern "C" fn osif_twt_teardown_req_retry(mut vdev: *mut wlan_objmgr_vdev, mut psoc: *mut wlan_objmgr_psoc, mut params: twt_del_dialog_param) {
    let mut retries: i32 = (1 as i32);
    let mut ret: i32 = 0 as i32;
    '__kf_loop_1: while ((retries) < ((10 as i32))) {
        qdf_sleep((((500 as i32)) as u32));
        __qdf_trace_noop((((72 as i32)) as u32), ((b"Implicitly TWT teardown req retry count:%d\0".as_ptr()) as *const u8), retries);
        ret = osif_send_sta_twt_teardown_req(vdev, psoc, (((&raw mut (params))) as *mut twt_del_dialog_param));
        if ((ret) != (((16 as i32)).wrapping_neg())) {
            break '__kf_loop_1;
        }
        { let __old = retries; let __nv = (__old).wrapping_add(1); retries = __nv; __old };
    }
    if ((retries) >= ((10 as i32))) {
        __qdf_trace_noop((((72 as i32)) as u32), ((b"TWT Del Dialog req max retries reached\0".as_ptr()) as *const u8));
    }
}

// source line 2643
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __osif_twt_work_handler(mut vdev: *mut wlan_objmgr_vdev) {
    let mut params: twt_del_dialog_param = { let mut __init: twt_del_dialog_param = core::mem::zeroed();
__init.vdev_id = (0 as u32);
__init };
    let mut twt_work_params: twt_work_params = { let mut __init: twt_work_params = core::mem::zeroed();
__init };
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut vdev_id: u8 = 0 as u8;
    let mut next_action: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"__osif_twt_work_handler\0".as_ptr()) as *const u8));
        return;
    }
    vdev_id = wlan_vdev_get_id(vdev);
    ucfg_twt_get_work_params(vdev, (((&raw mut (twt_work_params))) as *mut twt_work_params), (((&raw mut (next_action))) as *mut u32));
    if ((next_action) != ((((1 as i32)) as u32))) {
        __qdf_trace_noop((((72 as i32)) as u32), ((b"Do not send STA teardown req as TWT renegotiation or power save work is not scheduled\0".as_ptr()) as *const u8));
        return;
    }
    qdf_copy_macaddr((((&raw mut (params).peer_macaddr)) as *mut qdf_mac_addr), (((((&raw mut (twt_work_params).peer_macaddr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
    (params).dialog_id = (twt_work_params).dialog_id;
    (params).vdev_id = ((vdev_id) as u32);
    ret = osif_send_sta_twt_teardown_req(vdev, psoc, (((&raw mut (params))) as *mut twt_del_dialog_param));
    if ((((ret) == (((16 as i32)).wrapping_neg()))) && (((((twt_work_params).is_ps_disabled) as i32)) != 0)) {
        osif_twt_teardown_req_retry(vdev, psoc, params);
    }
}

// source line 2681
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_twt_work_handler(mut data: *mut core::ffi::c_void) {
    let mut vdev: *mut wlan_objmgr_vdev = ((data) as *mut wlan_objmgr_vdev);
    let mut net_dev: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    let mut r#priv: *mut vdev_osif_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_osif_priv);
    let mut errno: i32 = 0 as i32;
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null\0".as_ptr()) as *const u8), ((b"osif_twt_work_handler\0".as_ptr()) as *const u8));
        return;
    }
    r#priv = wlan_vdev_get_ospriv(vdev);
    if (((((!(!(r#priv).is_null()))) || ((!(!((*(r#priv)).wdev).is_null()))))) || ((!(!((*((*(r#priv)).wdev)).netdev).is_null())))) {
        return;
    }
    net_dev = (*((*(r#priv)).wdev)).netdev;
    errno = __osif_vdev_sync_op_start(net_dev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"osif_twt_work_handler\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return;
    }
    __osif_twt_work_handler(vdev);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"osif_twt_work_handler\0".as_ptr()) as *const u8));
}

// source line 2708
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_twt_create_work(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    qdf_create_work((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((&raw mut (*(vdev)).twt_work)) as *mut __qdf_work_t), Some(osif_twt_work_handler), ((vdev) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 2716
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_twt_destroy_work(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    qdf_flush_work((((&raw mut (*(vdev)).twt_work)) as *mut __qdf_work_t));
    qdf_destroy_work((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((&raw mut (*(vdev)).twt_work)) as *mut __qdf_work_t));
    return (0 as u32);
}

