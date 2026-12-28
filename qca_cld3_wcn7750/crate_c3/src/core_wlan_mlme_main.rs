// ===========================================================================
// LAYER 1: Module Core Logic — wlan_mlme_main
// Source: qcom/opensource/wlan/qcacld-3.0/components/mlme/core/src/wlan_mlme_main.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 52
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_get_rx_ops(mut psoc: *mut wlan_objmgr_psoc) -> *mut wlan_mlme_rx_ops {
    let mut psoc_ext_priv: *mut wlan_mlme_psoc_ext_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_psoc_ext_obj);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc object is NULL\0".as_ptr()) as *const u8), ((b"mlme_get_rx_ops\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_rx_ops);
    }
    psoc_ext_priv = wlan_psoc_mlme_get_ext_hdl(psoc);
    if (!(!(psoc_ext_priv).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc legacy private object is NULL\0".as_ptr()) as *const u8), ((b"mlme_get_rx_ops\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_rx_ops);
    }
    return (((&raw mut (*(psoc_ext_priv)).mlme_rx_ops)) as *mut wlan_mlme_rx_ops);
}

// source line 69
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_register_rx_ops(mut rx_ops: *mut wlan_mlme_rx_ops) {
    (*(rx_ops)).peer_oper_mode_eventid = Some(wlan_mlme_set_peer_indicated_ch_width);
}

// source line 74
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_get_psoc_ext_obj_fl(mut psoc: *mut wlan_objmgr_psoc, mut func: *const u8, mut line: u32) -> *mut wlan_mlme_psoc_ext_obj {
    return wlan_psoc_mlme_get_ext_hdl(psoc);
}

// source line 82
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_get_dynamic_vdev_config(mut vdev: *mut wlan_objmgr_vdev) -> *mut wlan_mlme_nss_chains {
    let mut mlme_priv: *mut mlme_legacy_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"mlme_get_dynamic_vdev_config\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_nss_chains);
    }
    return (((&raw mut (*(mlme_priv)).dynamic_cfg)) as *mut wlan_mlme_nss_chains);
}

// source line 108
unsafe extern "C" fn mlme_fill_freq_in_scan_start_request(mut vdev: *mut wlan_objmgr_vdev, mut req: *mut scan_start_request) -> u32 {
    let mut range: *const bonded_channel_freq = (core::ptr::null_mut::<core::ffi::c_void>() as *const bonded_channel_freq);
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    let mut associated_ch_width: u32 = 0 as u32;
    let mut i: u8 = 0 as u8;
    let mut scan_chan_list: *mut chan_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut chan_list);
    let mut first_freq: u32 = 0 as u32;
    let mut operation_chan_freq: u32 = 0 as u32;
    let mut sec_2g_freq: u32 = 0 as u32;
    let mut chan_buff: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut buff_len: u32 = 0 as u32;
    let mut buff_num: u32 = (0 as u32);
    let mut chan_count: u32 = (0 as u32);
    mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        return (((16 as i32)) as u32);
    }
    operation_chan_freq = wlan_get_operation_chan_freq(vdev);
    associated_ch_width = (((*(mlme_priv)).connect_info).assoc_chan_info).assoc_ch_width;
    if ((associated_ch_width) == ((((8 as i32)) as u32))) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d : Invalid associated ch width for freq %d\0".as_ptr()) as *const u8), ((*(req)).scan_req).vdev_id, operation_chan_freq);
        return (((16 as i32)) as u32);
    }
    ((*(req)).scan_req).dwell_time_passive = (((40 as i32)) as u32);
    ((*(req)).scan_req).dwell_time_passive_6g = (((40 as i32)) as u32);
    if ((associated_ch_width) == ((0 as u32))) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d :Trigger scan for associated freq %d bw %d\0".as_ptr()) as *const u8), ((*(req)).scan_req).vdev_id, operation_chan_freq, associated_ch_width);
        (((*(req)).scan_req).chan_list).num_chan = (((1 as i32)) as u8);
        ((*((((&raw mut (((*(req)).scan_req).chan_list).chan)) as *mut chan_info)).wrapping_offset(((0 as i32)) as isize))).freq = operation_chan_freq;
        return (0 as u32);
    }
    if (((((wlan_reg_is_24ghz_ch_freq(operation_chan_freq)) as i32)) != 0) && (((associated_ch_width) == ((((1 as i32)) as u32))))) {
        sec_2g_freq = (((*(mlme_priv)).connect_info).assoc_chan_info).sec_2g_freq;
        if (!((sec_2g_freq) != 0)) {
            __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d : Invalid sec 2g freq for freq: %d\0".as_ptr()) as *const u8), ((*(req)).scan_req).vdev_id, operation_chan_freq);
            return (((16 as i32)) as u32);
        }
        if ((operation_chan_freq) > (sec_2g_freq)) {
            ((*((((&raw mut (((*(req)).scan_req).chan_list).chan)) as *mut chan_info)).wrapping_offset(((0 as i32)) as isize))).freq = sec_2g_freq;
            ((*((((&raw mut (((*(req)).scan_req).chan_list).chan)) as *mut chan_info)).wrapping_offset(((1 as i32)) as isize))).freq = operation_chan_freq;
        } else {
            ((*((((&raw mut (((*(req)).scan_req).chan_list).chan)) as *mut chan_info)).wrapping_offset(((0 as i32)) as isize))).freq = operation_chan_freq;
            ((*((((&raw mut (((*(req)).scan_req).chan_list).chan)) as *mut chan_info)).wrapping_offset(((1 as i32)) as isize))).freq = sec_2g_freq;
        }
        (((*(req)).scan_req).chan_list).num_chan = (((2 as i32)) as u8);
        return (0 as u32);
    }
    range = wlan_reg_get_bonded_chan_entry(operation_chan_freq, associated_ch_width, (0 as u32));
    if (!(!(range).is_null())) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d: Invalid freq range for freq: %d bw: %d\0".as_ptr()) as *const u8), ((*(req)).scan_req).vdev_id, operation_chan_freq, associated_ch_width);
        return (((16 as i32)) as u32);
    }
    scan_chan_list = ((__qdf_mem_malloc((1228u64), ((b"mlme_fill_freq_in_scan_start_request\0".as_ptr()) as *const u8), (((180 as i32)) as u32))) as *mut chan_list);
    if (!(!(scan_chan_list).is_null())) {
        return (((2 as i32)) as u32);
    }
    (*(scan_chan_list)).num_chan = (0 as u8);
    first_freq = (((*(range)).start_freq) as u32);
    {
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = first_freq; let __nv = __old.wrapping_add((((20 as i32)) as u32)); first_freq = __nv; __nv }; }
            if !(((first_freq) <= ((((*(range)).end_freq) as u32)))) { break '__kf_loop_1; }
            ((*((((&raw mut (*(scan_chan_list)).chan)) as *mut chan_info)).wrapping_offset(((*(scan_chan_list)).num_chan) as isize))).freq = first_freq;
            { let __lp = ((&raw mut (*(scan_chan_list)).num_chan)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        }
    }
    (((*(req)).scan_req).chan_list).num_chan = (*(scan_chan_list)).num_chan;
    __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d : freq %d bw %d, range [%d-%d], Total freq %d\0".as_ptr()) as *const u8), ((*(req)).scan_req).vdev_id, operation_chan_freq, associated_ch_width, (((*(range)).start_freq) as i32), (((*(range)).end_freq) as i32), (((((*(req)).scan_req).chan_list).num_chan) as i32));
    buff_len = (((((((if (((((((*(req)).scan_req).chan_list).num_chan) as i32)) < ((39 as i32))) { (((((*(req)).scan_req).chan_list).num_chan) as i32) } else { (39 as i32) })).wrapping_mul((5 as i32)))).wrapping_add((1 as i32)))) as u32);
    chan_buff = ((__qdf_mem_malloc(((buff_len) as u64), ((b"mlme_fill_freq_in_scan_start_request\0".as_ptr()) as *const u8), (((202 as i32)) as u32))) as *mut u8);
    if (!(!(chan_buff).is_null())) {
        __qdf_mem_free(((scan_chan_list) as *mut core::ffi::c_void));
        return (((2 as i32)) as u32);
    }
    {
        i = (0 as u8);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((((*(req)).scan_req).chan_list).num_chan) as i32)))) { break '__kf_loop_2; }
            ((*((((&raw mut (((*(req)).scan_req).chan_list).chan)) as *mut chan_info)).wrapping_offset((i) as isize))).freq = ((*((((&raw mut (*(scan_chan_list)).chan)) as *mut chan_info)).wrapping_offset((i) as isize))).freq;
            { let __old = buff_num; let __nv = __old.wrapping_add(((scnprintf((chan_buff).wrapping_offset((buff_num) as isize), ((((buff_len).wrapping_sub(buff_num))) as u64), ((b" %d\0".as_ptr()) as *const u8), ((*((((&raw mut (((*(req)).scan_req).chan_list).chan)) as *mut chan_info)).wrapping_offset((i) as isize))).freq)) as u32)); buff_num = __nv; __nv };
            { let __old = chan_count; let __nv = (__old).wrapping_add(1); chan_count = __nv; __old };
            if ((chan_count) >= ((((39 as i32)) as u32))) {
                __qdf_trace_noop((((104 as i32)) as u32), ((b"Freq list: %s\0".as_ptr()) as *const u8), chan_buff);
                buff_num = (0 as u32);
                chan_count = (0 as u32);
            }
        }
    }
    if (buff_num) != 0 {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"Freq list: %s\0".as_ptr()) as *const u8), chan_buff);
    }
    __qdf_mem_free(((chan_buff) as *mut core::ffi::c_void));
    __qdf_mem_free(((scan_chan_list) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 231
unsafe extern "C" fn mlme_get_scan_phy_mode() -> u32 {
    return (((28 as i32)) as u32);
}

// source line 237
unsafe extern "C" fn wlan_scan_get_11be_scan_phy_mode(mut ch_phymode: u32) -> u32 {
    let mut scan_phymode: u32 = 0 as u32;
    match ((ch_phymode) as i128) {
        31 => '__kf_sw_1: {
            scan_phymode = (((24 as i32)) as u32);
            break '__kf_sw_1;
        },
        32 => '__kf_sw_1: {
            scan_phymode = (((31 as i32)) as u32);
            break '__kf_sw_1;
        },
        33 => '__kf_sw_1: {
            scan_phymode = (((25 as i32)) as u32);
            break '__kf_sw_1;
        },
        36 => '__kf_sw_1: {
            scan_phymode = (((32 as i32)) as u32);
            break '__kf_sw_1;
        },
        37 => '__kf_sw_1: {
            scan_phymode = (((26 as i32)) as u32);
            break '__kf_sw_1;
        },
        38 => '__kf_sw_1: {
            scan_phymode = (((33 as i32)) as u32);
            break '__kf_sw_1;
        },
        39 => '__kf_sw_1: {
            scan_phymode = (((28 as i32)) as u32);
            break '__kf_sw_1;
        },
        40 => '__kf_sw_1: {
            scan_phymode = (((30 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            scan_phymode = (((34 as i32)) as u32);
            break '__kf_sw_1;
        },
    }
    return scan_phymode;
}

// source line 295
unsafe extern "C" fn wlan_scan_get_scan_phy_mode(mut vdev: *mut wlan_objmgr_vdev, mut op_freq: u32, mut vdev_id: u32) -> u32 {
    let mut des_chan: *mut wlan_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_channel);
    let mut scan_phymode: u32 = (((34 as i32)) as u32);
    des_chan = wlan_vdev_mlme_get_des_chan(vdev);
    if (!(!(des_chan).is_null())) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d : des_chan is null\0".as_ptr()) as *const u8), vdev_id);
        return scan_phymode;
    }
    match (((*(des_chan)).ch_phymode) as i128) {
        1 => '__kf_sw_1: {
            scan_phymode = (0 as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            scan_phymode = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            scan_phymode = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            scan_phymode = (((3 as i32)) as u32);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            scan_phymode = (((4 as i32)) as u32);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            scan_phymode = (((5 as i32)) as u32);
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            scan_phymode = (((6 as i32)) as u32);
            break '__kf_sw_1;
        },
        10 => '__kf_sw_1: {
            scan_phymode = (((7 as i32)) as u32);
            break '__kf_sw_1;
        },
        11 => '__kf_sw_1: {
            scan_phymode = (((8 as i32)) as u32);
            break '__kf_sw_1;
        },
        13 => '__kf_sw_1: {
            scan_phymode = (((9 as i32)) as u32);
            break '__kf_sw_1;
        },
        17 => '__kf_sw_1: {
            scan_phymode = (((10 as i32)) as u32);
            break '__kf_sw_1;
        },
        12 => '__kf_sw_1: {
            scan_phymode = (((11 as i32)) as u32);
            break '__kf_sw_1;
        },
        16 => '__kf_sw_1: {
            scan_phymode = (((12 as i32)) as u32);
            break '__kf_sw_1;
        },
        18 => '__kf_sw_1: {
            scan_phymode = (((13 as i32)) as u32);
            break '__kf_sw_1;
        },
        20 => '__kf_sw_1: {
            scan_phymode = (((14 as i32)) as u32);
            break '__kf_sw_1;
        },
        19 => '__kf_sw_1: {
            scan_phymode = (((15 as i32)) as u32);
            break '__kf_sw_1;
        },
        21 => '__kf_sw_1: {
            scan_phymode = (((16 as i32)) as u32);
            break '__kf_sw_1;
        },
        22 => '__kf_sw_1: {
            scan_phymode = (((21 as i32)) as u32);
            break '__kf_sw_1;
        },
        23 => '__kf_sw_1: {
            scan_phymode = (((17 as i32)) as u32);
            break '__kf_sw_1;
        },
        26 => '__kf_sw_1: {
            scan_phymode = (((22 as i32)) as u32);
            break '__kf_sw_1;
        },
        27 => '__kf_sw_1: {
            scan_phymode = (((18 as i32)) as u32);
            break '__kf_sw_1;
        },
        28 => '__kf_sw_1: {
            scan_phymode = (((23 as i32)) as u32);
            break '__kf_sw_1;
        },
        30 => '__kf_sw_1: {
            scan_phymode = (((19 as i32)) as u32);
            break '__kf_sw_1;
        },
        29 => '__kf_sw_1: {
            scan_phymode = (((20 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            scan_phymode = (((34 as i32)) as u32);
            break '__kf_sw_1;
        },
    }
    if ((scan_phymode) != ((((34 as i32)) as u32))) {
        return scan_phymode;
    }
    scan_phymode = wlan_scan_get_11be_scan_phy_mode((*(des_chan)).ch_phymode);
    return scan_phymode;
}

// source line 401
unsafe extern "C" fn mlme_get_scan_phy_mode_for_chan_load(mut scan_ch_width: u32) -> u32 {
    let mut scan_phymode: u32 = (((34 as i32)) as u32);
    match ((scan_ch_width) as i128) {
        0 => '__kf_sw_1: {
            scan_phymode = (((24 as i32)) as u32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            scan_phymode = (((25 as i32)) as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            scan_phymode = (((26 as i32)) as u32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            scan_phymode = (((28 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            __qdf_trace_noop((((104 as i32)) as u32), ((b"11BE: Invalid scan_ch_width:%d\0".as_ptr()) as *const u8), scan_ch_width);
            break '__kf_sw_1;
        },
    }
    return scan_phymode;
}

// source line 480
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_update_freq_in_scan_start_req(mut vdev: *mut wlan_objmgr_vdev, mut req: *mut scan_start_request, mut scan_ch_width: u32, mut scan_freq: u32, mut cen320_freq: u32) -> u32 {
    let mut range: *const bonded_channel_freq = (core::ptr::null_mut::<core::ffi::c_void>() as *const bonded_channel_freq);
    let mut num_chan: u8 = 0 as u8;
    let mut op_freq: u32 = 0 as u32;
    let mut center_20_freq: u32 = 0 as u32;
    let mut start_freq: u32 = 0 as u32;
    let mut end_freq: u32 = 0 as u32;
    let mut phymode: u32 = (((34 as i32)) as u32);
    let mut vdev_id: u8 = ((*(vdev)).vdev_objmgr).vdev_id;
    if ((scan_freq) != ((((102 as i32)) as u32))) {
        op_freq = scan_freq;
    } else {
        op_freq = wlan_get_operation_chan_freq(vdev);
    }
    __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d :op_freq:%d, cen320_freq:%d, scan_ch_width: %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), op_freq, cen320_freq, scan_ch_width);
    if ((scan_ch_width) == ((((7 as i32)) as u32))) {
        if (!((cen320_freq) != 0)) {
            return (((16 as i32)) as u32);
        }
        range = wlan_reg_get_bonded_chan_entry(op_freq, scan_ch_width, cen320_freq);
        if (!(!(range).is_null())) {
            __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d : range is null for freq %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), op_freq);
            return (((16 as i32)) as u32);
        }
        phymode = mlme_get_scan_phy_mode();
        if ((phymode) == ((((34 as i32)) as u32))) {
            __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d : invalid scan phymode for freq %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), op_freq);
            return (((16 as i32)) as u32);
        }
        start_freq = (((*(range)).start_freq) as u32);
        end_freq = (((*(range)).end_freq) as u32);
        center_20_freq = ((start_freq).wrapping_add((((140 as i32)) as u32)));
        if ((op_freq) > (center_20_freq)) {
            end_freq = op_freq;
        } else {
            start_freq = op_freq;
        }
        num_chan = (((*(req)).scan_req).chan_list).num_chan;
        ((*((((&raw mut (((*(req)).scan_req).chan_list).chan)) as *mut chan_info)).wrapping_offset((num_chan) as isize))).freq = start_freq;
        ((*((((&raw mut (((*(req)).scan_req).chan_list).chan)) as *mut chan_info)).wrapping_offset((num_chan) as isize))).phymode = phymode;
        { let __old = num_chan; let __nv = __old.wrapping_add((((1 as i32)) as u8)); num_chan = __nv; __nv };
        ((*((((&raw mut (((*(req)).scan_req).chan_list).chan)) as *mut chan_info)).wrapping_offset((num_chan) as isize))).freq = end_freq;
        ((*((((&raw mut (((*(req)).scan_req).chan_list).chan)) as *mut chan_info)).wrapping_offset((num_chan) as isize))).phymode = phymode;
        { let __old = num_chan; let __nv = __old.wrapping_add((((1 as i32)) as u8)); num_chan = __nv; __nv };
        (((*(req)).scan_req).chan_list).num_chan = num_chan;
    } else {
        if ((scan_freq) != ((((102 as i32)) as u32))) {
            phymode = mlme_get_scan_phy_mode_for_chan_load(scan_ch_width);
        } else {
            phymode = wlan_scan_get_scan_phy_mode(vdev, op_freq, ((vdev_id) as u32));
        }
        if ((phymode) == ((((34 as i32)) as u32))) {
            __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d : invalid scan phymode for freq %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), op_freq);
            return (((16 as i32)) as u32);
        }
        num_chan = (((*(req)).scan_req).chan_list).num_chan;
        ((*((((&raw mut (((*(req)).scan_req).chan_list).chan)) as *mut chan_info)).wrapping_offset((num_chan) as isize))).freq = op_freq;
        ((*((((&raw mut (((*(req)).scan_req).chan_list).chan)) as *mut chan_info)).wrapping_offset((num_chan) as isize))).phymode = phymode;
        { let __lp = ((&raw mut (((*(req)).scan_req).chan_list).num_chan)) as *mut u8; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u8)); *__lp = __nv; __nv };
    }
    return (0 as u32);
}

// source line 568
unsafe extern "C" fn mlme_update_freq_from_link_ctx(mut links_info: *mut mlo_link_info, mut req: *mut scan_start_request) -> u32 {
    let mut range: *const bonded_channel_freq = (core::ptr::null_mut::<core::ffi::c_void>() as *const bonded_channel_freq);
    let mut num_chan: u8 = 0 as u8;
    let mut op_freq: u32 = 0 as u32;
    let mut center_20_freq: u32 = 0 as u32;
    let mut start_freq: u32 = 0 as u32;
    let mut end_freq: u32 = 0 as u32;
    let mut phymode: u32 = 0 as u32;
    let mut scan_ch_width: u32 = 0 as u32;
    let mut link_chan_info: *mut wlan_channel = (*(links_info)).link_chan_info;
    if (!(!(link_chan_info).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: link chan info is null\0".as_ptr()) as *const u8), ((b"mlme_update_freq_from_link_ctx\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    op_freq = (((*(link_chan_info)).ch_freq) as u32);
    phymode = wlan_scan_get_11be_scan_phy_mode((*(link_chan_info)).ch_phymode);
    if ((phymode) == ((((34 as i32)) as u32))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid scan phymode for freq %d\0".as_ptr()) as *const u8), ((b"mlme_update_freq_from_link_ctx\0".as_ptr()) as *const u8), op_freq);
        return (((4 as i32)) as u32);
    }
    scan_ch_width = wlan_mlme_get_ch_width_from_phymode((*(link_chan_info)).ch_phymode);
    if ((scan_ch_width) == ((((7 as i32)) as u32))) {
        range = wlan_reg_get_bonded_chan_entry(op_freq, scan_ch_width, (*(link_chan_info)).ch_cfreq2);
        if (!(!(range).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: range is null for freq %d center freq %d\0".as_ptr()) as *const u8), ((b"mlme_update_freq_from_link_ctx\0".as_ptr()) as *const u8), op_freq, (*(link_chan_info)).ch_cfreq2);
            return (((29 as i32)) as u32);
        }
        start_freq = (((*(range)).start_freq) as u32);
        end_freq = (((*(range)).end_freq) as u32);
        center_20_freq = ((start_freq).wrapping_add((((140 as i32)) as u32)));
        if ((op_freq) > (center_20_freq)) {
            end_freq = op_freq;
        } else {
            start_freq = op_freq;
        }
        __qdf_trace_noop((((104 as i32)) as u32), ((b"op_freq:%d, c_freq:%d, start_freq:%d, end_freq:%d\0".as_ptr()) as *const u8), op_freq, center_20_freq, start_freq, end_freq);
        num_chan = (((*(req)).scan_req).chan_list).num_chan;
        ((*((((&raw mut (((*(req)).scan_req).chan_list).chan)) as *mut chan_info)).wrapping_offset((num_chan) as isize))).freq = start_freq;
        ((*((((&raw mut (((*(req)).scan_req).chan_list).chan)) as *mut chan_info)).wrapping_offset((num_chan) as isize))).phymode = phymode;
        { let __old = num_chan; let __nv = __old.wrapping_add((((1 as i32)) as u8)); num_chan = __nv; __nv };
        ((*((((&raw mut (((*(req)).scan_req).chan_list).chan)) as *mut chan_info)).wrapping_offset((num_chan) as isize))).freq = end_freq;
        ((*((((&raw mut (((*(req)).scan_req).chan_list).chan)) as *mut chan_info)).wrapping_offset((num_chan) as isize))).phymode = phymode;
        { let __old = num_chan; let __nv = __old.wrapping_add((((1 as i32)) as u8)); num_chan = __nv; __nv };
        (((*(req)).scan_req).chan_list).num_chan = num_chan;
    } else {
        num_chan = (((*(req)).scan_req).chan_list).num_chan;
        ((*((((&raw mut (((*(req)).scan_req).chan_list).chan)) as *mut chan_info)).wrapping_offset((num_chan) as isize))).freq = op_freq;
        ((*((((&raw mut (((*(req)).scan_req).chan_list).chan)) as *mut chan_info)).wrapping_offset((num_chan) as isize))).phymode = phymode;
        { let __lp = ((&raw mut (((*(req)).scan_req).chan_list).num_chan)) as *mut u8; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u8)); *__lp = __nv; __nv };
    }
    return (0 as u32);
}

// source line 642
unsafe extern "C" fn mlme_fill_freq_in_mlo_wide_band_scan_start_req(mut vdev: *mut wlan_objmgr_vdev, mut req: *mut scan_start_request) -> u32 {
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut i: u8 = 0 as u8;
    let mut status: u32 = 0 as u32;
    let mut link_ctx: *mut mlo_link_switch_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_switch_context);
    mlo_dev_ctx = (*(vdev)).mlo_dev_ctx;
    if (!(!(mlo_dev_ctx).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d :mlo_dev_ctx is NULL\0".as_ptr()) as *const u8), ((b"mlme_fill_freq_in_mlo_wide_band_scan_start_req\0".as_ptr()) as *const u8), ((*(req)).scan_req).vdev_id);
        return (((29 as i32)) as u32);
    }
    link_ctx = (*(mlo_dev_ctx)).link_ctx;
    if (!(!(link_ctx).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d :mlo_link_ctx is NULL\0".as_ptr()) as *const u8), ((b"mlme_fill_freq_in_mlo_wide_band_scan_start_req\0".as_ptr()) as *const u8), ((*(req)).scan_req).vdev_id);
        return (((29 as i32)) as u32);
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as i32)) < ((3 as i32)))) && (((((((*((((&raw mut (*(link_ctx)).links_info)) as *mut mlo_link_info)).wrapping_offset((i) as isize))).link_id) as i32)) != ((255 as i32)))))) { break '__kf_loop_1; }
            status = mlme_update_freq_from_link_ctx((((((((&raw mut (*(link_ctx)).links_info)) as *mut mlo_link_info)).wrapping_offset((i) as isize))) as *mut mlo_link_info), req);
            if (((0 as u32)) != (status)) {
                __qdf_trace_noop((((104 as i32)) as u32), ((b"freq update fails for link id %d\0".as_ptr()) as *const u8), ((((*((((&raw mut (*(link_ctx)).links_info)) as *mut mlo_link_info)).wrapping_offset((i) as isize))).link_id) as i32));
                return status;
            }
        }
    }
    __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d :trigger wide band scan for mlo conn, num freq %d\0".as_ptr()) as *const u8), ((*(req)).scan_req).vdev_id, (((((*(req)).scan_req).chan_list).num_chan) as i32));
    return (0 as u32);
}

// source line 696
unsafe extern "C" fn mlme_fill_freq_in_wide_scan_start_request(mut vdev: *mut wlan_objmgr_vdev, mut req: *mut scan_start_request) -> u32 {
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    let mut associated_ch_width: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut assoc_cen320_freq: u32 = 0 as u32;
    '__lbl_update_param: {
        assoc_cen320_freq = (0 as u32);
        (((*(req)).scan_req).chan_list).num_chan = (0 as u8);
        if wlan_vdev_mlme_is_mlo_vdev(vdev) {
            status = mlme_fill_freq_in_mlo_wide_band_scan_start_req(vdev, req);
            if (((0 as u32)) != (status)) {
                return (((16 as i32)) as u32);
            }
            break '__lbl_update_param;
        }
        mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
        if (!(!(mlme_priv).is_null())) {
            return (((16 as i32)) as u32);
        }
        associated_ch_width = (((*(mlme_priv)).connect_info).assoc_chan_info).assoc_ch_width;
        if ((associated_ch_width) == ((((8 as i32)) as u32))) {
            __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d :Invalid associated ch_width\0".as_ptr()) as *const u8), ((*(req)).scan_req).vdev_id);
            return (((16 as i32)) as u32);
        }
        assoc_cen320_freq = (((*(mlme_priv)).connect_info).assoc_chan_info).cen320_freq;
        status = mlme_update_freq_in_scan_start_req(vdev, req, associated_ch_width, (((102 as i32)) as u32), assoc_cen320_freq);
        if (((0 as u32)) != (status)) {
            return (((16 as i32)) as u32);
        }
        __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d :trigger wide band scan, num freq %d\0".as_ptr()) as *const u8), ((*(req)).scan_req).vdev_id, (((((*(req)).scan_req).chan_list).num_chan) as i32));
    } // label: update_param
    ((*(req)).scan_req).dwell_time_passive = (((110 as i32)) as u32);
    ((*(req)).scan_req).dwell_time_passive_6g = (((110 as i32)) as u32);
    scan_req_params::__bf_set_scan_f_wide_band((((&raw mut (*(req)).scan_req)) as *mut scan_req_params), (((1 as i32)) as u32));
    scan_req_params::__bf_set_scan_f_report_cca_busy_for_each_20mhz((((&raw mut (*(req)).scan_req)) as *mut scan_req_params), (((1 as i32)) as u32));
    return (0 as u32);
    0 as u32
}

// source line 755
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_connected_chan_stats_request(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_psoc_ext_obj);
    let mut status: u32 = 0 as u32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut req: *mut scan_start_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_start_request);
    '__lbl_release: {
        mlme_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"mlme_connected_chan_stats_request\0".as_ptr()) as *const u8), (((763 as i32)) as u32));
        if (!(!(mlme_obj).is_null())) {
            __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d : NULL mlme psoc object\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            return (((16 as i32)) as u32);
        }
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((2 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d : NULL vdev object\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            return (((16 as i32)) as u32);
        }
        req = ((__qdf_mem_malloc((2288u64), ((b"mlme_connected_chan_stats_request\0".as_ptr()) as *const u8), (((776 as i32)) as u32))) as *mut scan_start_request);
        if (!(!(req).is_null())) {
            wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
            return (((2 as i32)) as u32);
        }
        status = wlan_scan_init_default_params(vdev, req);
        if (((0 as u32)) != (status)) {
            break '__lbl_release;
        }
        ((*(req)).scan_req).scan_id = wlan_scan_get_scan_id(psoc);
        ((*(req)).scan_req).scan_req_id = (((*(mlme_obj)).scan_requester_id) as u32);
        ((*(req)).scan_req).vdev_id = ((vdev_id) as u32);
        ((*(req)).scan_req).scan_type = (0 as u32);
        if (wlan_psoc_nif_fw_ext2_cap_get(psoc, (((1024 as i32)) as u32))) != 0 {
            status = mlme_fill_freq_in_wide_scan_start_request(vdev, req);
            if (((0 as u32)) != (status)) {
                break '__lbl_release;
            }
        } else {
            status = mlme_fill_freq_in_scan_start_request(vdev, req);
            if (((0 as u32)) != (status)) {
                break '__lbl_release;
            }
        }
        ((*(req)).scan_req).adaptive_dwell_time_mode = (((4 as i32)) as u32);
        ((*(req)).scan_req).min_dwell_time_6g = (0 as u32);
        scan_req_params::__bf_set_scan_f_passive((((&raw mut (*(req)).scan_req)) as *mut scan_req_params), (((1 as i32)) as u32));
        scan_req_params::__bf_set_scan_f_pause_home_channel((((&raw mut (*(req)).scan_req)) as *mut scan_req_params), (((1 as i32)) as u32));
        status = wlan_scan_start(req);
        if (((0 as u32)) != (status)) {
            __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d :Failed to send scan req, status %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), status);
            break '__lbl_release;
        }
        wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
        return status;
    } // label: release
    __qdf_mem_free(((req) as *mut core::ffi::c_void));
    wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
    return status;
    0 as u32
}

// source line 828
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_get_vdev_he_ops(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> u32 {
    let mut mlme_obj: *mut vdev_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_obj);
    let mut he_ops: u32 = (0 as u32);
    let mut vdev: *mut wlan_objmgr_vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((2 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        return he_ops;
    }
    mlme_obj = wlan_vdev_mlme_get_cmpt_obj(vdev);
    if (!(!(mlme_obj).is_null())) {
        wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get vdev MLME Obj\0".as_ptr()) as *const u8), ((b"mlme_get_vdev_he_ops\0".as_ptr()) as *const u8));
        return he_ops;
    }
    he_ops = (((*(mlme_obj)).proto).he_ops_info).he_ops;
    wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
    return he_ops;
}

// source line 852
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_get_ini_vdev_config(mut vdev: *mut wlan_objmgr_vdev) -> *mut wlan_mlme_nss_chains {
    let mut mlme_priv: *mut mlme_legacy_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"mlme_get_ini_vdev_config\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_nss_chains);
    }
    return (((&raw mut (*(mlme_priv)).ini_cfg)) as *mut wlan_mlme_nss_chains);
}

// source line 866
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_get_dynamic_oce_flags(mut vdev: *mut wlan_objmgr_vdev) -> *mut u8 {
    let mut mlme_priv: *mut mlme_legacy_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"mlme_get_dynamic_oce_flags\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    return (((&raw mut (*(mlme_priv)).sta_dynamic_oce_value)) as *mut u8);
}

// source line 879
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_init_rate_config(mut vdev_mlme: *mut vdev_mlme_obj) -> u32 {
    let mut mlme_priv: *mut mlme_legacy_priv = (*(vdev_mlme)).ext_vdev_ptr;
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"mlme_init_rate_config\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    ((*(mlme_priv)).opr_rate_set).max_len = (((12 as i32)) as u64);
    ((*(mlme_priv)).opr_rate_set).len = (0 as u64);
    ((*(mlme_priv)).ext_opr_rate_set).max_len = (((8 as i32)) as u64);
    ((*(mlme_priv)).ext_opr_rate_set).len = (0 as u64);
    ((*(mlme_priv)).mcs_rate_set).max_len = (((16 as i32)) as u64);
    ((*(mlme_priv)).mcs_rate_set).len = (0 as u64);
    return (0 as u32);
}

// source line 903
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_init_connect_chan_info_config(mut vdev_mlme: *mut vdev_mlme_obj) -> u32 {
    let mut mlme_priv: *mut mlme_legacy_priv = (*(vdev_mlme)).ext_vdev_ptr;
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"mlme_init_connect_chan_info_config\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (((*(mlme_priv)).connect_info).assoc_chan_info).assoc_ch_width = (((8 as i32)) as u32);
    (((*(mlme_priv)).connect_info).assoc_chan_info).omn_ie_ch_width = (((8 as i32)) as u32);
    (((*(mlme_priv)).connect_info).assoc_chan_info).sec_2g_freq = (0 as u32);
    (((*(mlme_priv)).connect_info).assoc_chan_info).cen320_freq = (0 as u32);
    return (0 as u32);
}

// source line 923
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_get_peer_mic_len(mut psoc: *mut wlan_objmgr_psoc, mut pdev_id: u8, mut peer_mac: *mut u8, mut mic_len: *mut u8, mut mic_hdr_len: *mut u8) -> u32 {
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut key_cipher: i32 = 0 as i32;
    if (((((((!(!(psoc).is_null()))) || ((!(!(mic_len).is_null()))))) || ((!(!(mic_hdr_len).is_null()))))) || ((!(!(peer_mac).is_null())))) {
        __qdf_trace_noop((((31 as i32)) as u32), ((b"psoc/mic_len/mic_hdr_len/peer_mac null\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    peer = wlan_objmgr_get_peer(psoc, pdev_id, ((peer_mac) as *const u8), (((7 as i32)) as u32));
    if (!(!(peer).is_null())) {
        __qdf_trace_noop((((31 as i32)) as u32), ((b"Peer of peer_mac %pM not found\0".as_ptr()) as *const u8), peer_mac);
        return (((4 as i32)) as u32);
    }
    key_cipher = wlan_crypto_get_peer_param(peer, (((1 as i32)) as u32));
    wlan_objmgr_peer_release_ref(peer, (((7 as i32)) as u32));
    if ((key_cipher) < ((0 as i32))) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid mgmt cipher\0".as_ptr()) as *const u8), ((b"mlme_get_peer_mic_len\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (((((key_cipher) & ((512 as i32)))) != 0) || ((((key_cipher) & ((1024 as i32)))) != 0)) {
        (*(mic_hdr_len)) = (((8 as i32)) as u8);
        (*(mic_len)) = (((16 as i32)) as u8);
    } else {
        (*(mic_hdr_len)) = (((8 as i32)) as u8);
        (*(mic_len)) = (((8 as i32)) as u8);
    }
    __qdf_trace_noop((((31 as i32)) as u32), ((b"peer %pM hdr_len %d mic_len %d key_cipher 0x%x\0".as_ptr()) as *const u8), peer_mac, (((*(mic_hdr_len))) as i32), (((*(mic_len))) as i32), key_cipher);
    return (0 as u32);
}

// source line 970
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_acquire_peer_key_wakelock(mut vdev: *mut wlan_objmgr_vdev, mut mac_addr: *mut u8) {
    let mut mlme_priv: *mut mlme_legacy_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        return;
    }
    qdf_atomic_inc((((&raw mut (*(mlme_priv)).set_key_wakelock_counter)) as *mut atomic_t));
    __qdf_trace_noop((((104 as i32)) as u32), ((b"%pM VDEV-%d Acquire set key wake lock cnt %d\0".as_ptr()) as *const u8), mac_addr, ((wlan_vdev_get_id(vdev)) as i32), qdf_atomic_read((((&raw mut (*(mlme_priv)).set_key_wakelock_counter)) as *mut atomic_t)));
    qdf_wake_lock_timeout_acquire((((&raw mut (*(mlme_priv)).peer_set_key_wakelock)) as *mut qdf_wake_lock), (((1000 as i32)) as u32));
    qdf_runtime_pm_prevent_suspend((((&raw mut (*(mlme_priv)).peer_set_key_rt_wakelock)) as *mut qdf_runtime_lock));
}

// source line 989
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_release_peer_key_wakelock(mut vdev: *mut wlan_objmgr_vdev, mut mac_addr: *mut u8) {
    let mut mlme_priv: *mut mlme_legacy_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (((!(!(mlme_priv).is_null()))) || (((qdf_atomic_read((((&raw mut (*(mlme_priv)).set_key_wakelock_counter)) as *mut atomic_t))) <= ((0 as i32))))) {
        return;
    }
    qdf_atomic_dec((((&raw mut (*(mlme_priv)).set_key_wakelock_counter)) as *mut atomic_t));
    if ((qdf_atomic_read((((&raw mut (*(mlme_priv)).set_key_wakelock_counter)) as *mut atomic_t))) == ((0 as i32))) {
        qdf_wake_lock_release((((&raw mut (*(mlme_priv)).peer_set_key_wakelock)) as *mut qdf_wake_lock), (((16 as i32)) as u32));
    }
    qdf_runtime_pm_allow_suspend((((&raw mut (*(mlme_priv)).peer_set_key_rt_wakelock)) as *mut qdf_runtime_lock));
    __qdf_trace_noop((((104 as i32)) as u32), ((b"%pM VDEV-%d Release set key wake lock cnt %d\0".as_ptr()) as *const u8), mac_addr, ((wlan_vdev_get_id(vdev)) as i32), qdf_atomic_read((((&raw mut (*(mlme_priv)).set_key_wakelock_counter)) as *mut atomic_t)));
}

// source line 1010
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_peer_object_created_notification(mut peer: *mut wlan_objmgr_peer, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut peer_priv: *mut peer_mlme_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_mlme_priv_obj);
    let mut status: u32 = 0 as u32;
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:  peer is NULL\0".as_ptr()) as *const u8), ((b"mlme_peer_object_created_notification\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    peer_priv = ((__qdf_mem_malloc((80u64), ((b"mlme_peer_object_created_notification\0".as_ptr()) as *const u8), (((1021 as i32)) as u32))) as *mut peer_mlme_priv_obj);
    if (!(!(peer_priv).is_null())) {
        return (((2 as i32)) as u32);
    }
    status = wlan_objmgr_peer_component_obj_attach(peer, (0 as u32), ((peer_priv) as *mut core::ffi::c_void), (0 as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to attach peer_priv obj to peer obj\0".as_ptr()) as *const u8), ((b"mlme_peer_object_created_notification\0".as_ptr()) as *const u8));
        __qdf_mem_free(((peer_priv) as *mut core::ffi::c_void));
        return status;
    }
    (*(peer_priv)).peer_ind_bw = (((8 as i32)) as u32);
    return status;
}

// source line 1042
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_peer_object_destroyed_notification(mut peer: *mut wlan_objmgr_peer, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut peer_priv: *mut peer_mlme_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_mlme_priv_obj);
    let mut status: u32 = 0 as u32;
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:  peer is NULL\0".as_ptr()) as *const u8), ((b"mlme_peer_object_destroyed_notification\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    peer_priv = ((wlan_objmgr_peer_get_comp_private_obj(peer, (0 as u32))) as *mut peer_mlme_priv_obj);
    if (!(!(peer_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:  peer MLME component object is NULL\0".as_ptr()) as *const u8), ((b"mlme_peer_object_destroyed_notification\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    status = wlan_objmgr_peer_component_obj_detach(peer, (0 as u32), ((peer_priv) as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to detach peer_priv obj to peer obj\0".as_ptr()) as *const u8), ((b"mlme_peer_object_destroyed_notification\0".as_ptr()) as *const u8));
    }
    mlme_free_peer_assoc_rsp_ie(peer_priv);
    __qdf_mem_free(((peer_priv) as *mut core::ffi::c_void));
    return status;
}

// source line 1073
unsafe extern "C" fn mlme_init_chainmask_cfg(mut psoc: *mut wlan_objmgr_psoc, mut chainmask_info: *mut wlan_mlme_chainmask) {
    (*(chainmask_info)).txchainmask1x1 = (((*(cfg_psoc_get_values(psoc))).__CFG_VHT_ENABLE_1x1_TX_CHAINMASK_internal) as u8);
    (*(chainmask_info)).rxchainmask1x1 = (((*(cfg_psoc_get_values(psoc))).__CFG_VHT_ENABLE_1x1_RX_CHAINMASK_internal) as u8);
    (*(chainmask_info)).tx_chain_mask_cck = (*(cfg_psoc_get_values(psoc))).__CFG_TX_CHAIN_MASK_CCK_internal;
    (*(chainmask_info)).tx_chain_mask_1ss = (((*(cfg_psoc_get_values(psoc))).__CFG_TX_CHAIN_MASK_1SS_internal) as u8);
    (*(chainmask_info)).num_11b_tx_chains = (((*(cfg_psoc_get_values(psoc))).__CFG_11B_NUM_TX_CHAIN_internal) as u16);
    (*(chainmask_info)).num_11ag_tx_chains = (((*(cfg_psoc_get_values(psoc))).__CFG_11AG_NUM_TX_CHAIN_internal) as u16);
    (*(chainmask_info)).tx_chain_mask_2g = (((*(cfg_psoc_get_values(psoc))).__CFG_TX_CHAIN_MASK_2G_internal) as u8);
    (*(chainmask_info)).rx_chain_mask_2g = (((*(cfg_psoc_get_values(psoc))).__CFG_RX_CHAIN_MASK_2G_internal) as u8);
    (*(chainmask_info)).tx_chain_mask_5g = (((*(cfg_psoc_get_values(psoc))).__CFG_TX_CHAIN_MASK_5G_internal) as u8);
    (*(chainmask_info)).rx_chain_mask_5g = (((*(cfg_psoc_get_values(psoc))).__CFG_RX_CHAIN_MASK_5G_internal) as u8);
    (*(chainmask_info)).enable_bt_chain_separation = (*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_BT_CHAIN_SEPARATION_internal;
}

// source line 1110
unsafe extern "C" fn mlme_init_ratemask_cfg(mut psoc: *mut wlan_objmgr_psoc, mut ratemask_cfg: *mut wlan_mlme_ratemask) {
    let mut masks: [u32; 4] = { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut len: u64 = (0 as u64);
    let mut status: u32 = 0 as u32;
    (*(ratemask_cfg)).r#type = (*(cfg_psoc_get_values(psoc))).__CFG_RATEMASK_TYPE_internal;
    if (((((*(ratemask_cfg)).r#type) <= ((0 as u32)))) || ((((*(ratemask_cfg)).r#type) >= ((((5 as i32)) as u32))))) {
        __qdf_trace_noop((((31 as i32)) as u32), ((b"Ratemask disabled\0".as_ptr()) as *const u8));
        return;
    }
    status = qdf_uint32_array_parse((((&raw mut (*(cfg_psoc_get_values(psoc))).__CFG_RATEMASK_SET_internal)) as *const u8), (((&raw mut (masks))) as *mut u32), (((4 as i32)) as u64), (((&raw mut (len))) as *mut u64));
    if ((((status) != ((0 as u32)))) || (((len) != ((((4 as i32)) as u64))))) {
        (*(ratemask_cfg)).r#type = (0 as u32);
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to parse ratemask\0".as_ptr()) as *const u8), ((b"mlme_init_ratemask_cfg\0".as_ptr()) as *const u8));
        return;
    }
    (*(ratemask_cfg)).lower32 = (*((((&raw mut (masks))) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    (*(ratemask_cfg)).higher32 = (*((((&raw mut (masks))) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
    (*(ratemask_cfg)).lower32_2 = (*((((&raw mut (masks))) as *mut u32)).wrapping_offset(((2 as i32)) as isize));
    (*(ratemask_cfg)).higher32_2 = (*((((&raw mut (masks))) as *mut u32)).wrapping_offset(((3 as i32)) as isize));
    __qdf_trace_noop((((31 as i32)) as u32), ((b"Ratemask type: %d, masks:0x%x, 0x%x, 0x%x, 0x%x\0".as_ptr()) as *const u8), (*(ratemask_cfg)).r#type, (*(ratemask_cfg)).lower32, (*(ratemask_cfg)).higher32, (*(ratemask_cfg)).lower32_2, (*(ratemask_cfg)).higher32_2);
}

// source line 1146
unsafe extern "C" fn mlme_init_pmf_cfg(mut psoc: *mut wlan_objmgr_psoc, mut gen: *mut wlan_mlme_generic) {
    (*(gen)).pmf_sa_query_max_retries = (((*(cfg_psoc_get_values(psoc))).__CFG_PMF_SA_QUERY_MAX_RETRIES_internal) as u8);
    (*(gen)).pmf_sa_query_retry_interval = (((*(cfg_psoc_get_values(psoc))).__CFG_PMF_SA_QUERY_RETRY_INTERVAL_internal) as u16);
}

// source line 1156
#[inline(always)]
unsafe extern "C" fn mlme_init_oem_eht_mlo_cfg(mut psoc: *mut wlan_objmgr_psoc, mut gen: *mut wlan_mlme_generic) {
    (*(gen)).oem_eht_mlo_crypto_bitmap = (*(cfg_psoc_get_values(psoc))).__CFG_OEM_EHT_MLO_CRYPTO_BITMAP_internal;
}

// source line 1171
#[inline(always)]
unsafe extern "C" fn mlme_init_lpass_support_cfg(mut psoc: *mut wlan_objmgr_psoc, mut gen: *mut wlan_mlme_generic) {
    (*(gen)).lpass_support = (*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_LPASS_SUPPORT_internal;
}

// source line 1199
unsafe extern "C" fn mlme_init_wds_config_cfg(mut psoc: *mut wlan_objmgr_psoc, mut gen: *mut wlan_mlme_generic) {
}

// source line 1214
unsafe extern "C" fn mlme_init_standard_6ghz_conn_policy(mut psoc: *mut wlan_objmgr_psoc, mut gen: *mut wlan_mlme_generic) {
    (*(gen)).std_6ghz_conn_policy = (*(cfg_psoc_get_values(psoc))).__CFG_6GHZ_STANDARD_CONNECTION_POLICY_internal;
}

// source line 1236
unsafe extern "C" fn mlme_init_relaxed_lpi_conn_policy(mut psoc: *mut wlan_objmgr_psoc, mut gen: *mut wlan_mlme_generic) {
    (*(gen)).relaxed_lpi_conn_policy = (*(cfg_psoc_get_values(psoc))).__CFG_RELAXED_LPI_CONNECTION_POLICY_internal;
}

// source line 1256
unsafe extern "C" fn mlme_init_mgmt_hw_tx_retry_count_cfg(mut psoc: *mut wlan_objmgr_psoc, mut gen: *mut wlan_mlme_generic) {
    let mut i: u32 = 0 as u32;
    let mut out_size: u64 = (0 as u64);
    let mut count_array: [u8; 64] = core::mem::zeroed::<[u8; 64]>();
    qdf_uint8_array_parse((((&raw mut (*(cfg_psoc_get_values(psoc))).__CFG_MGMT_FRAME_HW_TX_RETRY_COUNT_internal)) as *const u8), (((&raw mut (count_array))) as *mut u8), (((64 as i32)) as u64), (((&raw mut (out_size))) as *mut u64));
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = __old.wrapping_add((((2 as i32)) as u32)); i = __nv; __nv }; }
            if !(((((((i).wrapping_add((((1 as i32)) as u32)))) as u64)) < (out_size))) { break '__kf_loop_1; }
            if (((((*((((&raw mut (count_array))) as *mut u8)).wrapping_offset((i) as isize))) as i32)) >= ((3 as i32))) {
                __qdf_trace_noop((((31 as i32)) as u32), ((b"invalid frm type %d\0".as_ptr()) as *const u8), (((*((((&raw mut (count_array))) as *mut u8)).wrapping_offset((i) as isize))) as i32));
                continue '__kf_loop_1;
            }
            if (((((*((((&raw mut (count_array))) as *mut u8)).wrapping_offset((((i).wrapping_add((((1 as i32)) as u32)))) as isize))) as i32)) >= ((127 as i32))) {
                __qdf_trace_noop((((31 as i32)) as u32), ((b"mgmt hw tx retry count %d for frm %d, limit to %d\0".as_ptr()) as *const u8), (((*((((&raw mut (count_array))) as *mut u8)).wrapping_offset((((i).wrapping_add((((1 as i32)) as u32)))) as isize))) as i32), (((*((((&raw mut (count_array))) as *mut u8)).wrapping_offset((i) as isize))) as i32), (127 as i32));
                (*((((&raw mut (*(gen)).mgmt_hw_tx_retry_count)) as *mut u8)).wrapping_offset(((*((((&raw mut (count_array))) as *mut u8)).wrapping_offset((i) as isize))) as isize)) = (((127 as i32)) as u8);
            } else {
                __qdf_trace_noop((((31 as i32)) as u32), ((b"mgmt hw tx retry count %d for frm %d\0".as_ptr()) as *const u8), (((*((((&raw mut (count_array))) as *mut u8)).wrapping_offset((((i).wrapping_add((((1 as i32)) as u32)))) as isize))) as i32), (((*((((&raw mut (count_array))) as *mut u8)).wrapping_offset((i) as isize))) as i32));
                (*((((&raw mut (*(gen)).mgmt_hw_tx_retry_count)) as *mut u8)).wrapping_offset(((*((((&raw mut (count_array))) as *mut u8)).wrapping_offset((i) as isize))) as isize)) = (*((((&raw mut (count_array))) as *mut u8)).wrapping_offset((((i).wrapping_add((((1 as i32)) as u32)))) as isize));
            }
        }
    }
}

// source line 1300
unsafe extern "C" fn mlme_init_emlsr_mode(mut psoc: *mut wlan_objmgr_psoc, mut gen: *mut wlan_mlme_generic) {
    (*(gen)).enable_emlsr_mode = (*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_EMLSR_MODE_internal;
    (*(gen)).enable_sap_emlsr_mode = (*(cfg_psoc_get_values(psoc))).__CFG_SAP_EMLSR_MODE_ENABLE_internal;
}

// source line 1314
unsafe extern "C" fn mlme_init_tl2m_negotiation_support(mut psoc: *mut wlan_objmgr_psoc, mut gen: *mut wlan_mlme_generic) {
    (*(gen)).t2lm_negotiation_support = (*(cfg_psoc_get_values(psoc))).__CFG_T2LM_NEGOTIATION_SUPPORT_internal;
}

// source line 1340
unsafe extern "C" fn mlme_init_sr_ini_cfg(mut psoc: *mut wlan_objmgr_psoc, mut gen: *mut wlan_mlme_generic) {
    (*(gen)).sr_enable_modes = (*(cfg_psoc_get_values(psoc))).__CFG_SR_ENABLE_MODES_internal;
}

// source line 1351
unsafe extern "C" fn mlme_init_generic_cfg(mut psoc: *mut wlan_objmgr_psoc, mut gen: *mut wlan_mlme_generic) {
    (*(gen)).rtt3_enabled = ((1 as i32)) != 0;
    (*(gen)).rtt_mac_randomization = (*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_RTT_MAC_RANDOMIZATION_internal;
    (*(gen)).band_capability = (*(cfg_psoc_get_values(psoc))).__CFG_BAND_CAPABILITY_internal;
    if (!(((*(gen)).band_capability) != 0)) {
        (*(gen)).band_capability = (((7 as u64)) as u32);
    }
    (*(gen)).band = (*(gen)).band_capability;
    (*(gen)).select_5ghz_margin = (((*(cfg_psoc_get_values(psoc))).__CFG_SELECT_5GHZ_MARGIN_internal) as u8);
    (*(gen)).sub_20_chan_width = (((*(cfg_psoc_get_values(psoc))).__CFG_SUB_20_CHANNEL_WIDTH_internal) as u8);
    (*(gen)).ito_repeat_count = (((*(cfg_psoc_get_values(psoc))).__CFG_ITO_REPEAT_COUNT_internal) as u8);
    (*(gen)).dropped_pkt_disconnect_thresh = (((*(cfg_psoc_get_values(psoc))).__CFG_DROPPED_PKT_DISCONNECT_THRESHOLD_internal) as u16);
    (*(gen)).prevent_link_down = (*(cfg_psoc_get_values(psoc))).__CFG_PREVENT_LINK_DOWN_internal;
    (*(gen)).memory_deep_sleep = (*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_MEM_DEEP_SLEEP_internal;
    (*(gen)).cck_tx_fir_override = (*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_CCK_TX_FIR_OVERRIDE_internal;
    (*(gen)).crash_inject = (*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_CRASH_INJECT_internal;
    (*(gen)).self_recovery = (*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_SELF_RECOVERY_internal;
    (*(gen)).sap_dot11mc = (*(cfg_psoc_get_values(psoc))).__CFG_SAP_DOT11MC_internal;
    (*(gen)).fatal_event_trigger = (*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_FATAL_EVENT_TRIGGER_internal;
    (*(gen)).optimize_ca_event = (*(cfg_psoc_get_values(psoc))).__CFG_OPTIMIZE_CA_EVENT_internal;
    (*(gen)).fw_timeout_crash = (*(cfg_psoc_get_values(psoc))).__CFG_CRASH_FW_TIMEOUT_internal;
    (*(gen)).debug_packet_log = (((*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_DEBUG_PACKET_LOG_internal) as u8);
    (*(gen)).enable_deauth_to_disassoc_map = (*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_DEAUTH_TO_DISASSOC_MAP_internal;
    (*(gen)).wls_6ghz_capable = (*(cfg_psoc_get_values(psoc))).__CFG_WLS_6GHZ_CAPABLE_internal;
    mlme_init_pmf_cfg(psoc, gen);
    mlme_init_oem_eht_mlo_cfg(psoc, gen);
    mlme_init_lpass_support_cfg(psoc, gen);
    (*(gen)).enabled_rf_test_mode = ((0 as i32)) != 0;
    (*(gen)).rf_mode_force_pwr_type = ((((1 as i32)).wrapping_neg()) as i8);
    (*(gen)).enabled_11h = (*(cfg_psoc_get_values(psoc))).__CFG_11H_SUPPORT_ENABLED_internal;
    (*(gen)).enabled_11d = (*(cfg_psoc_get_values(psoc))).__CFG_11D_SUPPORT_ENABLED_internal;
    (*(gen)).enable_beacon_reception_stats = (*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_BEACON_RECEPTION_STATS_internal;
    (*(gen)).disable_4way_hs_offload = (*(cfg_psoc_get_values(psoc))).__CFG_DISABLE_4WAY_HS_OFFLOAD_internal;
    (*(gen)).mgmt_retry_max = (((*(cfg_psoc_get_values(psoc))).__CFG_MGMT_RETRY_MAX_internal) as u8);
    (*(gen)).bmiss_skip_full_scan = (*(cfg_psoc_get_values(psoc))).__CFG_BMISS_SKIP_FULL_SCAN_internal;
    (*(gen)).enable_ring_buffer = (*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_RING_BUFFER_internal;
    (*(gen)).enable_peer_unmap_conf_support = (*(cfg_psoc_get_values(psoc))).__CFG_DP_ENABLE_PEER_UMAP_CONF_SUPPORT_internal;
    (*(gen)).dfs_chan_ageout_time = (((*(cfg_psoc_get_values(psoc))).__CFG_DFS_CHAN_AGEOUT_TIME_internal) as u8);
    (*(gen)).sae_connect_retries = (*(cfg_psoc_get_values(psoc))).__CFG_SAE_CONNECION_RETRIES_internal;
    (*(gen)).monitor_mode_concurrency = (*(cfg_psoc_get_values(psoc))).__CFG_MONITOR_MODE_CONCURRENCY_internal;
    (*(gen)).tx_retry_multiplier = (*(cfg_psoc_get_values(psoc))).__CFG_TX_RETRY_MULTIPLIER_internal;
    (*(gen)).enable_he_mcs0_for_6ghz_mgmt = (*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_HE_MCS0_MGMT_6GHZ_internal;
    mlme_init_sr_ini_cfg(psoc, gen);
    mlme_init_wds_config_cfg(psoc, gen);
    mlme_init_mgmt_hw_tx_retry_count_cfg(psoc, gen);
    mlme_init_emlsr_mode(psoc, gen);
    mlme_init_tl2m_negotiation_support(psoc, gen);
    mlme_init_standard_6ghz_conn_policy(psoc, gen);
    mlme_init_relaxed_lpi_conn_policy(psoc, gen);
}

// source line 1426
unsafe extern "C" fn mlme_init_edca_ani_cfg(mut psoc: *mut wlan_objmgr_psoc, mut edca_params: *mut wlan_mlme_edca_params) {
    ((*(edca_params)).ani_acbe_l).max_len = (((17 as i32)) as u64);
    ((*(edca_params)).ani_acbk_l).max_len = (((17 as i32)) as u64);
    ((*(edca_params)).ani_acvi_l).max_len = (((17 as i32)) as u64);
    ((*(edca_params)).ani_acvo_l).max_len = (((17 as i32)) as u64);
    ((*(edca_params)).ani_acbe_b).max_len = (((17 as i32)) as u64);
    ((*(edca_params)).ani_acbk_b).max_len = (((17 as i32)) as u64);
    ((*(edca_params)).ani_acvi_b).max_len = (((17 as i32)) as u64);
    ((*(edca_params)).ani_acvo_b).max_len = (((17 as i32)) as u64);
    qdf_uint8_array_parse((((&raw mut (*(cfg_psoc_get_values(psoc))).__CFG_EDCA_ANI_ACBK_LOCAL_internal)) as *const u8), (((&raw mut ((*(edca_params)).ani_acbk_l).data)) as *mut u8), (((17 as i32)) as u64), (((&raw mut ((*(edca_params)).ani_acbk_l).len)) as *mut u64));
    qdf_uint8_array_parse((((&raw mut (*(cfg_psoc_get_values(psoc))).__CFG_EDCA_ANI_ACBE_LOCAL_internal)) as *const u8), (((&raw mut ((*(edca_params)).ani_acbe_l).data)) as *mut u8), (((17 as i32)) as u64), (((&raw mut ((*(edca_params)).ani_acbe_l).len)) as *mut u64));
    qdf_uint8_array_parse((((&raw mut (*(cfg_psoc_get_values(psoc))).__CFG_EDCA_ANI_ACVI_LOCAL_internal)) as *const u8), (((&raw mut ((*(edca_params)).ani_acvi_l).data)) as *mut u8), (((17 as i32)) as u64), (((&raw mut ((*(edca_params)).ani_acvi_l).len)) as *mut u64));
    qdf_uint8_array_parse((((&raw mut (*(cfg_psoc_get_values(psoc))).__CFG_EDCA_ANI_ACVO_LOCAL_internal)) as *const u8), (((&raw mut ((*(edca_params)).ani_acvo_l).data)) as *mut u8), (((17 as i32)) as u64), (((&raw mut ((*(edca_params)).ani_acvo_l).len)) as *mut u64));
    qdf_uint8_array_parse((((&raw mut (*(cfg_psoc_get_values(psoc))).__CFG_EDCA_ANI_ACBK_internal)) as *const u8), (((&raw mut ((*(edca_params)).ani_acbk_b).data)) as *mut u8), (((17 as i32)) as u64), (((&raw mut ((*(edca_params)).ani_acbk_b).len)) as *mut u64));
    qdf_uint8_array_parse((((&raw mut (*(cfg_psoc_get_values(psoc))).__CFG_EDCA_ANI_ACBE_internal)) as *const u8), (((&raw mut ((*(edca_params)).ani_acbe_b).data)) as *mut u8), (((17 as i32)) as u64), (((&raw mut ((*(edca_params)).ani_acbe_b).len)) as *mut u64));
    qdf_uint8_array_parse((((&raw mut (*(cfg_psoc_get_values(psoc))).__CFG_EDCA_ANI_ACVI_internal)) as *const u8), (((&raw mut ((*(edca_params)).ani_acvi_b).data)) as *mut u8), (((17 as i32)) as u64), (((&raw mut ((*(edca_params)).ani_acvi_b).len)) as *mut u64));
    qdf_uint8_array_parse((((&raw mut (*(cfg_psoc_get_values(psoc))).__CFG_EDCA_ANI_ACVO_internal)) as *const u8), (((&raw mut ((*(edca_params)).ani_acvo_b).data)) as *mut u8), (((17 as i32)) as u64), (((&raw mut ((*(edca_params)).ani_acvo_b).len)) as *mut u64));
}

// source line 1482
unsafe extern "C" fn mlme_init_edca_wme_cfg(mut psoc: *mut wlan_objmgr_psoc, mut edca_params: *mut wlan_mlme_edca_params) {
    ((*(edca_params)).wme_acbk_l).max_len = (((17 as i32)) as u64);
    ((*(edca_params)).wme_acbe_l).max_len = (((17 as i32)) as u64);
    ((*(edca_params)).wme_acvi_l).max_len = (((17 as i32)) as u64);
    ((*(edca_params)).wme_acvo_l).max_len = (((17 as i32)) as u64);
    ((*(edca_params)).wme_acbk_b).max_len = (((17 as i32)) as u64);
    ((*(edca_params)).wme_acbe_b).max_len = (((17 as i32)) as u64);
    ((*(edca_params)).wme_acvi_b).max_len = (((17 as i32)) as u64);
    ((*(edca_params)).wme_acvo_b).max_len = (((17 as i32)) as u64);
    qdf_uint8_array_parse((((&raw mut (*(cfg_psoc_get_values(psoc))).__CFG_EDCA_WME_ACBK_LOCAL_internal)) as *const u8), (((&raw mut ((*(edca_params)).wme_acbk_l).data)) as *mut u8), (((17 as i32)) as u64), (((&raw mut ((*(edca_params)).wme_acbk_l).len)) as *mut u64));
    qdf_uint8_array_parse((((&raw mut (*(cfg_psoc_get_values(psoc))).__CFG_EDCA_WME_ACBE_LOCAL_internal)) as *const u8), (((&raw mut ((*(edca_params)).wme_acbe_l).data)) as *mut u8), (((17 as i32)) as u64), (((&raw mut ((*(edca_params)).wme_acbe_l).len)) as *mut u64));
    qdf_uint8_array_parse((((&raw mut (*(cfg_psoc_get_values(psoc))).__CFG_EDCA_WME_ACVI_LOCAL_internal)) as *const u8), (((&raw mut ((*(edca_params)).wme_acvi_l).data)) as *mut u8), (((17 as i32)) as u64), (((&raw mut ((*(edca_params)).wme_acvi_l).len)) as *mut u64));
    qdf_uint8_array_parse((((&raw mut (*(cfg_psoc_get_values(psoc))).__CFG_EDCA_WME_ACVO_LOCAL_internal)) as *const u8), (((&raw mut ((*(edca_params)).wme_acvo_l).data)) as *mut u8), (((17 as i32)) as u64), (((&raw mut ((*(edca_params)).wme_acvo_l).len)) as *mut u64));
    qdf_uint8_array_parse((((&raw mut (*(cfg_psoc_get_values(psoc))).__CFG_EDCA_WME_ACBK_internal)) as *const u8), (((&raw mut ((*(edca_params)).wme_acbk_b).data)) as *mut u8), (((17 as i32)) as u64), (((&raw mut ((*(edca_params)).wme_acbk_b).len)) as *mut u64));
    qdf_uint8_array_parse((((&raw mut (*(cfg_psoc_get_values(psoc))).__CFG_EDCA_WME_ACBE_internal)) as *const u8), (((&raw mut ((*(edca_params)).wme_acbe_b).data)) as *mut u8), (((17 as i32)) as u64), (((&raw mut ((*(edca_params)).wme_acbe_b).len)) as *mut u64));
    qdf_uint8_array_parse((((&raw mut (*(cfg_psoc_get_values(psoc))).__CFG_EDCA_WME_ACVI_internal)) as *const u8), (((&raw mut ((*(edca_params)).wme_acvi_b).data)) as *mut u8), (((17 as i32)) as u64), (((&raw mut ((*(edca_params)).wme_acvi_b).len)) as *mut u64));
    qdf_uint8_array_parse((((&raw mut (*(cfg_psoc_get_values(psoc))).__CFG_EDCA_WME_ACVO_internal)) as *const u8), (((&raw mut ((*(edca_params)).wme_acvo_b).data)) as *mut u8), (((17 as i32)) as u64), (((&raw mut ((*(edca_params)).wme_acvo_b).len)) as *mut u64));
}

// source line 1538
unsafe extern "C" fn mlme_init_edca_etsi_cfg(mut psoc: *mut wlan_objmgr_psoc, mut edca_params: *mut wlan_mlme_edca_params) {
    ((*(edca_params)).etsi_acbe_l).max_len = (((17 as i32)) as u64);
    ((*(edca_params)).etsi_acbk_l).max_len = (((17 as i32)) as u64);
    ((*(edca_params)).etsi_acvi_l).max_len = (((17 as i32)) as u64);
    ((*(edca_params)).etsi_acvo_l).max_len = (((17 as i32)) as u64);
    ((*(edca_params)).etsi_acbe_b).max_len = (((17 as i32)) as u64);
    ((*(edca_params)).etsi_acbk_b).max_len = (((17 as i32)) as u64);
    ((*(edca_params)).etsi_acvi_b).max_len = (((17 as i32)) as u64);
    ((*(edca_params)).etsi_acvo_b).max_len = (((17 as i32)) as u64);
    qdf_uint8_array_parse((((&raw mut (*(cfg_psoc_get_values(psoc))).__CFG_EDCA_ETSI_ACBK_LOCAL_internal)) as *const u8), (((&raw mut ((*(edca_params)).etsi_acbk_l).data)) as *mut u8), (((17 as i32)) as u64), (((&raw mut ((*(edca_params)).etsi_acbk_l).len)) as *mut u64));
    qdf_uint8_array_parse((((&raw mut (*(cfg_psoc_get_values(psoc))).__CFG_EDCA_ETSI_ACBE_LOCAL_internal)) as *const u8), (((&raw mut ((*(edca_params)).etsi_acbe_l).data)) as *mut u8), (((17 as i32)) as u64), (((&raw mut ((*(edca_params)).etsi_acbe_l).len)) as *mut u64));
    qdf_uint8_array_parse((((&raw mut (*(cfg_psoc_get_values(psoc))).__CFG_EDCA_ETSI_ACVI_LOCAL_internal)) as *const u8), (((&raw mut ((*(edca_params)).etsi_acvi_l).data)) as *mut u8), (((17 as i32)) as u64), (((&raw mut ((*(edca_params)).etsi_acvi_l).len)) as *mut u64));
    qdf_uint8_array_parse((((&raw mut (*(cfg_psoc_get_values(psoc))).__CFG_EDCA_ETSI_ACVO_LOCAL_internal)) as *const u8), (((&raw mut ((*(edca_params)).etsi_acvo_l).data)) as *mut u8), (((17 as i32)) as u64), (((&raw mut ((*(edca_params)).etsi_acvo_l).len)) as *mut u64));
    qdf_uint8_array_parse((((&raw mut (*(cfg_psoc_get_values(psoc))).__CFG_EDCA_ETSI_ACBK_internal)) as *const u8), (((&raw mut ((*(edca_params)).etsi_acbk_b).data)) as *mut u8), (((17 as i32)) as u64), (((&raw mut ((*(edca_params)).etsi_acbk_b).len)) as *mut u64));
    qdf_uint8_array_parse((((&raw mut (*(cfg_psoc_get_values(psoc))).__CFG_EDCA_ETSI_ACBE_internal)) as *const u8), (((&raw mut ((*(edca_params)).etsi_acbe_b).data)) as *mut u8), (((17 as i32)) as u64), (((&raw mut ((*(edca_params)).etsi_acbe_b).len)) as *mut u64));
    qdf_uint8_array_parse((((&raw mut (*(cfg_psoc_get_values(psoc))).__CFG_EDCA_ETSI_ACVI_internal)) as *const u8), (((&raw mut ((*(edca_params)).etsi_acvi_b).data)) as *mut u8), (((17 as i32)) as u64), (((&raw mut ((*(edca_params)).etsi_acvi_b).len)) as *mut u64));
    qdf_uint8_array_parse((((&raw mut (*(cfg_psoc_get_values(psoc))).__CFG_EDCA_ETSI_ACVO_internal)) as *const u8), (((&raw mut ((*(edca_params)).etsi_acvo_b).data)) as *mut u8), (((17 as i32)) as u64), (((&raw mut ((*(edca_params)).etsi_acvo_b).len)) as *mut u64));
}

// source line 1595
unsafe extern "C" fn mlme_init_qos_edca_params(mut psoc: *mut wlan_objmgr_psoc, mut edca_params: *mut wlan_mlme_edca_params) {
    (*(edca_params)).enable_edca_params = (*(cfg_psoc_get_values(psoc))).__CFG_EDCA_ENABLE_PARAM_internal;
    (*(edca_params)).enable_wmm_txop = (*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_WMM_TXOP_internal;
    ((*(edca_params)).edca_ac_vo).vo_cwmin = (*(cfg_psoc_get_values(psoc))).__CFG_EDCA_VO_CWMIN_internal;
    ((*(edca_params)).edca_ac_vo).vo_cwmax = (*(cfg_psoc_get_values(psoc))).__CFG_EDCA_VO_CWMAX_internal;
    ((*(edca_params)).edca_ac_vo).vo_aifs = (*(cfg_psoc_get_values(psoc))).__CFG_EDCA_VO_AIFS_internal;
    ((*(edca_params)).edca_ac_vi).vi_cwmin = (*(cfg_psoc_get_values(psoc))).__CFG_EDCA_VI_CWMIN_internal;
    ((*(edca_params)).edca_ac_vi).vi_cwmax = (*(cfg_psoc_get_values(psoc))).__CFG_EDCA_VI_CWMAX_internal;
    ((*(edca_params)).edca_ac_vi).vi_aifs = (*(cfg_psoc_get_values(psoc))).__CFG_EDCA_VI_AIFS_internal;
    ((*(edca_params)).edca_ac_bk).bk_cwmin = (*(cfg_psoc_get_values(psoc))).__CFG_EDCA_BK_CWMIN_internal;
    ((*(edca_params)).edca_ac_bk).bk_cwmax = (*(cfg_psoc_get_values(psoc))).__CFG_EDCA_BK_CWMAX_internal;
    ((*(edca_params)).edca_ac_bk).bk_aifs = (*(cfg_psoc_get_values(psoc))).__CFG_EDCA_BK_AIFS_internal;
    ((*(edca_params)).edca_ac_be).be_cwmin = (*(cfg_psoc_get_values(psoc))).__CFG_EDCA_BE_CWMIN_internal;
    ((*(edca_params)).edca_ac_be).be_cwmax = (*(cfg_psoc_get_values(psoc))).__CFG_EDCA_BE_CWMAX_internal;
    ((*(edca_params)).edca_ac_be).be_aifs = (*(cfg_psoc_get_values(psoc))).__CFG_EDCA_BE_AIFS_internal;
    (*(edca_params)).edca_param_type = (*(cfg_psoc_get_values(psoc))).__CFG_EDCA_PIFS_PARAM_TYPE_internal;
}

// source line 1635
unsafe extern "C" fn mlme_init_edca_params(mut psoc: *mut wlan_objmgr_psoc, mut edca_params: *mut wlan_mlme_edca_params) {
    mlme_init_edca_ani_cfg(psoc, edca_params);
    mlme_init_edca_wme_cfg(psoc, edca_params);
    mlme_init_edca_etsi_cfg(psoc, edca_params);
    mlme_init_qos_edca_params(psoc, edca_params);
}

// source line 1644
unsafe extern "C" fn mlme_init_timeout_cfg(mut psoc: *mut wlan_objmgr_psoc, mut timeouts: *mut wlan_mlme_timeout) {
    (*(timeouts)).join_failure_timeout = (*(cfg_psoc_get_values(psoc))).__CFG_JOIN_FAILURE_TIMEOUT_internal;
    (*(timeouts)).join_failure_timeout_ori = (*(timeouts)).join_failure_timeout;
    (*(timeouts)).probe_req_retry_timeout = (((200 as i32)) as u32);
    (*(timeouts)).auth_failure_timeout = (*(cfg_psoc_get_values(psoc))).__CFG_AUTH_FAILURE_TIMEOUT_internal;
    (*(timeouts)).auth_rsp_timeout = (*(cfg_psoc_get_values(psoc))).__CFG_AUTH_RSP_TIMEOUT_internal;
    (*(timeouts)).assoc_failure_timeout = (*(cfg_psoc_get_values(psoc))).__CFG_ASSOC_FAILURE_TIMEOUT_internal;
    (*(timeouts)).reassoc_failure_timeout = (*(cfg_psoc_get_values(psoc))).__CFG_REASSOC_FAILURE_TIMEOUT_internal;
    (*(timeouts)).olbc_detect_timeout = (*(cfg_psoc_get_values(psoc))).__CFG_OLBC_DETECT_TIMEOUT_internal;
    (*(timeouts)).addts_rsp_timeout = (*(cfg_psoc_get_values(psoc))).__CFG_ADDTS_RSP_TIMEOUT_internal;
    (*(timeouts)).heart_beat_threshold = (*(cfg_psoc_get_values(psoc))).__CFG_HEART_BEAT_THRESHOLD_internal;
    (*(timeouts)).ap_keep_alive_timeout = (*(cfg_psoc_get_values(psoc))).__CFG_AP_KEEP_ALIVE_TIMEOUT_internal;
    (*(timeouts)).ap_link_monitor_timeout = (*(cfg_psoc_get_values(psoc))).__CFG_AP_LINK_MONITOR_TIMEOUT_internal;
    (*(timeouts)).wmi_wq_watchdog_timeout = (*(cfg_psoc_get_values(psoc))).__CFG_WMI_WQ_WATCHDOG_internal;
    (*(timeouts)).sae_auth_failure_timeout = (*(cfg_psoc_get_values(psoc))).__CFG_SAE_AUTH_FAILURE_TIMEOUT_internal;
}

// source line 1675
unsafe extern "C" fn mlme_init_ht_cap_in_cfg(mut psoc: *mut wlan_objmgr_psoc, mut ht_caps: *mut wlan_mlme_ht_caps) {
    let mut u1: __anon_rec_9e2a09e8a674 = core::mem::zeroed::<__anon_rec_9e2a09e8a674>();
    let mut u2: __anon_rec_2cdf237e0a18 = core::mem::zeroed::<__anon_rec_2cdf237e0a18>();
    let mut u3: __anon_rec_7e668a93d5de = core::mem::zeroed::<__anon_rec_7e668a93d5de>();
    let mut u4: __anon_rec_5dbcd37a495e = core::mem::zeroed::<__anon_rec_5dbcd37a495e>();
    let mut u5: __anon_rec_0ee050c8bf14 = core::mem::zeroed::<__anon_rec_0ee050c8bf14>();
    (u1).val_16 = (((364 as i32)) as u16);
    mlme_ht_capabilities_info::__bf_set_adv_coding_cap((((&raw mut (u1).ht_cap_info)) as *mut mlme_ht_capabilities_info), (((*(cfg_psoc_get_values(psoc))).__CFG_RX_LDPC_ENABLE_internal) as u16));
    mlme_ht_capabilities_info::__bf_set_rx_stbc((((&raw mut (u1).ht_cap_info)) as *mut mlme_ht_capabilities_info), (((*(cfg_psoc_get_values(psoc))).__CFG_RX_STBC_ENABLE_internal) as u16));
    mlme_ht_capabilities_info::__bf_set_tx_stbc((((&raw mut (u1).ht_cap_info)) as *mut mlme_ht_capabilities_info), (((*(cfg_psoc_get_values(psoc))).__CFG_TX_STBC_ENABLE_internal) as u16));
    mlme_ht_capabilities_info::__bf_set_short_gi_20_mhz((((&raw mut (u1).ht_cap_info)) as *mut mlme_ht_capabilities_info), (((*(cfg_psoc_get_values(psoc))).__CFG_SHORT_GI_20MHZ_internal) as u16));
    mlme_ht_capabilities_info::__bf_set_short_gi_40_mhz((((&raw mut (u1).ht_cap_info)) as *mut mlme_ht_capabilities_info), (((*(cfg_psoc_get_values(psoc))).__CFG_SHORT_GI_40MHZ_internal) as u16));
    mlme_ht_capabilities_info::__bf_set_mimo_power_save((((&raw mut (u1).ht_cap_info)) as *mut mlme_ht_capabilities_info), (((*(cfg_psoc_get_values(psoc))).__CFG_HT_SMPS_MODE_internal) as u16));
    (*(ht_caps)).ht_cap_info = (u1).ht_cap_info;
    mlme_ht_param_info::__bf_set_max_rx_ampdu_factor((((&raw mut (*(ht_caps)).ampdu_params)) as *mut mlme_ht_param_info), (((*(cfg_psoc_get_values(psoc))).__CFG_MAX_RX_AMPDU_FACTOR_internal) as u8));
    mlme_ht_param_info::__bf_set_mpdu_density((((&raw mut (*(ht_caps)).ampdu_params)) as *mut mlme_ht_param_info), (((*(cfg_psoc_get_values(psoc))).__CFG_MPDU_DENSITY_internal) as u8));
    mlme_ht_param_info::__bf_set_reserved((((&raw mut (*(ht_caps)).ampdu_params)) as *mut mlme_ht_param_info), (0 as u8));
    (u2).val_16 = (((1024 as i32)) as u16);
    (*(ht_caps)).ext_cap_info = (u2).ext_cap_info;
    (u3).val_8 = (((15 as i32)) as u8);
    (*(ht_caps)).info_field_1 = (u3).info_field_1;
    (u4).val_16 = (0 as u16);
    (*(ht_caps)).info_field_2 = (u4).info_field_2;
    (u5).val_16 = (0 as u16);
    (*(ht_caps)).info_field_3 = (u5).info_field_3;
    (*(ht_caps)).short_preamble = (*(cfg_psoc_get_values(psoc))).__CFG_SHORT_PREAMBLE_internal;
    (*(ht_caps)).enable_ampdu_ps = (*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_AMPDUPS_internal;
    (*(ht_caps)).enable_smps = (*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_HT_SMPS_internal;
    (*(ht_caps)).smps = (((*(cfg_psoc_get_values(psoc))).__CFG_HT_SMPS_MODE_internal) as u8);
    (*(ht_caps)).max_num_amsdu = (((*(cfg_psoc_get_values(psoc))).__CFG_MAX_AMSDU_NUM_internal) as u8);
    (*(ht_caps)).tx_ldpc_enable = (((*(cfg_psoc_get_values(psoc))).__CFG_TX_LDPC_ENABLE_internal) as u8);
    (*(ht_caps)).short_slot_time_enabled = (*(cfg_psoc_get_values(psoc))).__CFG_SHORT_SLOT_TIME_ENABLED_internal;
}

// source line 1749
unsafe extern "C" fn mlme_init_qos_cfg(mut psoc: *mut wlan_objmgr_psoc, mut qos_aggr_params: *mut wlan_mlme_qos) {
    (*(qos_aggr_params)).tx_aggregation_size = (*(cfg_psoc_get_values(psoc))).__CFG_TX_AGGREGATION_SIZE_internal;
    (*(qos_aggr_params)).tx_aggregation_size_be = (*(cfg_psoc_get_values(psoc))).__CFG_TX_AGGREGATION_SIZEBE_internal;
    (*(qos_aggr_params)).tx_aggregation_size_bk = (*(cfg_psoc_get_values(psoc))).__CFG_TX_AGGREGATION_SIZEBK_internal;
    (*(qos_aggr_params)).tx_aggregation_size_vi = (*(cfg_psoc_get_values(psoc))).__CFG_TX_AGGREGATION_SIZEVI_internal;
    (*(qos_aggr_params)).tx_aggregation_size_vo = (*(cfg_psoc_get_values(psoc))).__CFG_TX_AGGREGATION_SIZEVO_internal;
    (*(qos_aggr_params)).rx_aggregation_size = (*(cfg_psoc_get_values(psoc))).__CFG_RX_AGGREGATION_SIZE_internal;
    (*(qos_aggr_params)).tx_aggr_sw_retry_threshold_be = (*(cfg_psoc_get_values(psoc))).__CFG_TX_AGGR_SW_RETRY_BE_internal;
    (*(qos_aggr_params)).tx_aggr_sw_retry_threshold_bk = (*(cfg_psoc_get_values(psoc))).__CFG_TX_AGGR_SW_RETRY_BK_internal;
    (*(qos_aggr_params)).tx_aggr_sw_retry_threshold_vi = (*(cfg_psoc_get_values(psoc))).__CFG_TX_AGGR_SW_RETRY_VI_internal;
    (*(qos_aggr_params)).tx_aggr_sw_retry_threshold_vo = (*(cfg_psoc_get_values(psoc))).__CFG_TX_AGGR_SW_RETRY_VO_internal;
    (*(qos_aggr_params)).tx_aggr_sw_retry_threshold = (*(cfg_psoc_get_values(psoc))).__CFG_TX_AGGR_SW_RETRY_internal;
    (*(qos_aggr_params)).tx_non_aggr_sw_retry_threshold_be = (*(cfg_psoc_get_values(psoc))).__CFG_TX_NON_AGGR_SW_RETRY_BE_internal;
    (*(qos_aggr_params)).tx_non_aggr_sw_retry_threshold_bk = (*(cfg_psoc_get_values(psoc))).__CFG_TX_NON_AGGR_SW_RETRY_BK_internal;
    (*(qos_aggr_params)).tx_non_aggr_sw_retry_threshold_vi = (*(cfg_psoc_get_values(psoc))).__CFG_TX_NON_AGGR_SW_RETRY_VI_internal;
    (*(qos_aggr_params)).tx_non_aggr_sw_retry_threshold_vo = (*(cfg_psoc_get_values(psoc))).__CFG_TX_NON_AGGR_SW_RETRY_VO_internal;
    (*(qos_aggr_params)).tx_non_aggr_sw_retry_threshold = (*(cfg_psoc_get_values(psoc))).__CFG_TX_NON_AGGR_SW_RETRY_internal;
    (*(qos_aggr_params)).sap_max_inactivity_override = (*(cfg_psoc_get_values(psoc))).__CFG_SAP_MAX_INACTIVITY_OVERRIDE_internal;
    (*(qos_aggr_params)).sap_uapsd_enabled = (*(cfg_psoc_get_values(psoc))).__CFG_SAP_QOS_UAPSD_internal;
}

// source line 1790
unsafe extern "C" fn mlme_init_mbo_cfg(mut psoc: *mut wlan_objmgr_psoc, mut mbo_params: *mut wlan_mlme_mbo) {
    (*(mbo_params)).mbo_candidate_rssi_thres = (((*(cfg_psoc_get_values(psoc))).__CFG_MBO_CANDIDATE_RSSI_THRESHOLD_internal) as i8);
    (*(mbo_params)).mbo_current_rssi_thres = (((*(cfg_psoc_get_values(psoc))).__CFG_MBO_CURRENT_RSSI_THRESHOLD_internal) as i8);
    (*(mbo_params)).mbo_current_rssi_mcc_thres = (((*(cfg_psoc_get_values(psoc))).__CFG_MBO_CUR_RSSI_MCC_THRESHOLD_internal) as i8);
    (*(mbo_params)).mbo_candidate_rssi_btc_thres = (((*(cfg_psoc_get_values(psoc))).__CFG_MBO_CAND_RSSI_BTC_THRESHOLD_internal) as i8);
}

// source line 1803
unsafe extern "C" fn mlme_init_vht_cap_cfg(mut psoc: *mut wlan_objmgr_psoc, mut vht_cap_info: *mut mlme_vht_capabilities_info) {
    (*(vht_cap_info)).supp_chan_width = (0 as u8);
    (*(vht_cap_info)).num_soundingdim = (0 as u8);
    (*(vht_cap_info)).htc_vhtc = ((0 as i32)) != 0;
    (*(vht_cap_info)).link_adap_cap = (0 as u8);
    (*(vht_cap_info)).rx_antpattern = ((1 as i32)) != 0;
    (*(vht_cap_info)).tx_antpattern = ((1 as i32)) != 0;
    (*(vht_cap_info)).rx_supp_data_rate = (((780 as i32)) as u32);
    (*(vht_cap_info)).tx_supp_data_rate = (((780 as i32)) as u32);
    (*(vht_cap_info)).txop_ps = ((0 as i32)) != 0;
    (*(vht_cap_info)).rx_mcs_map = (((65534 as i32)) as u32);
    (*(vht_cap_info)).tx_mcs_map = (((65534 as i32)) as u32);
    (*(vht_cap_info)).basic_mcs_set = (((65534 as i32)) as u32);
    (*(vht_cap_info)).tx_bfee_ant_supp = (((*(cfg_psoc_get_values(psoc))).__CFG_VHT_BEAMFORMEE_ANT_SUPP_internal) as u8);
    (*(vht_cap_info)).enable_txbf_20mhz = (*(cfg_psoc_get_values(psoc))).__CFG_VHT_ENABLE_TXBF_IN_20MHZ_internal;
    (*(vht_cap_info)).ampdu_len = (((*(cfg_psoc_get_values(psoc))).__CFG_VHT_MPDU_LEN_internal) as u8);
    (*(vht_cap_info)).ldpc_coding_cap = (*(cfg_psoc_get_values(psoc))).__CFG_RX_LDPC_ENABLE_internal;
    (*(vht_cap_info)).short_gi_80mhz = (*(cfg_psoc_get_values(psoc))).__CFG_SHORT_GI_40MHZ_internal;
    (*(vht_cap_info)).short_gi_160mhz = (*(cfg_psoc_get_values(psoc))).__CFG_SHORT_GI_40MHZ_internal;
    (*(vht_cap_info)).tx_stbc = (*(cfg_psoc_get_values(psoc))).__CFG_TX_STBC_ENABLE_internal;
    (*(vht_cap_info)).rx_stbc = (*(cfg_psoc_get_values(psoc))).__CFG_RX_STBC_ENABLE_internal;
    (*(vht_cap_info)).su_bformee = (*(cfg_psoc_get_values(psoc))).__CFG_VHT_SU_BEAMFORMEE_CAP_internal;
    (*(vht_cap_info)).mu_bformer = ((0 as i32)) != 0;
    (*(vht_cap_info)).enable_mu_bformee = (*(cfg_psoc_get_values(psoc))).__CFG_VHT_ENABLE_MU_BFORMEE_CAP_FEATURE_internal;
    (*(vht_cap_info)).ampdu_len_exponent = (((*(cfg_psoc_get_values(psoc))).__CFG_VHT_AMPDU_LEN_EXPONENT_internal) as u8);
    (*(vht_cap_info)).channel_width = (((*(cfg_psoc_get_values(psoc))).__CFG_VHT_CHANNEL_WIDTH_internal) as u8);
    (*(vht_cap_info)).rx_mcs = (*(cfg_psoc_get_values(psoc))).__CFG_VHT_ENABLE_RX_MCS_8_9_internal;
    (*(vht_cap_info)).tx_mcs = (*(cfg_psoc_get_values(psoc))).__CFG_VHT_ENABLE_TX_MCS_8_9_internal;
    (*(vht_cap_info)).rx_mcs2x2 = (((*(cfg_psoc_get_values(psoc))).__CFG_VHT_ENABLE_RX_MCS2x2_8_9_internal) as u8);
    (*(vht_cap_info)).tx_mcs2x2 = (((*(cfg_psoc_get_values(psoc))).__CFG_VHT_ENABLE_TX_MCS2x2_8_9_internal) as u8);
    (*(vht_cap_info)).enable_vht20_mcs9 = (*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_VHT20_MCS9_internal;
    (*(vht_cap_info)).enable2x2 = (*(cfg_psoc_get_values(psoc))).__CFG_VHT_ENABLE_2x2_CAP_FEATURE_internal;
    (*(vht_cap_info)).enable_paid = (*(cfg_psoc_get_values(psoc))).__CFG_VHT_ENABLE_PAID_FEATURE_internal;
    (*(vht_cap_info)).enable_gid = (*(cfg_psoc_get_values(psoc))).__CFG_VHT_ENABLE_GID_FEATURE_internal;
    (*(vht_cap_info)).b24ghz_band = (*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_VHT_FOR_24GHZ_internal;
    (*(vht_cap_info)).vendor_24ghz_band = (*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_VENDOR_VHT_FOR_24GHZ_internal;
    (*(vht_cap_info)).tx_bfee_sap = (*(cfg_psoc_get_values(psoc))).__CFG_VHT_ENABLE_TXBF_SAP_MODE_internal;
    (*(vht_cap_info)).vendor_vhtie = (*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_SUBFEE_IN_VENDOR_VHTIE_internal;
    if (*(vht_cap_info)).enable2x2 {
        (*(vht_cap_info)).su_bformer = (*(cfg_psoc_get_values(psoc))).__CFG_VHT_ENABLE_TX_SU_BEAM_FORMER_internal;
    }
    if ((((((*(vht_cap_info)).enable2x2) as i32)) != 0) && (((((*(vht_cap_info)).su_bformer) as i32)) != 0)) {
        (*(vht_cap_info)).num_soundingdim = (((1 as i32)) as u8);
    }
    (*(vht_cap_info)).tx_bf_cap = (0 as u8);
    (*(vht_cap_info)).as_cap = (0 as u8);
    (*(vht_cap_info)).disable_ldpc_with_txbf_ap = (*(cfg_psoc_get_values(psoc))).__CFG_DISABLE_LDPC_WITH_TXBF_AP_internal;
}

// source line 1901
unsafe extern "C" fn mlme_init_rates_in_cfg(mut psoc: *mut wlan_objmgr_psoc, mut rates: *mut wlan_mlme_rates) {
    (*(rates)).cfp_period = (((1 as i32)) as u8);
    (*(rates)).cfp_max_duration = (((30000 as i32)) as u16);
    (*(rates)).max_htmcs_txdata = (((*(cfg_psoc_get_values(psoc))).__CFG_MAX_HT_MCS_FOR_TX_DATA_internal) as u16);
    (*(rates)).disable_abg_rate_txdata = (*(cfg_psoc_get_values(psoc))).__CFG_DISABLE_ABG_RATE_FOR_TX_DATA_internal;
    (*(rates)).sap_max_mcs_txdata = (((*(cfg_psoc_get_values(psoc))).__CFG_SAP_MAX_MCS_FOR_TX_DATA_internal) as u16);
    (*(rates)).disable_high_ht_mcs_2x2 = (((*(cfg_psoc_get_values(psoc))).__CFG_DISABLE_HIGH_HT_RX_MCS_2x2_internal) as u8);
    ((*(rates)).supported_11b).max_len = (((4 as i32)) as u64);
    qdf_uint8_array_parse(((b"2, 4, 11, 22\0".as_ptr()) as *const u8), (((&raw mut ((*(rates)).supported_11b).data)) as *mut u8), (17u64), (((&raw mut ((*(rates)).supported_11b).len)) as *mut u64));
    ((*(rates)).supported_11a).max_len = (((8 as i32)) as u64);
    qdf_uint8_array_parse(((b"12, 18, 24, 36, 48, 72, 96, 108\0".as_ptr()) as *const u8), (((&raw mut ((*(rates)).supported_11a).data)) as *mut u8), (17u64), (((&raw mut ((*(rates)).supported_11a).len)) as *mut u64));
    ((*(rates)).supported_mcs_set).max_len = (((16 as i32)) as u64);
    qdf_uint8_array_parse(((b"0xff, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0\0".as_ptr()) as *const u8), (((&raw mut ((*(rates)).supported_mcs_set).data)) as *mut u8), (17u64), (((&raw mut ((*(rates)).supported_mcs_set).len)) as *mut u64));
    ((*(rates)).basic_mcs_set).max_len = (((16 as i32)) as u64);
    qdf_uint8_array_parse(((b"0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0\0".as_ptr()) as *const u8), (((&raw mut ((*(rates)).basic_mcs_set).data)) as *mut u8), (17u64), (((&raw mut ((*(rates)).basic_mcs_set).len)) as *mut u64));
    ((*(rates)).current_mcs_set).max_len = (((16 as i32)) as u64);
    qdf_uint8_array_parse(((b"0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0\0".as_ptr()) as *const u8), (((&raw mut ((*(rates)).current_mcs_set).data)) as *mut u8), (17u64), (((&raw mut ((*(rates)).current_mcs_set).len)) as *mut u64));
}

// source line 1941
unsafe extern "C" fn mlme_init_dfs_cfg(mut psoc: *mut wlan_objmgr_psoc, mut dfs_cfg: *mut wlan_mlme_dfs_cfg) {
    (*(dfs_cfg)).dfs_ignore_cac = (*(cfg_psoc_get_values(psoc))).__CFG_IGNORE_CAC_internal;
    (*(dfs_cfg)).dfs_master_capable = (*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_DFS_MASTER_CAPABILITY_internal;
    (*(dfs_cfg)).dfs_disable_channel_switch = (*(cfg_psoc_get_values(psoc))).__CFG_DISABLE_DFS_CH_SWITCH_internal;
    (*(dfs_cfg)).dfs_filter_offload = (*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_DFS_PHYERR_FILTEROFFLOAD_internal;
    (*(dfs_cfg)).dfs_prefer_non_dfs = (*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_NON_DFS_CHAN_ON_RADAR_internal;
    (*(dfs_cfg)).dfs_beacon_tx_enhanced = (*(cfg_psoc_get_values(psoc))).__CFG_DFS_BEACON_TX_ENHANCED_internal;
    (*(dfs_cfg)).dfs_disable_japan_w53 = (*(cfg_psoc_get_values(psoc))).__CFG_DISABLE_DFS_JAPAN_W53_internal;
    (*(dfs_cfg)).sap_tx_leakage_threshold = (*(cfg_psoc_get_values(psoc))).__CFG_SAP_TX_LEAKAGE_THRESHOLD_internal;
    (*(dfs_cfg)).dfs_pri_multiplier = (*(cfg_psoc_get_values(psoc))).__CFG_DFS_RADAR_PRI_MULTIPLIER_internal;
    (*(dfs_cfg)).enable_sap_dfs_puncture = (*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_SAP_DFS_PUNCTURE_internal;
    (*(dfs_cfg)).dfs_discard_mode = (((*(cfg_psoc_get_values(psoc))).__CFG_DISCARD_DFS_CHANNEL_FOR_MODE_internal) as u8);
}

// source line 1968
unsafe extern "C" fn mlme_init_feature_flag_in_cfg(mut psoc: *mut wlan_objmgr_psoc, mut feature_flags: *mut wlan_mlme_feature_flag) {
    (*(feature_flags)).accept_short_slot_assoc = ((0 as i32)) != 0;
    (*(feature_flags)).enable_hcf = ((0 as i32)) != 0;
    (*(feature_flags)).enable_rsn = ((0 as i32)) != 0;
    (*(feature_flags)).enable_short_preamble_11g = ((0 as i32)) != 0;
    (*(feature_flags)).enable_short_slot_time_11g = ((1 as i32)) != 0;
    (*(feature_flags)).channel_bonding_mode = (0 as u32);
    (*(feature_flags)).enable_block_ack = (0 as u32);
    (*(feature_flags)).enable_ampdu = (*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_AMPDUPS_internal;
    (*(feature_flags)).mcc_rts_cts_prot = (((*(cfg_psoc_get_values(psoc))).__CFG_FW_MCC_RTS_CTS_PROT_internal) as u8);
    (*(feature_flags)).mcc_bcast_prob_rsp = (((*(cfg_psoc_get_values(psoc))).__CFG_FW_MCC_BCAST_PROB_RESP_internal) as u8);
    (*(feature_flags)).enable_mcc = ((*(cfg_psoc_get_values(psoc))).__CFG_MCC_FEATURE_internal) != 0;
    (*(feature_flags)).channel_bonding_mode_24ghz = (*(cfg_psoc_get_values(psoc))).__CFG_CHANNEL_BONDING_MODE_24GHZ_internal;
    (*(feature_flags)).channel_bonding_mode_5ghz = (*(cfg_psoc_get_values(psoc))).__CFG_CHANNEL_BONDING_MODE_5GHZ_internal;
    (*(feature_flags)).update_cw_allowed = (*(cfg_psoc_get_values(psoc))).__CFG_ALLOW_UPDATE_CHANNEL_WIDTH_internal;
}

// source line 1997
unsafe extern "C" fn mlme_init_sap_protection_cfg(mut psoc: *mut wlan_objmgr_psoc, mut sap_protection_params: *mut wlan_mlme_sap_protection) {
    (*(sap_protection_params)).protection_enabled = (((65535 as i32)) as u32);
    (*(sap_protection_params)).protection_force_policy = (((5 as i32)) as u8);
    (*(sap_protection_params)).ignore_peer_ht_opmode = (*(cfg_psoc_get_values(psoc))).__CFG_IGNORE_PEER_HT_MODE_internal;
    (*(sap_protection_params)).enable_ap_obss_protection = (*(cfg_psoc_get_values(psoc))).__CFG_AP_OBSS_PROTECTION_ENABLE_internal;
    (*(sap_protection_params)).is_ap_prot_enabled = (*(cfg_psoc_get_values(psoc))).__CFG_AP_ENABLE_PROTECTION_MODE_internal;
    (*(sap_protection_params)).ap_protection_mode = (((*(cfg_psoc_get_values(psoc))).__CFG_AP_PROTECTION_MODE_internal) as u16);
}

// source line 2021
unsafe extern "C" fn mlme_init_he_cap_in_cfg(mut psoc: *mut wlan_objmgr_psoc, mut mlme_cfg: *mut wlan_mlme_cfg) {
    let mut chan_width: u32 = 0 as u32;
    let mut mcs_12_13: u32 = 0 as u32;
    let mut value: u16 = (0 as u16);
    let mut he_caps: *mut wlan_mlme_he_caps = (((&raw mut (*(mlme_cfg)).he_caps)) as *mut wlan_mlme_he_caps);
    let mut is_twt_enabled: bool = ((0 as i32)) != 0;
    sDot11fIEhe_cap::__bf_set_htc_he((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u32));
    sDot11fIEhe_cap::__bf_set_twt_request((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (((*(cfg_psoc_get_values(psoc))).__CFG_TWT_REQUESTOR_internal) as u32));
    sDot11fIEhe_cap::__bf_set_twt_responder((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (((*(cfg_psoc_get_values(psoc))).__CFG_TWT_RESPONDER_internal) as u32));
    sDot11fIEhe_cap::__bf_set_broadcast_twt((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u32));
    is_twt_enabled = (*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_TWT_internal;
    if is_twt_enabled {
        sDot11fIEhe_cap::__bf_set_flex_twt_sched((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (((1 as i32)) as u32));
    }
    sDot11fIEhe_cap::__bf_set_fragmentation((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u32));
    sDot11fIEhe_cap::__bf_set_max_num_frag_msdu_amsdu_exp((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u32));
    sDot11fIEhe_cap::__bf_set_min_frag_size((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u32));
    sDot11fIEhe_cap::__bf_set_trigger_frm_mac_pad((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (((2 as i32)) as u32));
    sDot11fIEhe_cap::__bf_set_multi_tid_aggr_rx_supp((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u32));
    sDot11fIEhe_cap::__bf_set_he_link_adaptation((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u32));
    sDot11fIEhe_cap::__bf_set_all_ack((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u32));
    sDot11fIEhe_cap::__bf_set_trigd_rsp_sched((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u32));
    sDot11fIEhe_cap::__bf_set_a_bsr((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u32));
    sDot11fIEhe_cap::__bf_set_ba_32bit_bitmap((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u32));
    sDot11fIEhe_cap::__bf_set_mu_cascade((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u32));
    sDot11fIEhe_cap::__bf_set_ack_enabled_multitid((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u32));
    sDot11fIEhe_cap::__bf_set_omi_a_ctrl((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u32));
    sDot11fIEhe_cap::__bf_set_ofdma_ra((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u32));
    sDot11fIEhe_cap::__bf_set_max_ampdu_len_exp_ext((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (((3 as i32)) as u32));
    sDot11fIEhe_cap::__bf_set_amsdu_frag((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u32));
    sDot11fIEhe_cap::__bf_set_rx_ctrl_frame((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u32));
    sDot11fIEhe_cap::__bf_set_bsrp_ampdu_aggr((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u16));
    sDot11fIEhe_cap::__bf_set_qtp((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u16));
    sDot11fIEhe_cap::__bf_set_a_bqr((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u16));
    sDot11fIEhe_cap::__bf_set_spatial_reuse_param_rspder((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u16));
    sDot11fIEhe_cap::__bf_set_ndp_feedback_supp((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u16));
    sDot11fIEhe_cap::__bf_set_ops_supp((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u16));
    sDot11fIEhe_cap::__bf_set_amsdu_in_ampdu((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (((1 as i32)) as u16));
    chan_width = (0 as u32);
    sDot11fIEhe_cap::__bf_set_chan_width_0((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), ((chan_width) & ((((1 as i32)) as u32))));
    sDot11fIEhe_cap::__bf_set_chan_width_1((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), ((((chan_width) >> (((1 as i32)) as u32))) & ((((1 as i32)) as u32))));
    sDot11fIEhe_cap::__bf_set_chan_width_2((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), ((((chan_width) >> (((2 as i32)) as u32))) & ((((1 as i32)) as u32))));
    sDot11fIEhe_cap::__bf_set_chan_width_3((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), ((((chan_width) >> (((3 as i32)) as u32))) & ((((1 as i32)) as u32))));
    sDot11fIEhe_cap::__bf_set_chan_width_4((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), ((((chan_width) >> (((4 as i32)) as u32))) & ((((1 as i32)) as u32))));
    sDot11fIEhe_cap::__bf_set_chan_width_5((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), ((((chan_width) >> (((5 as i32)) as u32))) & ((((1 as i32)) as u32))));
    sDot11fIEhe_cap::__bf_set_chan_width_6((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), ((((chan_width) >> (((6 as i32)) as u32))) & ((((1 as i32)) as u32))));
    sDot11fIEhe_cap::__bf_set_multi_tid_aggr_tx_supp((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u16));
    sDot11fIEhe_cap::__bf_set_he_sub_ch_sel_tx_supp((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u16));
    sDot11fIEhe_cap::__bf_set_ul_2x996_tone_ru_supp((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u16));
    sDot11fIEhe_cap::__bf_set_om_ctrl_ul_mu_data_dis_rx((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u16));
    sDot11fIEhe_cap::__bf_set_he_dynamic_smps((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u16));
    sDot11fIEhe_cap::__bf_set_punctured_sounding_supp((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u16));
    sDot11fIEhe_cap::__bf_set_ht_vht_trg_frm_rx_supp((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u16));
    sDot11fIEhe_cap::__bf_set_rx_pream_puncturing((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (*(cfg_psoc_get_values(psoc))).__CFG_HE_RX_PREAM_PUNC_internal);
    sDot11fIEhe_cap::__bf_set_device_class((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u32));
    sDot11fIEhe_cap::__bf_set_ldpc_coding((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u32));
    sDot11fIEhe_cap::__bf_set_he_1x_ltf_800_gi_ppdu((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u32));
    sDot11fIEhe_cap::__bf_set_midamble_tx_rx_max_nsts((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u32));
    sDot11fIEhe_cap::__bf_set_he_4x_ltf_3200_gi_ndp((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u32));
    sDot11fIEhe_cap::__bf_set_tb_ppdu_tx_stbc_lt_80mhz((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u32));
    sDot11fIEhe_cap::__bf_set_rx_stbc_lt_80mhz((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u32));
    sDot11fIEhe_cap::__bf_set_doppler((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u32));
    sDot11fIEhe_cap::__bf_set_ul_mu((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (*(cfg_psoc_get_values(psoc))).__CFG_HE_UL_MUMIMO_internal);
    sDot11fIEhe_cap::__bf_set_dcm_enc_tx((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u32));
    sDot11fIEhe_cap::__bf_set_dcm_enc_rx((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u32));
    sDot11fIEhe_cap::__bf_set_ul_he_mu((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u32));
    sDot11fIEhe_cap::__bf_set_su_beamformer((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u32));
    sDot11fIEhe_cap::__bf_set_su_beamformee((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u32));
    sDot11fIEhe_cap::__bf_set_mu_beamformer((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u32));
    sDot11fIEhe_cap::__bf_set_bfee_sts_lt_80((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u32));
    sDot11fIEhe_cap::__bf_set_bfee_sts_gt_80((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u32));
    sDot11fIEhe_cap::__bf_set_num_sounding_lt_80((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u32));
    sDot11fIEhe_cap::__bf_set_num_sounding_gt_80((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u32));
    sDot11fIEhe_cap::__bf_set_su_feedback_tone16((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u32));
    sDot11fIEhe_cap::__bf_set_mu_feedback_tone16((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u32));
    sDot11fIEhe_cap::__bf_set_codebook_su((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u32));
    sDot11fIEhe_cap::__bf_set_codebook_mu((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u32));
    sDot11fIEhe_cap::__bf_set_beamforming_feedback((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u32));
    sDot11fIEhe_cap::__bf_set_he_er_su_ppdu((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u32));
    sDot11fIEhe_cap::__bf_set_dl_mu_mimo_part_bw((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u32));
    sDot11fIEhe_cap::__bf_set_ppet_present((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u32));
    sDot11fIEhe_cap::__bf_set_srp((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u32));
    sDot11fIEhe_cap::__bf_set_power_boost((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u32));
    sDot11fIEhe_cap::__bf_set_he_ltf_800_gi_4x((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u32));
    sDot11fIEhe_cap::__bf_set_max_nc((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u32));
    sDot11fIEhe_cap::__bf_set_tb_ppdu_tx_stbc_gt_80mhz((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u32));
    sDot11fIEhe_cap::__bf_set_rx_stbc_gt_80mhz((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u32));
    sDot11fIEhe_cap::__bf_set_er_he_ltf_800_gi_4x((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u16));
    sDot11fIEhe_cap::__bf_set_he_ppdu_20_in_40Mhz_2G((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u16));
    sDot11fIEhe_cap::__bf_set_he_ppdu_20_in_160_80p80Mhz((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u16));
    sDot11fIEhe_cap::__bf_set_he_ppdu_80_in_160_80p80Mhz((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u16));
    sDot11fIEhe_cap::__bf_set_er_1x_he_ltf_gi((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u16));
    sDot11fIEhe_cap::__bf_set_midamble_tx_rx_1x_he_ltf((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u16));
    sDot11fIEhe_cap::__bf_set_dcm_max_bw((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u16));
    sDot11fIEhe_cap::__bf_set_longer_than_16_he_sigb_ofdm_sym((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u16));
    sDot11fIEhe_cap::__bf_set_non_trig_cqi_feedback((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u16));
    sDot11fIEhe_cap::__bf_set_tx_1024_qam_lt_242_tone_ru((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u16));
    sDot11fIEhe_cap::__bf_set_rx_1024_qam_lt_242_tone_ru((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u16));
    sDot11fIEhe_cap::__bf_set_rx_full_bw_su_he_mu_compress_sigb((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u16));
    sDot11fIEhe_cap::__bf_set_rx_full_bw_su_he_mu_non_cmpr_sigb((((&raw mut (*(he_caps)).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u16));
    ((*(he_caps)).dot11_he_cap).rx_he_mcs_map_lt_80 = (((*(cfg_psoc_get_values(psoc))).__CFG_HE_RX_MCS_MAP_LT_80_internal) as u16);
    ((*(he_caps)).dot11_he_cap).tx_he_mcs_map_lt_80 = (((*(cfg_psoc_get_values(psoc))).__CFG_HE_TX_MCS_MAP_LT_80_internal) as u16);
    value = (((*(cfg_psoc_get_values(psoc))).__CFG_HE_RX_MCS_MAP_160_internal) as u16);
    qdf_mem_copy((((((&raw mut ((*(he_caps)).dot11_he_cap).rx_he_mcs_map_160)) as *mut [u8; 2])) as *mut core::ffi::c_void), (((((&raw mut (value))) as *mut u16)) as *const core::ffi::c_void), (((2u64)) as u32));
    value = (((*(cfg_psoc_get_values(psoc))).__CFG_HE_TX_MCS_MAP_160_internal) as u16);
    qdf_mem_copy((((((&raw mut ((*(he_caps)).dot11_he_cap).tx_he_mcs_map_160)) as *mut [u8; 2])) as *mut core::ffi::c_void), (((((&raw mut (value))) as *mut u16)) as *const core::ffi::c_void), (((2u64)) as u32));
    value = (((65520 as i32)) as u16);
    qdf_mem_copy((((((&raw mut ((*(he_caps)).dot11_he_cap).rx_he_mcs_map_80_80)) as *mut [u8; 2])) as *mut core::ffi::c_void), (((((&raw mut (value))) as *mut u16)) as *const core::ffi::c_void), (((2u64)) as u32));
    value = (((65520 as i32)) as u16);
    qdf_mem_copy((((((&raw mut ((*(he_caps)).dot11_he_cap).tx_he_mcs_map_80_80)) as *mut [u8; 2])) as *mut core::ffi::c_void), (((((&raw mut (value))) as *mut u16)) as *const core::ffi::c_void), (((2u64)) as u32));
    (*(he_caps)).he_ops_basic_mcs_nss = (((65532 as i32)) as u32);
    (*(he_caps)).he_dynamic_fragmentation = (((*(cfg_psoc_get_values(psoc))).__CFG_HE_DYNAMIC_FRAGMENTATION_internal) as u8);
    (*(he_caps)).enable_ul_mimo = (((*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_UL_MIMO_internal) as u8);
    (*(he_caps)).enable_ul_ofdm = (((*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_UL_OFDMA_internal) as u8);
    (*(he_caps)).he_sta_obsspd = (*(cfg_psoc_get_values(psoc))).__CFG_HE_STA_OBSSPD_internal;
    qdf_mem_zero((((((&raw mut (*(he_caps)).he_ppet_2g)) as *mut u8)) as *mut core::ffi::c_void), (((25 as i32)) as u32));
    qdf_mem_zero((((((&raw mut (*(he_caps)).he_ppet_5g)) as *mut u8)) as *mut core::ffi::c_void), (((25 as i32)) as u32));
    mcs_12_13 = (*(cfg_psoc_get_values(psoc))).__CFG_HE_MCS_12_13_SUPPORT_internal;
    ((*(mlme_cfg)).he_caps).he_mcs_12_13_supp_2g = ((((mcs_12_13) & ((((65535 as i32)) as u32)))) as u16);
    ((*(mlme_cfg)).he_caps).he_mcs_12_13_supp_5g = ((((((mcs_12_13) >> (((16 as i32)) as u32))) & ((((65535 as i32)) as u32)))) as u16);
    ((*(mlme_cfg)).he_caps).disable_sap_mcs_12_13 = (*(cfg_psoc_get_values(psoc))).__CFG_DISABLE_MCS_12_13_SAP_internal;
}

// source line 2241
unsafe extern "C" fn mlme_init_disable_twt_info(mut psoc: *mut wlan_objmgr_psoc, mut twt_cfg: *mut wlan_mlme_cfg_twt) {
    (*(twt_cfg)).disable_twt_info_frame = (*(cfg_psoc_get_values(psoc))).__CFG_DISABLE_TWT_INFO_FRAME_internal;
}

// source line 2256
unsafe extern "C" fn mlme_init_twt_cfg(mut psoc: *mut wlan_objmgr_psoc, mut twt_cfg: *mut wlan_mlme_cfg_twt) {
    let mut bcast_conf: u32 = (*(cfg_psoc_get_values(psoc))).__CFG_BCAST_TWT_REQ_RESP_internal;
    (*(twt_cfg)).is_twt_enabled = (*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_TWT_internal;
    (*(twt_cfg)).twt_congestion_timeout = (*(cfg_psoc_get_values(psoc))).__CFG_TWT_CONGESTION_TIMEOUT_internal;
    (*(twt_cfg)).enable_twt_24ghz = (*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_TWT_24GHZ_internal;
    (*(twt_cfg)).is_bcast_requestor_enabled = (((bcast_conf) & ((((1 as i32)) as u32)))) != 0;
    (*(twt_cfg)).is_bcast_responder_enabled = (((((bcast_conf) >> (((1 as i32)) as u32))) & ((((1 as i32)) as u32)))) != 0;
    mlme_init_disable_twt_info(psoc, twt_cfg);
}

// source line 2276
unsafe extern "C" fn mlme_init_eht_cap_in_cfg(mut psoc: *mut wlan_objmgr_psoc, mut mlme_cfg: *mut wlan_mlme_cfg) {
    let mut eht_caps: *mut wlan_mlme_eht_caps = (((&raw mut (*(mlme_cfg)).eht_caps)) as *mut wlan_mlme_eht_caps);
    sDot11fIEeht_cap::__bf_set_su_beamformer((((&raw mut (*(eht_caps)).dot11_eht_cap)) as *mut sDot11fIEeht_cap), (((1 as i32)) as u32));
    sDot11fIEeht_cap::__bf_set_su_beamformee((((&raw mut (*(eht_caps)).dot11_eht_cap)) as *mut sDot11fIEeht_cap), (((1 as i32)) as u32));
    sDot11fIEeht_cap::__bf_set_mu_bformer_le_80mhz((((&raw mut (*(eht_caps)).dot11_eht_cap)) as *mut sDot11fIEeht_cap), (((1 as i32)) as u32));
    sDot11fIEeht_cap::__bf_set_mu_bformer_160mhz((((&raw mut (*(eht_caps)).dot11_eht_cap)) as *mut sDot11fIEeht_cap), (((1 as i32)) as u32));
    sDot11fIEeht_cap::__bf_set_mu_bformer_320mhz((((&raw mut (*(eht_caps)).dot11_eht_cap)) as *mut sDot11fIEeht_cap), (((1 as i32)) as u32));
    sDot11fIEeht_cap::__bf_set_bfee_ss_le_80mhz((((&raw mut (*(eht_caps)).dot11_eht_cap)) as *mut sDot11fIEeht_cap), (((3 as i32)) as u32));
    sDot11fIEeht_cap::__bf_set_bfee_ss_160mhz((((&raw mut (*(eht_caps)).dot11_eht_cap)) as *mut sDot11fIEeht_cap), (((3 as i32)) as u32));
    sDot11fIEeht_cap::__bf_set_bfee_ss_320mhz((((&raw mut (*(eht_caps)).dot11_eht_cap)) as *mut sDot11fIEeht_cap), (((3 as i32)) as u32));
    sDot11fIEeht_cap::__bf_set_num_sounding_dim_le_80mhz((((&raw mut (*(eht_caps)).dot11_eht_cap)) as *mut sDot11fIEeht_cap), (0 as u32));
    sDot11fIEeht_cap::__bf_set_num_sounding_dim_160mhz((((&raw mut (*(eht_caps)).dot11_eht_cap)) as *mut sDot11fIEeht_cap), (0 as u32));
    sDot11fIEeht_cap::__bf_set_num_sounding_dim_320mhz((((&raw mut (*(eht_caps)).dot11_eht_cap)) as *mut sDot11fIEeht_cap), (0 as u32));
}

// source line 2312
unsafe extern "C" fn is_sae_sap_enabled(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return (*(cfg_psoc_get_values(psoc))).__CFG_IS_SAP_SAE_ENABLED_internal;
}

// source line 2317
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_vdev_is_sae_auth_type(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut auth_mode: i32 = 0 as i32;
    let mut key_mgmt: i32 = 0 as i32;
    auth_mode = wlan_crypto_get_param(vdev, (0 as u32));
    key_mgmt = wlan_crypto_get_param(vdev, (((7 as i32)) as u32));
    if ((((auth_mode) == (((1 as i32)).wrapping_neg()))) || (((key_mgmt) == (((1 as i32)).wrapping_neg())))) {
        return ((0 as i32)) != 0;
    }
    if (((((auth_mode) & ((512 as i32)))) != 0) || ((((((((((key_mgmt) & ((1024 as i32)))) != 0) || ((((key_mgmt) & ((2048 as i32)))) != 0))) || ((((key_mgmt) & ((134217728 as i32)))) != 0))) || ((((key_mgmt) & ((268435456 as i32)))) != 0)))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 2339
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_get_rand_from_lst_for_freq(mut freq_lst: *mut u16, mut num_chan: u8) -> u16 {
    let mut i: u8 = 0 as u8;
    let mut rand_byte: u32 = (0 as u32);
    if (((!((num_chan) != 0))) || ((!(!(freq_lst).is_null())))) {
        __qdf_trace_noop((((31 as i32)) as u32), ((b"invalid param freq_lst %pK, num_chan = %d\0".as_ptr()) as *const u8), freq_lst, ((num_chan) as i32));
        return (0 as u16);
    }
    get_random_bytes((((((((&raw mut (rand_byte))) as *mut u32)) as *mut u8)) as *mut core::ffi::c_void), (((1 as i32)) as u64));
    i = (({ let __a: u64 = ((((rand_byte) as u64)).wrapping_add(qdf_mc_timer_get_system_ticks())); let __b: u64 = ((num_chan) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u8);
    return (*(freq_lst).wrapping_offset((i) as isize));
}

// source line 2365
#[inline(always)]
unsafe extern "C" fn mlme_init_sap_mlo_cfg(mut psoc: *mut wlan_objmgr_psoc, mut sap_cfg: *mut wlan_mlme_cfg_sap) {
}

// source line 2371
unsafe extern "C" fn mlme_init_sap_cfg(mut psoc: *mut wlan_objmgr_psoc, mut sap_cfg: *mut wlan_mlme_cfg_sap) {
    (*(sap_cfg)).beacon_interval = (((*(cfg_psoc_get_values(psoc))).__CFG_BEACON_INTERVAL_internal) as u16);
    (*(sap_cfg)).dtim_interval = (((1 as i32)) as u16);
    (*(sap_cfg)).listen_interval = (((1 as i32)) as u16);
    (*(sap_cfg)).sap_11g_policy = ((0 as i32)) != 0;
    (*(sap_cfg)).assoc_sta_limit = (((10 as i32)) as u8);
    (*(sap_cfg)).enable_lte_coex = (*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_LTE_COEX_internal;
    (*(sap_cfg)).rate_tx_mgmt = (((*(cfg_psoc_get_values(psoc))).__CFG_RATE_FOR_TX_MGMT_internal) as u8);
    (*(sap_cfg)).rate_tx_mgmt_2g = (((*(cfg_psoc_get_values(psoc))).__CFG_RATE_FOR_TX_MGMT_2G_internal) as u8);
    (*(sap_cfg)).rate_tx_mgmt_5g = (((*(cfg_psoc_get_values(psoc))).__CFG_RATE_FOR_TX_MGMT_5G_internal) as u8);
    (*(sap_cfg)).tele_bcn_wakeup_en = (*(cfg_psoc_get_values(psoc))).__CFG_TELE_BCN_WAKEUP_EN_internal;
    (*(sap_cfg)).tele_bcn_max_li = (((*(cfg_psoc_get_values(psoc))).__CFG_TELE_BCN_MAX_LI_internal) as u8);
    (*(sap_cfg)).sap_get_peer_info = (*(cfg_psoc_get_values(psoc))).__CFG_SAP_GET_PEER_INFO_internal;
    (*(sap_cfg)).sap_allow_all_chan_param_name = (*(cfg_psoc_get_values(psoc))).__CFG_SAP_ALLOW_ALL_CHANNEL_PARAM_internal;
    (*(sap_cfg)).sap_max_no_peers = (((*(cfg_psoc_get_values(psoc))).__CFG_SAP_MAX_NO_PEERS_internal) as u8);
    (*(sap_cfg)).sap_max_offload_peers = (((*(cfg_psoc_get_values(psoc))).__CFG_SAP_MAX_OFFLOAD_PEERS_internal) as u8);
    (*(sap_cfg)).sap_max_offload_reorder_buffs = (((*(cfg_psoc_get_values(psoc))).__CFG_SAP_MAX_OFFLOAD_REORDER_BUFFS_internal) as u8);
    (*(sap_cfg)).sap_ch_switch_beacon_cnt = (((*(cfg_psoc_get_values(psoc))).__CFG_SAP_CH_SWITCH_BEACON_CNT_internal) as u8);
    (*(sap_cfg)).sap_ch_switch_mode = (*(cfg_psoc_get_values(psoc))).__CFG_SAP_CH_SWITCH_MODE_internal;
    (*(sap_cfg)).sap_internal_restart = (*(cfg_psoc_get_values(psoc))).__CFG_SAP_INTERNAL_RESTART_internal;
    (*(sap_cfg)).chan_switch_hostapd_rate_enabled_name = (*(cfg_psoc_get_values(psoc))).__CFG_CHAN_SWITCH_HOSTAPD_RATE_ENABLED_NAME_internal;
    (*(sap_cfg)).reduced_beacon_interval = (((*(cfg_psoc_get_values(psoc))).__CFG_REDUCED_BEACON_INTERVAL_internal) as u8);
    (*(sap_cfg)).max_li_modulated_dtim_time = (((*(cfg_psoc_get_values(psoc))).__CFG_MAX_LI_MODULATED_DTIM_internal) as u8);
    (*(sap_cfg)).country_code_priority = (*(cfg_psoc_get_values(psoc))).__CFG_COUNTRY_CODE_PRIORITY_internal;
    (*(sap_cfg)).sap_pref_chan_location = (((*(cfg_psoc_get_values(psoc))).__CFG_SAP_PREF_CHANNEL_LOCATION_internal) as u8);
    (*(sap_cfg)).sap_force_11n_for_11ac = (*(cfg_psoc_get_values(psoc))).__CFG_SAP_FORCE_11N_FOR_11AC_internal;
    (*(sap_cfg)).go_force_11n_for_11ac = (*(cfg_psoc_get_values(psoc))).__CFG_GO_FORCE_11N_FOR_11AC_internal;
    (*(sap_cfg)).ap_random_bssid_enable = (*(cfg_psoc_get_values(psoc))).__CFG_AP_ENABLE_RANDOM_BSSID_internal;
    (*(sap_cfg)).sap_mcc_chnl_avoid = (((*(cfg_psoc_get_values(psoc))).__CFG_SAP_MCC_CHANNEL_AVOIDANCE_internal) as u8);
    (*(sap_cfg)).sap_11ac_override = (*(cfg_psoc_get_values(psoc))).__CFG_SAP_11AC_OVERRIDE_internal;
    (*(sap_cfg)).go_11ac_override = (*(cfg_psoc_get_values(psoc))).__CFG_GO_11AC_OVERRIDE_internal;
    (*(sap_cfg)).sap_sae_enabled = is_sae_sap_enabled(psoc);
    (*(sap_cfg)).is_sap_bcast_deauth_enabled = (*(cfg_psoc_get_values(psoc))).__CFG_IS_SAP_BCAST_DEAUTH_ENABLED_internal;
    (*(sap_cfg)).is_6g_sap_fd_enabled = (*(cfg_psoc_get_values(psoc))).__CFG_6G_SAP_FILS_DISCOVERY_ENABLED_internal;
    (*(sap_cfg)).disable_bcn_prot = (*(cfg_psoc_get_values(psoc))).__CFG_DISABLE_SAP_BCN_PROT_internal;
    (*(sap_cfg)).sap_ps_with_twt_enable = (*(cfg_psoc_get_values(psoc))).__CFG_SAP_PS_WITH_TWT_internal;
    mlme_init_sap_mlo_cfg(psoc, sap_cfg);
}

// source line 2432
unsafe extern "C" fn mlme_init_obss_ht40_cfg(mut psoc: *mut wlan_objmgr_psoc, mut obss_ht40: *mut wlan_mlme_obss_ht40) {
    (*(obss_ht40)).active_dwelltime = (*(cfg_psoc_get_values(psoc))).__CFG_OBSS_HT40_SCAN_ACTIVE_DWELL_TIME_internal;
    (*(obss_ht40)).passive_dwelltime = (*(cfg_psoc_get_values(psoc))).__CFG_OBSS_HT40_SCAN_PASSIVE_DWELL_TIME_internal;
    (*(obss_ht40)).width_trigger_interval = (*(cfg_psoc_get_values(psoc))).__CFG_OBSS_HT40_SCAN_WIDTH_TRIGGER_INTERVAL_internal;
    (*(obss_ht40)).passive_per_channel = (((200 as i32)) as u32);
    (*(obss_ht40)).active_per_channel = (((20 as i32)) as u32);
    (*(obss_ht40)).width_trans_delay = (((5 as i32)) as u32);
    (*(obss_ht40)).scan_activity_threshold = (((25 as i32)) as u32);
    (*(obss_ht40)).is_override_ht20_40_24g = (*(cfg_psoc_get_values(psoc))).__CFG_OBSS_HT40_OVERRIDE_HT40_20_24GHZ_internal;
    (*(obss_ht40)).obss_detection_offload_enabled = ((0 as i32)) != 0;
    (*(obss_ht40)).obss_color_collision_offload_enabled = ((0 as i32)) != 0;
    (*(obss_ht40)).bss_color_collision_det_sta = (*(cfg_psoc_get_values(psoc))).__CFG_BSS_CLR_COLLISION_DETCN_STA_internal;
}

// source line 2459
unsafe extern "C" fn mlme_init_threshold_cfg(mut psoc: *mut wlan_objmgr_psoc, mut threshold: *mut wlan_mlme_threshold) {
    (*(threshold)).rts_threshold = (*(cfg_psoc_get_values(psoc))).__CFG_RTS_THRESHOLD_internal;
    (*(threshold)).frag_threshold = (*(cfg_psoc_get_values(psoc))).__CFG_FRAG_THRESHOLD_internal;
}

// source line 2467
unsafe extern "C" fn mlme_is_freq_present_in_list(mut normalize_weight_chan_list: *mut acs_weight, mut num_freq: u8, mut freq: u32, mut index: *mut u8) -> bool {
    let mut i: u8 = 0 as u8;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as i32)) < (((num_freq) as i32)))) && (((((i) as i32)) < ((102 as i32)))))) { break '__kf_loop_1; }
            if ((((*(normalize_weight_chan_list).wrapping_offset((i) as isize))).chan_freq) == (freq)) {
                (*(index)) = i;
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 2483
unsafe extern "C" fn mlme_acs_parse_weight_list(mut psoc: *mut wlan_objmgr_psoc, mut acs: *mut wlan_mlme_acs) {
    let mut acs_weight: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut str1: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut str2: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut acs_weight_temp: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut is_range: u8 = 0 as u8;
    let mut freq1: i32 = 0 as i32;
    let mut freq2: i32 = 0 as i32;
    let mut normalize_factor: i32 = 0 as i32;
    let mut num_acs_weight: u8 = 0 as u8;
    let mut num_acs_weight_range: u8 = 0 as u8;
    let mut index: u8 = 0 as u8;
    let mut weight_list: *mut acs_weight = (core::ptr::null_mut::<core::ffi::c_void>() as *mut acs_weight);
    let mut range_list: *mut acs_weight_range = (core::ptr::null_mut::<core::ffi::c_void>() as *mut acs_weight_range);
    '__lbl_end: {
        str2 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        is_range = (((45 as i32)) as u8);
        num_acs_weight = (0 as u8);
        num_acs_weight_range = (0 as u8);
        index = (0 as u8);
        weight_list = (((&raw mut (*(acs)).normalize_weight_chan)) as *mut acs_weight);
        range_list = (((&raw mut (*(acs)).normalize_weight_range)) as *mut acs_weight_range);
        if (!((qdf_str_len((((&raw mut (*(cfg_psoc_get_values(psoc))).__CFG_NORMALIZE_ACS_WEIGHT_internal)) as *const u8))) != 0)) {
            return;
        }
        acs_weight = ((__qdf_mem_malloc((((500 as i32)) as u64), ((b"mlme_acs_parse_weight_list\0".as_ptr()) as *const u8), (((2495 as i32)) as u32))) as *mut u8);
        if (!(!(acs_weight).is_null())) {
            return;
        }
        qdf_mem_copy(((acs_weight) as *mut core::ffi::c_void), (((((&raw mut (*(cfg_psoc_get_values(psoc))).__CFG_NORMALIZE_ACS_WEIGHT_internal)) as *const u8)) as *const core::ffi::c_void), (((500 as i32)) as u32));
        acs_weight_temp = acs_weight;
        '__kf_loop_1: while !(acs_weight_temp).is_null() {
            str1 = strsep((((&raw mut (acs_weight_temp))) as *mut *mut u8), ((b",\0".as_ptr()) as *const u8));
            if (!(!(str1).is_null())) {
                break '__lbl_end;
            }
            freq1 = (0 as i32);
            freq2 = (0 as i32);
            if !(strchr(((str1) as *const u8), ((is_range) as i32))).is_null() {
                str2 = strsep((((&raw mut (str1))) as *mut *mut u8), ((b"-\0".as_ptr()) as *const u8));
                sscanf(((str2) as *const u8), ((b"%d\0".as_ptr()) as *const u8), (((&raw mut (freq1))) as *mut i32));
                sscanf(((str1) as *const u8), ((b"%d\0".as_ptr()) as *const u8), (((&raw mut (freq2))) as *mut i32));
                strsep((((&raw mut (str1))) as *mut *mut u8), ((b"=\0".as_ptr()) as *const u8));
                if (!(!(str1).is_null())) {
                    break '__lbl_end;
                }
                sscanf(((str1) as *const u8), ((b"%d\0".as_ptr()) as *const u8), (((&raw mut (normalize_factor))) as *mut i32));
                if ((((num_acs_weight_range) as i32)) == ((10 as i32))) {
                    continue '__kf_loop_1;
                }
                ((*(range_list).wrapping_offset((num_acs_weight_range) as isize))).normalize_weight = ((normalize_factor) as u8);
                ((*(range_list).wrapping_offset((num_acs_weight_range) as isize))).start_freq = ((freq1) as u32);
                ((*(range_list).wrapping_offset(({ let __old = num_acs_weight_range; let __nv = (__old).wrapping_add(1); num_acs_weight_range = __nv; __old }) as isize))).end_freq = ((freq2) as u32);
            } else {
                sscanf(((str1) as *const u8), ((b"%d\0".as_ptr()) as *const u8), (((&raw mut (freq1))) as *mut i32));
                strsep((((&raw mut (str1))) as *mut *mut u8), ((b"=\0".as_ptr()) as *const u8));
                if (((!(!(str1).is_null()))) || ((!(!(weight_list).is_null())))) {
                    break '__lbl_end;
                }
                sscanf(((str1) as *const u8), ((b"%d\0".as_ptr()) as *const u8), (((&raw mut (normalize_factor))) as *mut i32));
                if mlme_is_freq_present_in_list(weight_list, num_acs_weight, ((freq1) as u32), (((&raw mut (index))) as *mut u8)) {
                    ((*(weight_list).wrapping_offset((index) as isize))).normalize_weight = ((normalize_factor) as u8);
                } else {
                    if ((((num_acs_weight) as i32)) == ((102 as i32))) {
                        continue '__kf_loop_1;
                    }
                    ((*(weight_list).wrapping_offset((num_acs_weight) as isize))).chan_freq = ((freq1) as u32);
                    ((*(weight_list).wrapping_offset(({ let __old = num_acs_weight; let __nv = (__old).wrapping_add(1); num_acs_weight = __nv; __old }) as isize))).normalize_weight = ((normalize_factor) as u8);
                }
            }
        }
        (*(acs)).normalize_weight_num_chan = ((num_acs_weight) as u16);
        (*(acs)).num_weight_range = ((num_acs_weight_range) as u16);
    } // label: end
    __qdf_mem_free(((acs_weight) as *mut core::ffi::c_void));
}

// source line 2553
unsafe extern "C" fn mlme_init_acs_cfg(mut psoc: *mut wlan_objmgr_psoc, mut acs: *mut wlan_mlme_acs) {
    let mut acs_config_features: u32 = 0 as u32;
    (*(acs)).is_acs_with_more_param = (*(cfg_psoc_get_values(psoc))).__CFG_ACS_WITH_MORE_PARAM_internal;
    (*(acs)).auto_channel_select_weight = (*(cfg_psoc_get_values(psoc))).__CFG_AUTO_CHANNEL_SELECT_WEIGHT_internal;
    (*(acs)).is_vendor_acs_support = (*(cfg_psoc_get_values(psoc))).__CFG_USER_AUTO_CHANNEL_SELECTION_internal;
    (*(acs)).force_sap_start = (*(cfg_psoc_get_values(psoc))).__CFG_ACS_FORCE_START_SAP_internal;
    (*(acs)).is_acs_support_for_dfs_ltecoex = (*(cfg_psoc_get_values(psoc))).__CFG_USER_ACS_DFS_LTE_internal;
    (*(acs)).is_external_acs_policy = (*(cfg_psoc_get_values(psoc))).__CFG_EXTERNAL_ACS_POLICY_internal;
    (*(acs)).np_chan_weightage = (*(cfg_psoc_get_values(psoc))).__CFG_ACS_NP_CHAN_WEIGHT_internal;
    (*(acs)).acs_prefer_6ghz_psc = ((1 as i32)) != 0;
    mlme_acs_parse_weight_list(psoc, acs);
    acs_config_features = (*(cfg_psoc_get_values(psoc))).__CFG_ACS_CONFIG_FEATURE_BITMAP_internal;
    (*(acs)).lin_bss_score_en = (((acs_config_features) & ((((1 as i32)) as u32)))) != 0;
    (*(acs)).lin_rssi_score_en = (((acs_config_features) & ((((2 as i32)) as u32)))) != 0;
    (*(acs)).load_score_en = (((acs_config_features) & ((((4 as i32)) as u32)))) != 0;
    (*(acs)).same_weight_chan_rand_en = (((acs_config_features) & ((((8 as i32)) as u32)))) != 0;
    (*(acs)).termi_on_1st_clean_chan_en = (((acs_config_features) & ((((16 as i32)) as u32)))) != 0;
    (*(acs)).rssi_score_thrs = (((*(cfg_psoc_get_values(psoc))).__CFG_ACS_RSSI_SCORE_THR_internal) as i16);
}

// source line 2589
unsafe extern "C" fn mlme_init_product_details_cfg(mut product_details: *mut wlan_mlme_product_details_cfg) {
    qdf_str_lcopy((((&raw mut (*(product_details)).manufacturer_name)) as *mut u8), ((b"Qualcomm Atheros\0".as_ptr()) as *const u8), (((64u64)) as u32));
    qdf_str_lcopy((((&raw mut (*(product_details)).manufacture_product_name)) as *mut u8), ((b"11n-AP\0".as_ptr()) as *const u8), (((32u64)) as u32));
    qdf_str_lcopy((((&raw mut (*(product_details)).manufacture_product_version)) as *mut u8), ((b"SN1234\0".as_ptr()) as *const u8), (((32u64)) as u32));
    qdf_str_lcopy((((&raw mut (*(product_details)).model_name)) as *mut u8), ((b"WFR4031\0".as_ptr()) as *const u8), (((32u64)) as u32));
    qdf_str_lcopy((((&raw mut (*(product_details)).model_number)) as *mut u8), ((b"MN1234\0".as_ptr()) as *const u8), (((32u64)) as u32));
}

// source line 2610
unsafe extern "C" fn mlme_init_sta_mlo_cfg(mut psoc: *mut wlan_objmgr_psoc, mut sta: *mut wlan_mlme_sta_cfg) {
    (*(sta)).mlo_support_link_num = (((*(cfg_psoc_get_values(psoc))).__CFG_MLO_SUPPORT_LINK_NUM_internal) as u8);
    (*(sta)).mlo_support_link_band = (((*(cfg_psoc_get_values(psoc))).__CFG_MLO_SUPPORT_LINK_BAND_internal) as u8);
    (*(sta)).mlo_max_simultaneous_links = (((1 as i32)) as u8);
    (*(sta)).mlo_prefer_percentage = (((*(cfg_psoc_get_values(psoc))).__CFG_MLO_PREFER_PERCENTAGE_internal) as i8);
    (*(sta)).mlo_same_link_mld_address = ((0 as i32)) != 0;
    (*(sta)).mlo_5gl_5gh_mlsr = (*(cfg_psoc_get_values(psoc))).__CFG_MLO_MLO_5GL_5GH_MLSR_internal;
    (*(sta)).epcs_capability = (*(cfg_psoc_get_values(psoc))).__CFG_MLO_EPCS_SUPPORT_ENABLE_internal;
    __qdf_trace_noop((((104 as i32)) as u32), ((b"mlo_support_link_num: %d, mlo_support_link_band: 0x%x\0".as_ptr()) as *const u8), (((*(sta)).mlo_support_link_num) as i32), (((*(sta)).mlo_support_link_band) as i32));
}

// source line 2633
unsafe extern "C" fn wlan_get_vdev_link_removed_flag(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut is_mlo_link_removed: bool = ((0 as i32)) != 0;
    let mut link_id: u8 = 0 as u8;
    let mut link_info: *mut mlo_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
    if (!(mlo_is_mld_sta(vdev))) {
        return ((0 as i32)) != 0;
    }
    link_id = wlan_vdev_get_link_id(vdev);
    link_info = mlo_mgr_get_ap_link_by_link_id((*(vdev)).mlo_dev_ctx, ((link_id) as i32));
    if !(link_info).is_null() {
        is_mlo_link_removed = (!((!((qdf_atomic_test_bit((0 as i32), (((((&raw mut (*(link_info)).link_status_flags)) as *mut u64)) as *mut u64))) != 0))));
    } else {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: link info null, id %d\0".as_ptr()) as *const u8), ((b"wlan_get_vdev_link_removed_flag\0".as_ptr()) as *const u8), ((link_id) as i32));
    }
    return is_mlo_link_removed;
}

// source line 2654
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_get_vdev_link_removed_flag_by_vdev_id(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> bool {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut is_mlo_link_removed: bool = false;
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((67 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: get vdev failed for id %d\0".as_ptr()) as *const u8), ((b"wlan_get_vdev_link_removed_flag_by_vdev_id\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return ((0 as i32)) != 0;
    }
    is_mlo_link_removed = wlan_get_vdev_link_removed_flag(vdev);
    wlan_objmgr_vdev_release_ref(vdev, (((67 as i32)) as u32));
    return is_mlo_link_removed;
}

// source line 2674
unsafe extern "C" fn wlan_set_vdev_link_removed_flag(mut vdev: *mut wlan_objmgr_vdev, mut removed: bool) -> u32 {
    let mut link_id: u8 = 0 as u8;
    let mut link_info: *mut mlo_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
    let mut is_mlo_link_removed: bool = false;
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev NULL\0".as_ptr()) as *const u8), ((b"wlan_set_vdev_link_removed_flag\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (!(mlo_is_mld_sta(vdev))) {
        __qdf_trace_noop((((31 as i32)) as u32), ((b"vdev not mld sta\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    link_id = wlan_vdev_get_link_id(vdev);
    link_info = mlo_mgr_get_ap_link_by_link_id((*(vdev)).mlo_dev_ctx, ((link_id) as i32));
    if (!(!(link_info).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: link info null, id %d\0".as_ptr()) as *const u8), ((b"wlan_set_vdev_link_removed_flag\0".as_ptr()) as *const u8), ((link_id) as i32));
        return (((4 as i32)) as u32);
    }
    is_mlo_link_removed = (!((!((qdf_atomic_test_bit((0 as i32), (((((&raw mut (*(link_info)).link_status_flags)) as *mut u64)) as *mut u64))) != 0))));
    if ((((removed) as i32)) == (((is_mlo_link_removed) as i32))) {
        return (0 as u32);
    }
    __qdf_trace_noop((((31 as i32)) as u32), ((b"mlo sta vdev %d link %d link removed flag %d\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), ((link_id) as i32), ((removed) as i32));
    if removed {
        qdf_atomic_set_bit((0 as i32), (((((&raw mut (*(link_info)).link_status_flags)) as *mut u64)) as *mut u64));
    } else {
        qdf_atomic_clear_bit((0 as i32), (((((&raw mut (*(link_info)).link_status_flags)) as *mut u64)) as *mut u64));
    }
    return (0 as u32);
}

// source line 2715
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_set_vdev_link_removed_flag_by_vdev_id(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut removed: bool) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut status: u32 = 0 as u32;
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((67 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev null for id %d\0".as_ptr()) as *const u8), ((b"wlan_set_vdev_link_removed_flag_by_vdev_id\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (((4 as i32)) as u32);
    }
    if (!(mlo_is_mld_sta(vdev))) {
        __qdf_trace_noop((((31 as i32)) as u32), ((b"vdev %d not mld sta\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        wlan_objmgr_vdev_release_ref(vdev, (((67 as i32)) as u32));
        return (((4 as i32)) as u32);
    }
    status = wlan_set_vdev_link_removed_flag(vdev, removed);
    wlan_objmgr_vdev_release_ref(vdev, (((67 as i32)) as u32));
    return status;
}

// source line 2741
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_clear_mlo_sta_link_removed_flag(mut vdev: *mut wlan_objmgr_vdev) {
    let mut i: u8 = 0 as u8;
    let mut link_info: *mut mlo_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
    if (((!(!(vdev).is_null()))) || ((!(mlo_is_mld_sta(vdev))))) {
        return;
    }
    link_info = mlo_mgr_get_ap_link(vdev);
    if (!(!(link_info).is_null())) {
        return;
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((3 as i32)))) { break '__kf_loop_1; }
            qdf_atomic_clear_bit((0 as i32), (((((&raw mut ((*(link_info).wrapping_offset((i) as isize))).link_status_flags)) as *mut u64)) as *mut u64));
        }
    }
}

// source line 2758
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_get_mlo_link_agnostic_flag(mut vdev: *mut wlan_objmgr_vdev, mut dest_addr: *mut u8) -> bool {
    let mut bss_peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut pdev: *mut wlan_objmgr_pdev = ((*(vdev)).vdev_objmgr).wlan_pdev;
    let mut mlo_link_agnostic: bool = ((0 as i32)) != 0;
    let mut peer_mld_addr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if (!(wlan_vdev_mlme_is_mlo_vdev(vdev))) {
        return mlo_link_agnostic;
    }
    if ((wlan_vdev_mlme_get_opmode(vdev)) == ((0 as u32))) {
        if (((!(wlan_mlo_mgr_is_link_switch_in_progress(vdev)))) && ((!(mlo_is_mld_vdevs_active(vdev))))) {
            return mlo_link_agnostic;
        }
        bss_peer = wlan_objmgr_vdev_try_get_bsspeer(vdev, (((67 as i32)) as u32));
        if (!(!(bss_peer).is_null())) {
            return mlo_link_agnostic;
        }
        peer_mld_addr = wlan_peer_mlme_get_mldaddr(bss_peer);
        if (((!((qdf_mem_cmp((((((&raw mut (*(bss_peer)).macaddr)) as *mut u8)) as *const core::ffi::c_void), ((dest_addr) as *const core::ffi::c_void), (((6 as i32)) as u64))) != 0))) || (((!(peer_mld_addr).is_null()) && ((!((qdf_mem_cmp(((peer_mld_addr) as *const core::ffi::c_void), ((dest_addr) as *const core::ffi::c_void), (((6 as i32)) as u64))) != 0)))))) {
            __qdf_trace_noop((((31 as i32)) as u32), ((b"dest address%pMbss peer address%pMmld addr%pM\0".as_ptr()) as *const u8), dest_addr, (((&raw mut (*(bss_peer)).macaddr)) as *mut u8), peer_mld_addr);
            mlo_link_agnostic = ((1 as i32)) != 0;
        }
        wlan_objmgr_peer_release_ref(bss_peer, (((67 as i32)) as u32));
        return mlo_link_agnostic;
    } else {
        if ((wlan_vdev_mlme_get_opmode(vdev)) == ((((1 as i32)) as u32))) {
            peer = wlan_objmgr_get_peer_by_mac(wlan_pdev_get_psoc(pdev), dest_addr, (((67 as i32)) as u32));
            if (!(!(peer).is_null())) {
                return mlo_link_agnostic;
            }
            peer_mld_addr = wlan_peer_mlme_get_mldaddr(peer);
            if ((!(peer_mld_addr).is_null()) && ((!(qdf_is_macaddr_zero(((((peer_mld_addr) as *mut qdf_mac_addr)) as *const qdf_mac_addr)))))) {
                mlo_link_agnostic = ((1 as i32)) != 0;
            }
            wlan_objmgr_peer_release_ref(peer, (((67 as i32)) as u32));
            return mlo_link_agnostic;
        }
    }
    return mlo_link_agnostic;
}

// source line 2820
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_drop_mgmt_frame_on_link_removal(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    if (((!(!(vdev).is_null()))) || ((!(mlo_is_mld_sta(vdev))))) {
        return ((0 as i32)) != 0;
    }
    return wlan_get_vdev_link_removed_flag(vdev);
}

// source line 2834
unsafe extern "C" fn mlme_init_sta_cfg(mut psoc: *mut wlan_objmgr_psoc, mut sta: *mut wlan_mlme_sta_cfg) {
    (*(sta)).sta_keep_alive_period = (*(cfg_psoc_get_values(psoc))).__CFG_INFRA_STA_KEEP_ALIVE_PERIOD_internal;
    (*(sta)).bss_max_idle_period = (*(cfg_psoc_get_values(psoc))).__CFG_STA_BSS_MAX_IDLE_PERIOD_internal;
    (*(sta)).tgt_gtx_usr_cfg = (*(cfg_psoc_get_values(psoc))).__CFG_TGT_GTX_USR_CFG_internal;
    (*(sta)).pmkid_modes = (*(cfg_psoc_get_values(psoc))).__CFG_PMKID_MODES_internal;
    (*(sta)).ignore_peer_erp_info = (*(cfg_psoc_get_values(psoc))).__CFG_IGNORE_PEER_ERP_INFO_internal;
    (*(sta)).sta_prefer_80mhz_over_160mhz = (((*(cfg_psoc_get_values(psoc))).__CFG_STA_PREFER_80MHZ_OVER_160MHZ_internal) as u8);
    (*(sta)).enable_5g_ebt = (*(cfg_psoc_get_values(psoc))).__CFG_PPS_ENABLE_5G_EBT_internal;
    (*(sta)).deauth_before_connection = (*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_DEAUTH_BEFORE_CONNECTION_internal;
    (*(sta)).dot11p_mode = (*(cfg_psoc_get_values(psoc))).__CFG_DOT11P_MODE_internal;
    (*(sta)).enable_go_cts2self_for_sta = (*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_GO_CTS2SELF_FOR_STA_internal;
    (*(sta)).qcn_ie_support = (*(cfg_psoc_get_values(psoc))).__CFG_QCN_IE_SUPPORT_internal;
    (*(sta)).fils_max_chan_guard_time = (((*(cfg_psoc_get_values(psoc))).__CFG_FILS_MAX_CHAN_GUARD_TIME_internal) as u8);
    (*(sta)).deauth_retry_cnt = (((*(cfg_psoc_get_values(psoc))).__CFG_DEAUTH_RETRY_CNT_internal) as u8);
    (*(sta)).single_tid = (*(cfg_psoc_get_values(psoc))).__CFG_SINGLE_TID_RC_internal;
    (*(sta)).sta_miracast_mcc_rest_time = (*(cfg_psoc_get_values(psoc))).__CFG_STA_MCAST_MCC_REST_TIME_internal;
    (*(sta)).wait_cnf_timeout = (((1000 as i32)) as u32);
    (*(sta)).current_rssi = (0 as u8);
    (*(sta)).allow_tpc_from_ap = (*(cfg_psoc_get_values(psoc))).__CFG_TX_POWER_CTRL_internal;
    (*(sta)).sta_keepalive_method = (((*(cfg_psoc_get_values(psoc))).__CFG_STA_KEEPALIVE_METHOD_internal) as u32);
    (*(sta)).max_li_modulated_dtim_time_ms = (((*(cfg_psoc_get_values(psoc))).__CFG_MAX_LI_MODULATED_DTIM_MS_internal) as u16);
    mlme_init_sta_mlo_cfg(psoc, sta);
    wlan_mlme_set_epcs_capability(psoc, wlan_mlme_get_epcs_capability(psoc));
    wlan_mlme_set_usr_disable_sta_eht(psoc, ((0 as i32)) != 0);
    wlan_mlme_set_eht_disable_punct_in_us_lpi(psoc, ((0 as i32)) != 0);
}

// source line 2884
unsafe extern "C" fn mlme_init_stats_cfg(mut psoc: *mut wlan_objmgr_psoc, mut stats: *mut wlan_mlme_stats_cfg) {
    (*(stats)).stats_periodic_display_time = (*(cfg_psoc_get_values(psoc))).__CFG_PERIODIC_STATS_DISPLAY_TIME_internal;
    (*(stats)).stats_link_speed_rssi_high = (*(cfg_psoc_get_values(psoc))).__CFG_LINK_SPEED_RSSI_HIGH_internal;
    (*(stats)).stats_link_speed_rssi_med = (*(cfg_psoc_get_values(psoc))).__CFG_LINK_SPEED_RSSI_MID_internal;
    (*(stats)).stats_link_speed_rssi_low = (*(cfg_psoc_get_values(psoc))).__CFG_LINK_SPEED_RSSI_LOW_internal;
    (*(stats)).stats_report_max_link_speed_rssi = (*(cfg_psoc_get_values(psoc))).__CFG_REPORT_MAX_LINK_SPEED_internal;
}

// source line 2909
unsafe extern "C" fn mlme_init_adaptive_11r_cfg(mut psoc: *mut wlan_objmgr_psoc, mut lfr: *mut wlan_mlme_lfr_cfg) {
    (*(lfr)).enable_adaptive_11r = (*(cfg_psoc_get_values(psoc))).__CFG_ADAPTIVE_11R_internal;
}

// source line 2933
unsafe extern "C" fn mlme_init_sae_single_pmk_cfg(mut psoc: *mut wlan_objmgr_psoc, mut lfr: *mut wlan_mlme_lfr_cfg) {
    (*(lfr)).sae_single_pmk_feature_enabled = (*(cfg_psoc_get_values(psoc))).__CFG_SAE_SINGLE_PMK_internal;
}

// source line 2948
unsafe extern "C" fn mlme_init_roam_offload_cfg(mut psoc: *mut wlan_objmgr_psoc, mut lfr: *mut wlan_mlme_lfr_cfg) {
    let mut val: bool = ((0 as i32)) != 0;
    (*(lfr)).lfr3_roaming_offload = (*(cfg_psoc_get_values(psoc))).__CFG_LFR3_ROAMING_OFFLOAD_internal;
    (*(lfr)).lfr3_dual_sta_roaming_enabled = ((*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_DUAL_STA_ROAM_OFFLOAD_internal) != 0;
    (*(lfr)).lfr3_support_single_mac_dual_sta_roaming = (*(cfg_psoc_get_values(psoc))).__CFG_SUPPORT_SINGLE_MAC_DUAL_STA_ROAM_internal;
    (*(lfr)).enable_self_bss_roam = (*(cfg_psoc_get_values(psoc))).__CFG_LFR3_ENABLE_SELF_BSS_ROAM_internal;
    (*(lfr)).enable_roam_reason_vsie = (*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_ROAM_REASON_VSIE_internal;
    (*(lfr)).enable_disconnect_roam_offload = (*(cfg_psoc_get_values(psoc))).__CFG_LFR_ENABLE_DISCONNECT_ROAM_internal;
    (*(lfr)).enable_idle_roam = (*(cfg_psoc_get_values(psoc))).__CFG_LFR_ENABLE_IDLE_ROAM_internal;
    (*(lfr)).idle_roam_rssi_delta = (*(cfg_psoc_get_values(psoc))).__CFG_LFR_IDLE_ROAM_RSSI_DELTA_internal;
    (*(lfr)).roam_info_stats_num = (*(cfg_psoc_get_values(psoc))).__CFG_LFR3_ROAM_INFO_STATS_NUM_internal;
    ucfg_mlme_get_connection_roaming_ini_present(psoc, (((&raw mut (val))) as *mut bool));
    if val {
        (*(lfr)).idle_roam_inactive_time = (((*(cfg_psoc_get_values(psoc))).__CFG_ROAM_IDLE_INACTIVE_TIME_internal).wrapping_mul((((1000 as i32)) as u32)));
    } else {
        (*(lfr)).idle_roam_inactive_time = (*(cfg_psoc_get_values(psoc))).__CFG_LFR_IDLE_ROAM_INACTIVE_TIME_internal;
    }
    (*(lfr)).idle_data_packet_count = (*(cfg_psoc_get_values(psoc))).__CFG_LFR_IDLE_ROAM_PACKET_COUNT_internal;
    (*(lfr)).idle_roam_min_rssi = (*(cfg_psoc_get_values(psoc))).__CFG_LFR_IDLE_ROAM_MIN_RSSI_internal;
    (*(lfr)).roam_trigger_bitmap = (*(cfg_psoc_get_values(psoc))).__CFG_ROAM_TRIGGER_BITMAP_internal;
    ((*(lfr)).vendor_btm_param).user_roam_reason = (((2 as i32)) as u32);
    (*(lfr)).idle_roam_band = (*(cfg_psoc_get_values(psoc))).__CFG_LFR_IDLE_ROAM_BAND_internal;
    (*(lfr)).sta_roam_disable = (*(cfg_psoc_get_values(psoc))).__CFG_STA_DISABLE_ROAM_internal;
    mlme_init_sae_single_pmk_cfg(psoc, lfr);
    qdf_mem_zero((((((&raw mut (*(lfr)).roam_rt_stats)) as *mut wlan_cm_roam_rt_stats)) as *mut core::ffi::c_void), (((2u64)) as u32));
}

// source line 2994
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_defer_pmk_set_in_roaming(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut set_pmk_pending: bool) {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    if (((((set_pmk_pending) as i32)) != 0) && ((!(((mlme_get_roam_state(psoc, vdev_id)) == ((((5 as i32)) as u32))))))) {
        return;
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((67 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: get vdev failed\0".as_ptr()) as *const u8), ((b"wlan_mlme_defer_pmk_set_in_roaming\0".as_ptr()) as *const u8));
        return;
    }
    mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        wlan_objmgr_vdev_release_ref(vdev, (((67 as i32)) as u32));
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"wlan_mlme_defer_pmk_set_in_roaming\0".as_ptr()) as *const u8));
        return;
    }
    ((*(mlme_priv)).mlme_roam).set_pmk_pending = set_pmk_pending;
    wlan_objmgr_vdev_release_ref(vdev, (((67 as i32)) as u32));
}

// source line 3024
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_is_pmk_set_deferred(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> bool {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    let mut set_pmk_pending: bool = false;
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((67 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: get vdev failed\0".as_ptr()) as *const u8), ((b"wlan_mlme_is_pmk_set_deferred\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        wlan_objmgr_vdev_release_ref(vdev, (((67 as i32)) as u32));
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"wlan_mlme_is_pmk_set_deferred\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    set_pmk_pending = ((*(mlme_priv)).mlme_roam).set_pmk_pending;
    wlan_objmgr_vdev_release_ref(vdev, (((67 as i32)) as u32));
    return set_pmk_pending;
}

// source line 3061
unsafe extern "C" fn mlme_init_ese_cfg(mut psoc: *mut wlan_objmgr_psoc, mut lfr: *mut wlan_mlme_lfr_cfg) {
    (*(lfr)).ese_enabled = (*(cfg_psoc_get_values(psoc))).__CFG_LFR_ESE_FEATURE_ENABLED_internal;
}

// source line 3074
unsafe extern "C" fn mlme_init_subnet_detection(mut psoc: *mut wlan_objmgr_psoc, mut lfr: *mut wlan_mlme_lfr_cfg) {
    (*(lfr)).enable_lfr_subnet_detection = (*(cfg_psoc_get_values(psoc))).__CFG_LFR3_ENABLE_SUBNET_DETECTION_internal;
}

// source line 3088
unsafe extern "C" fn mlme_init_bss_load_trigger_params(mut psoc: *mut wlan_objmgr_psoc, mut bss_load_trig: *mut bss_load_trigger) {
    let mut val: bool = ((0 as i32)) != 0;
    (*(bss_load_trig)).enabled = (*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_BSS_LOAD_TRIGGERED_ROAM_internal;
    (*(bss_load_trig)).threshold = (*(cfg_psoc_get_values(psoc))).__CFG_BSS_LOAD_THRESHOLD_internal;
    (*(bss_load_trig)).bss_load_alpha = (*(cfg_psoc_get_values(psoc))).__CFG_BSS_LOAD_ALPHA_internal;
    ucfg_mlme_get_connection_roaming_ini_present(psoc, (((&raw mut (val))) as *mut bool));
    if val {
        (*(bss_load_trig)).sample_time = (((*(cfg_psoc_get_values(psoc))).__CFG_ROAM_CU_MONITOR_TIME_internal).wrapping_mul((((1000 as i32)) as u32)));
    } else {
        (*(bss_load_trig)).sample_time = (*(cfg_psoc_get_values(psoc))).__CFG_BSS_LOAD_SAMPLE_TIME_internal;
    }
    (*(bss_load_trig)).rssi_threshold_6ghz = (((*(cfg_psoc_get_values(psoc))).__CFG_BSS_LOAD_TRIG_6G_RSSI_THRES_internal) as u32);
    (*(bss_load_trig)).rssi_threshold_5ghz = (*(cfg_psoc_get_values(psoc))).__CFG_BSS_LOAD_TRIG_5G_RSSI_THRES_internal;
    (*(bss_load_trig)).rssi_threshold_24ghz = (*(cfg_psoc_get_values(psoc))).__CFG_BSS_LOAD_TRIG_2G_RSSI_THRES_internal;
}

// source line 3114
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_reinit_control_config_lfr_params(mut psoc: *mut wlan_objmgr_psoc, mut lfr: *mut wlan_mlme_lfr_cfg) {
    (*(lfr)).roaming_dfs_channel = (*(cfg_psoc_get_values(psoc))).__CFG_LFR_ROAMING_DFS_CHANNEL_internal;
    (*(lfr)).wes_mode_enabled = (*(cfg_psoc_get_values(psoc))).__CFG_LFR_ENABLE_WES_MODE_internal;
}

// source line 3142
unsafe extern "C" fn mlme_init_bmiss_timeout(mut psoc: *mut wlan_objmgr_psoc, mut lfr: *mut wlan_mlme_lfr_cfg) {
    (*(lfr)).beaconloss_timeout_onwakeup = (((*(cfg_psoc_get_values(psoc))).__CFG_LFR_BEACONLOSS_TIMEOUT_ON_WAKEUP_internal) as u8);
    (*(lfr)).beaconloss_timeout_onsleep = (((*(cfg_psoc_get_values(psoc))).__CFG_LFR_BEACONLOSS_TIMEOUT_ON_SLEEP_internal) as u8);
}

// source line 3152
unsafe extern "C" fn mlme_init_lfr_cfg(mut psoc: *mut wlan_objmgr_psoc, mut lfr: *mut wlan_mlme_lfr_cfg) {
    let mut neighbor_scan_chan_list_num: u64 = (0 as u64);
    let mut val: bool = ((0 as i32)) != 0;
    (*(lfr)).mawc_roam_enabled = (*(cfg_psoc_get_values(psoc))).__CFG_LFR_MAWC_ROAM_ENABLED_internal;
    (*(lfr)).enable_fast_roam_in_concurrency = (*(cfg_psoc_get_values(psoc))).__CFG_LFR_ENABLE_FAST_ROAM_IN_CONCURRENCY_internal;
    (*(lfr)).early_stop_scan_enable = (*(cfg_psoc_get_values(psoc))).__CFG_LFR_EARLY_STOP_SCAN_ENABLE_internal;
    (*(lfr)).enable_5g_band_pref = (*(cfg_psoc_get_values(psoc))).__CFG_LFR_ENABLE_5G_BAND_PREF_internal;
    (*(lfr)).lfr_enabled = (*(cfg_psoc_get_values(psoc))).__CFG_LFR_FEATURE_ENABLED_internal;
    (*(lfr)).mawc_enabled = (*(cfg_psoc_get_values(psoc))).__CFG_LFR_MAWC_FEATURE_ENABLED_internal;
    (*(lfr)).fast_transition_enabled = (*(cfg_psoc_get_values(psoc))).__CFG_LFR_FAST_TRANSITION_ENABLED_internal;
    (*(lfr)).wes_mode_enabled = (*(cfg_psoc_get_values(psoc))).__CFG_LFR_ENABLE_WES_MODE_internal;
    (*(lfr)).mawc_roam_traffic_threshold = (*(cfg_psoc_get_values(psoc))).__CFG_LFR_MAWC_ROAM_TRAFFIC_THRESHOLD_internal;
    (*(lfr)).mawc_roam_ap_rssi_threshold = (((*(cfg_psoc_get_values(psoc))).__CFG_LFR_MAWC_ROAM_AP_RSSI_THRESHOLD_internal) as u32);
    (*(lfr)).mawc_roam_rssi_high_adjust = (((*(cfg_psoc_get_values(psoc))).__CFG_LFR_MAWC_ROAM_RSSI_HIGH_ADJUST_internal) as u8);
    (*(lfr)).mawc_roam_rssi_low_adjust = (((*(cfg_psoc_get_values(psoc))).__CFG_LFR_MAWC_ROAM_RSSI_LOW_ADJUST_internal) as u8);
    (*(lfr)).roam_rssi_abs_threshold = (((*(cfg_psoc_get_values(psoc))).__CFG_LFR_ROAM_RSSI_ABS_THRESHOLD_internal) as u32);
    (*(lfr)).rssi_threshold_offset_5g = (((*(cfg_psoc_get_values(psoc))).__CFG_LFR_5G_RSSI_THRESHOLD_OFFSET_internal) as u8);
    (*(lfr)).early_stop_scan_min_threshold = (((*(cfg_psoc_get_values(psoc))).__CFG_LFR_EARLY_STOP_SCAN_MIN_THRESHOLD_internal) as i8);
    (*(lfr)).early_stop_scan_max_threshold = (((*(cfg_psoc_get_values(psoc))).__CFG_LFR_EARLY_STOP_SCAN_MAX_THRESHOLD_internal) as i8);
    (*(lfr)).roam_dense_traffic_threshold = (*(cfg_psoc_get_values(psoc))).__CFG_LFR_ROAM_DENSE_TRAFFIC_THRESHOLD_internal;
    (*(lfr)).roam_dense_rssi_thre_offset = (*(cfg_psoc_get_values(psoc))).__CFG_LFR_ROAM_DENSE_RSSI_THRE_OFFSET_internal;
    (*(lfr)).roam_dense_min_aps = (*(cfg_psoc_get_values(psoc))).__CFG_LFR_ROAM_DENSE_MIN_APS_internal;
    (*(lfr)).roam_bg_scan_bad_rssi_threshold = (((*(cfg_psoc_get_values(psoc))).__CFG_LFR_ROAM_BG_SCAN_BAD_RSSI_THRESHOLD_internal) as u32);
    (*(lfr)).roam_bg_scan_client_bitmap = (*(cfg_psoc_get_values(psoc))).__CFG_LFR_ROAM_BG_SCAN_CLIENT_BITMAP_internal;
    (*(lfr)).roam_bg_scan_bad_rssi_offset_2g = (*(cfg_psoc_get_values(psoc))).__CFG_LFR_ROAM_BG_SCAN_BAD_RSSI_OFFSET_2G_internal;
    (*(lfr)).roam_data_rssi_threshold_triggers = (*(cfg_psoc_get_values(psoc))).__CFG_ROAM_DATA_RSSI_THRESHOLD_TRIGGERS_internal;
    (*(lfr)).roam_data_rssi_threshold = (*(cfg_psoc_get_values(psoc))).__CFG_ROAM_DATA_RSSI_THRESHOLD_internal;
    (*(lfr)).rx_data_inactivity_time = (*(cfg_psoc_get_values(psoc))).__CFG_RX_DATA_INACTIVITY_TIME_internal;
    (*(lfr)).adaptive_roamscan_dwell_mode = (*(cfg_psoc_get_values(psoc))).__CFG_LFR_ADAPTIVE_ROAMSCAN_DWELL_MODE_internal;
    (*(lfr)).per_roam_enable = (*(cfg_psoc_get_values(psoc))).__CFG_LFR_PER_ROAM_ENABLE_internal;
    (*(lfr)).per_roam_config_high_rate_th = (*(cfg_psoc_get_values(psoc))).__CFG_LFR_PER_ROAM_CONFIG_HIGH_RATE_TH_internal;
    (*(lfr)).per_roam_config_low_rate_th = (*(cfg_psoc_get_values(psoc))).__CFG_LFR_PER_ROAM_CONFIG_LOW_RATE_TH_internal;
    (*(lfr)).per_roam_config_rate_th_percent = (*(cfg_psoc_get_values(psoc))).__CFG_LFR_PER_ROAM_CONFIG_RATE_TH_PERCENT_internal;
    (*(lfr)).per_roam_rest_time = (*(cfg_psoc_get_values(psoc))).__CFG_LFR_PER_ROAM_REST_TIME_internal;
    (*(lfr)).per_roam_monitor_time = (*(cfg_psoc_get_values(psoc))).__CFG_LFR_PER_ROAM_MONITOR_TIME_internal;
    (*(lfr)).per_roam_min_candidate_rssi = (*(cfg_psoc_get_values(psoc))).__CFG_LFR_PER_ROAM_MIN_CANDIDATE_RSSI_internal;
    (*(lfr)).lfr3_disallow_duration = (*(cfg_psoc_get_values(psoc))).__CFG_LFR3_ROAM_DISALLOW_DURATION_internal;
    (*(lfr)).lfr3_rssi_channel_penalization = (*(cfg_psoc_get_values(psoc))).__CFG_LFR3_ROAM_RSSI_CHANNEL_PENALIZATION_internal;
    (*(lfr)).lfr3_num_disallowed_aps = (*(cfg_psoc_get_values(psoc))).__CFG_LFR3_ROAM_NUM_DISALLOWED_APS_internal;
    if (*(lfr)).enable_5g_band_pref {
        (*(lfr)).rssi_boost_threshold_5g = (((*(cfg_psoc_get_values(psoc))).__CFG_LFR_5G_RSSI_BOOST_THRESHOLD_internal) as u32);
        (*(lfr)).rssi_boost_factor_5g = (*(cfg_psoc_get_values(psoc))).__CFG_LFR_5G_RSSI_BOOST_FACTOR_internal;
        (*(lfr)).max_rssi_boost_5g = (*(cfg_psoc_get_values(psoc))).__CFG_LFR_5G_MAX_RSSI_BOOST_internal;
        (*(lfr)).rssi_penalize_threshold_5g = (((*(cfg_psoc_get_values(psoc))).__CFG_LFR_5G_RSSI_PENALIZE_THRESHOLD_internal) as u32);
        (*(lfr)).rssi_penalize_factor_5g = (*(cfg_psoc_get_values(psoc))).__CFG_LFR_5G_RSSI_PENALIZE_FACTOR_internal;
        (*(lfr)).max_rssi_penalize_5g = (*(cfg_psoc_get_values(psoc))).__CFG_LFR_5G_MAX_RSSI_PENALIZE_internal;
    }
    (*(lfr)).max_num_pre_auth = (((64 as i32)) as u32);
    (*(lfr)).roam_preauth_no_ack_timeout = (((*(cfg_psoc_get_values(psoc))).__CFG_LFR3_ROAM_PREAUTH_NO_ACK_TIMEOUT_internal) as u32);
    (*(lfr)).roam_preauth_retry_count = (((*(cfg_psoc_get_values(psoc))).__CFG_LFR3_ROAM_PREAUTH_RETRY_COUNT_internal) as u32);
    (*(lfr)).roam_rssi_diff = (((*(cfg_psoc_get_values(psoc))).__CFG_LFR_ROAM_RSSI_DIFF_internal) as u8);
    (*(lfr)).roam_rssi_diff_6ghz = (((*(cfg_psoc_get_values(psoc))).__CFG_LFR_ROAM_RSSI_DIFF_6GHZ_internal) as u8);
    (*(lfr)).roam_rssi_delta_6ghz_to_non_6ghz = (((*(cfg_psoc_get_values(psoc))).__CFG_LFR_ROAM_RSSI_DELTA_6GHZ_TO_NON_6GHZ_internal) as u8);
    (*(lfr)).bg_rssi_threshold = (((*(cfg_psoc_get_values(psoc))).__CFG_LFR_ROAM_BG_RSSI_TH_internal) as u8);
    (*(lfr)).roam_scan_offload_enabled = (*(cfg_psoc_get_values(psoc))).__CFG_LFR_ROAM_SCAN_OFFLOAD_ENABLED_internal;
    (*(lfr)).neighbor_scan_timer_period = (*(cfg_psoc_get_values(psoc))).__CFG_LFR_NEIGHBOR_SCAN_TIMER_PERIOD_internal;
    (*(lfr)).neighbor_scan_min_timer_period = (*(cfg_psoc_get_values(psoc))).__CFG_LFR_NEIGHBOR_SCAN_MIN_TIMER_PERIOD_internal;
    (*(lfr)).neighbor_lookup_rssi_threshold = (({ let mut __x: i32 = (*(cfg_psoc_get_values(psoc))).__CFG_LFR_NEIGHBOR_LOOKUP_RSSI_THRESHOLD_internal;
(if ((__x) < ((0 as i32))) { (__x).wrapping_neg() } else { __x }) }) as u32);
    (*(lfr)).roam_aggre_threshold = (({ let mut __x: i32 = (*(cfg_psoc_get_values(psoc))).__CFG_LFR_AGGRESSIVE_NEIGHBOR_LOOKUP_RSSI_THRESHOLD_internal;
(if ((__x) < ((0 as i32))) { (__x).wrapping_neg() } else { __x }) }) as u8);
    (*(lfr)).opportunistic_scan_threshold_diff = (*(cfg_psoc_get_values(psoc))).__CFG_LFR_OPPORTUNISTIC_SCAN_THRESHOLD_DIFF_internal;
    (*(lfr)).roam_rescan_rssi_diff = (*(cfg_psoc_get_values(psoc))).__CFG_LFR_ROAM_RESCAN_RSSI_DIFF_internal;
    (*(lfr)).roam_aggre_scan_step_rssi = (*(cfg_psoc_get_values(psoc))).__CFG_ROAM_AGGRESSIVE_SCAN_STEP_RSSI_internal;
    (*(lfr)).neighbor_scan_min_chan_time = (((*(cfg_psoc_get_values(psoc))).__CFG_LFR_NEIGHBOR_SCAN_MIN_CHAN_TIME_internal) as u16);
    (*(lfr)).neighbor_scan_max_chan_time = (((*(cfg_psoc_get_values(psoc))).__CFG_LFR_NEIGHBOR_SCAN_MAX_CHAN_TIME_internal) as u16);
    (*(lfr)).passive_max_channel_time = (*(cfg_psoc_get_values(psoc))).__CFG_ROAM_PASSIVE_MAX_CHANNEL_TIME_internal;
    (*(lfr)).neighbor_scan_results_refresh_period = (*(cfg_psoc_get_values(psoc))).__CFG_LFR_NEIGHBOR_SCAN_RESULTS_REFRESH_PERIOD_internal;
    ucfg_mlme_get_connection_roaming_ini_present(psoc, (((&raw mut (val))) as *mut bool));
    if val {
        (*(lfr)).empty_scan_refresh_period = (((*(cfg_psoc_get_values(psoc))).__CFG_ROAM_SCAN_FIRST_TIMER_internal).wrapping_mul((((1000 as i32)) as u32)));
    } else {
        (*(lfr)).empty_scan_refresh_period = (*(cfg_psoc_get_values(psoc))).__CFG_LFR_EMPTY_SCAN_REFRESH_PERIOD_internal;
    }
    (*(lfr)).roam_bmiss_first_bcnt = (((*(cfg_psoc_get_values(psoc))).__CFG_LFR_ROAM_BMISS_FIRST_BCNT_internal) as u8);
    (*(lfr)).roam_bmiss_final_bcnt = (((*(cfg_psoc_get_values(psoc))).__CFG_LFR_ROAM_BMISS_FINAL_BCNT_internal) as u8);
    (*(lfr)).roaming_dfs_channel = (*(cfg_psoc_get_values(psoc))).__CFG_LFR_ROAMING_DFS_CHANNEL_internal;
    (*(lfr)).roam_scan_hi_rssi_maxcount = (*(cfg_psoc_get_values(psoc))).__CFG_LFR_ROAM_SCAN_HI_RSSI_MAXCOUNT_internal;
    (*(lfr)).roam_scan_hi_rssi_delta = (*(cfg_psoc_get_values(psoc))).__CFG_LFR_ROAM_SCAN_HI_RSSI_DELTA_internal;
    (*(lfr)).roam_scan_hi_rssi_delay = (*(cfg_psoc_get_values(psoc))).__CFG_LFR_ROAM_SCAN_HI_RSSI_DELAY_internal;
    (*(lfr)).roam_scan_hi_rssi_ub = (((*(cfg_psoc_get_values(psoc))).__CFG_LFR_ROAM_SCAN_HI_RSSI_UB_internal) as u32);
    (*(lfr)).roam_prefer_5ghz = (*(cfg_psoc_get_values(psoc))).__CFG_LFR_ROAM_PREFER_5GHZ_internal;
    (*(lfr)).roam_intra_band = (*(cfg_psoc_get_values(psoc))).__CFG_LFR_ROAM_INTRA_BAND_internal;
    (*(lfr)).roam_scan_home_away_time = (((*(cfg_psoc_get_values(psoc))).__CFG_LFR_ROAM_SCAN_HOME_AWAY_TIME_internal) as u16);
    (*(lfr)).roam_scan_n_probes = (*(cfg_psoc_get_values(psoc))).__CFG_LFR_ROAM_SCAN_N_PROBES_internal;
    (*(lfr)).delay_before_vdev_stop = (((*(cfg_psoc_get_values(psoc))).__CFG_LFR_DELAY_BEFORE_VDEV_STOP_internal) as u8);
    qdf_uint8_array_parse((((&raw mut (*(cfg_psoc_get_values(psoc))).__CFG_LFR_NEIGHBOR_SCAN_CHANNEL_LIST_internal)) as *const u8), (((&raw mut (*(lfr)).neighbor_scan_channel_list)) as *mut u8), (((100 as i32)) as u64), (((&raw mut (neighbor_scan_chan_list_num))) as *mut u64));
    (*(lfr)).neighbor_scan_channel_list_num = ((neighbor_scan_chan_list_num) as u8);
    (*(lfr)).ho_delay_for_rx = (((*(cfg_psoc_get_values(psoc))).__CFG_LFR3_ROAM_HO_DELAY_FOR_RX_internal) as u8);
    (*(lfr)).min_delay_btw_roam_scans = (((*(cfg_psoc_get_values(psoc))).__CFG_LFR_MIN_DELAY_BTW_ROAM_SCAN_internal) as u8);
    (*(lfr)).roam_trigger_reason_bitmask = (*(cfg_psoc_get_values(psoc))).__CFG_LFR_ROAM_SCAN_TRIGGER_REASON_BITMASK_internal;
    (*(lfr)).enable_ftopen = (*(cfg_psoc_get_values(psoc))).__CFG_LFR_ROAM_FT_OPEN_ENABLE_internal;
    (*(lfr)).roam_force_rssi_trigger = (*(cfg_psoc_get_values(psoc))).__CFG_LFR_ROAM_FORCE_RSSI_TRIGGER_internal;
    (*(lfr)).roaming_scan_policy = (*(cfg_psoc_get_values(psoc))).__CFG_ROAM_SCAN_SCAN_POLICY_internal;
    if val {
        (*(lfr)).roam_scan_inactivity_time = (((*(cfg_psoc_get_values(psoc))).__CFG_ROAM_SCAN_INACTIVE_TIMER_internal).wrapping_mul((((1000 as i32)) as u32)));
    } else {
        (*(lfr)).roam_scan_inactivity_time = (*(cfg_psoc_get_values(psoc))).__CFG_ROAM_SCAN_INACTIVITY_TIME_internal;
    }
    (*(lfr)).roam_inactive_data_packet_count = (*(cfg_psoc_get_values(psoc))).__CFG_ROAM_INACTIVE_COUNT_internal;
    (*(lfr)).fw_akm_bitmap = (0 as u32);
    (*(lfr)).enable_ft_im_roaming = (*(cfg_psoc_get_values(psoc))).__CFG_FT_IM_ROAMING_internal;
    (*(lfr)).enable_ft_over_ds = false;
    mlme_init_roam_offload_cfg(psoc, lfr);
    mlme_init_ese_cfg(psoc, lfr);
    mlme_init_bss_load_trigger_params(psoc, (((&raw mut (*(lfr)).bss_load_trig)) as *mut bss_load_trigger));
    mlme_init_adaptive_11r_cfg(psoc, lfr);
    mlme_init_subnet_detection(psoc, lfr);
    ((*(lfr)).rso_user_config).cat_rssi_offset = (((30 as i32)) as u8);
    mlme_init_bmiss_timeout(psoc, lfr);
    (*(lfr)).hs20_btm_offload_disable = (*(cfg_psoc_get_values(psoc))).__CFG_HS_20_BTM_OFFLOAD_DISABLE_internal;
}

// source line 3354
unsafe extern "C" fn mlme_init_power_cfg(mut psoc: *mut wlan_objmgr_psoc, mut power: *mut wlan_mlme_power) {
    (*(power)).tx_power_2g = (((*(cfg_psoc_get_values(psoc))).__CFG_SET_TXPOWER_LIMIT2G_internal) as u8);
    (*(power)).tx_power_5g = (((*(cfg_psoc_get_values(psoc))).__CFG_SET_TXPOWER_LIMIT5G_internal) as u8);
    ((*(power)).max_tx_power_24_chan).max_len = (((128 as i32)) as u64);
    qdf_uint8_array_parse(((b"1, 14, 20\0".as_ptr()) as *const u8), (((&raw mut ((*(power)).max_tx_power_24_chan).data)) as *mut u8), (128u64), (((&raw mut ((*(power)).max_tx_power_24_chan).len)) as *mut u64));
    ((*(power)).max_tx_power_5_chan).max_len = (((256 as i32)) as u64);
    qdf_uint8_array_parse(((b"36, 126, 20\0".as_ptr()) as *const u8), (((&raw mut ((*(power)).max_tx_power_5_chan).data)) as *mut u8), (256u64), (((&raw mut ((*(power)).max_tx_power_5_chan).len)) as *mut u64));
    ((*(power)).power_usage).max_len = (((4 as i32)) as u64);
    ((*(power)).power_usage).len = (((4 as i32)) as u64);
    qdf_mem_copy((((((&raw mut ((*(power)).power_usage).data)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(cfg_psoc_get_values(psoc))).__CFG_POWER_USAGE_internal)) as *const u8)) as *const core::ffi::c_void), ((((*(power)).power_usage).len) as u32));
    (*(power)).current_tx_power_level = (((27 as i32)) as u8);
    (*(power)).local_power_constraint = (0 as u8);
    (*(power)).skip_tpe = (*(cfg_psoc_get_values(psoc))).__CFG_SKIP_TPE_CONSIDERATION_internal;
}

// source line 3383
unsafe extern "C" fn mlme_init_roam_scoring_cfg(mut psoc: *mut wlan_objmgr_psoc, mut scoring_cfg: *mut wlan_mlme_roam_scoring_cfg) {
    let mut val: bool = ((0 as i32)) != 0;
    (*(scoring_cfg)).enable_scoring_for_roam = (*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_SCORING_FOR_ROAM_internal;
    (*(scoring_cfg)).roam_trigger_bitmap = (*(cfg_psoc_get_values(psoc))).__CFG_ROAM_SCORE_DELTA_TRIGGER_BITMAP_internal;
    (*(scoring_cfg)).roam_score_delta = (*(cfg_psoc_get_values(psoc))).__CFG_ROAM_SCORE_DELTA_internal;
    (*(scoring_cfg)).apsd_enabled = ((0 as i32)) != 0;
    ucfg_mlme_get_connection_roaming_ini_present(psoc, (((&raw mut (val))) as *mut bool));
    if val {
        (*(scoring_cfg)).min_roam_score_delta = (((*(cfg_psoc_get_values(psoc))).__CFG_ROAM_COMMON_MIN_ROAM_DELTA_internal).wrapping_mul((((100 as i32)) as u32)));
    } else {
        (*(scoring_cfg)).min_roam_score_delta = (*(cfg_psoc_get_values(psoc))).__CFG_CAND_MIN_ROAM_SCORE_DELTA_internal;
    }
    (*(scoring_cfg)).aggre_min_roam_score_delta = (*(cfg_psoc_get_values(psoc))).__CFG_ROAM_COMMON_AGGRESIVE_MIN_ROAM_DELTA_internal;
    (*(scoring_cfg)).roam_aggre_score_delta = (*(cfg_psoc_get_values(psoc))).__CFG_AGGRESSIVE_ROAM_SCORE_DELTA_internal;
}

// source line 3410
unsafe extern "C" fn mlme_init_oce_cfg(mut psoc: *mut wlan_objmgr_psoc, mut oce: *mut wlan_mlme_oce) {
    let mut val: u8 = 0 as u8;
    let mut rssi_assoc_reject_enabled: bool = false;
    let mut probe_req_rate_enabled: bool = false;
    let mut probe_resp_rate_enabled: bool = false;
    let mut beacon_rate_enabled: bool = false;
    let mut probe_req_deferral_enabled: bool = false;
    let mut fils_discovery_sap_enabled: bool = false;
    let mut esp_for_roam_enabled: bool = false;
    (*(oce)).enable_bcast_probe_rsp = (*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_BCAST_PROBE_RESP_internal;
    (*(oce)).oce_sta_enabled = (*(cfg_psoc_get_values(psoc))).__CFG_OCE_ENABLE_STA_internal;
    (*(oce)).oce_sap_enabled = (*(cfg_psoc_get_values(psoc))).__CFG_OCE_ENABLE_SAP_internal;
    (*(oce)).fils_enabled = (*(cfg_psoc_get_values(psoc))).__CFG_IS_FILS_ENABLED_internal;
    rssi_assoc_reject_enabled = (*(cfg_psoc_get_values(psoc))).__CFG_OCE_ENABLE_RSSI_BASED_ASSOC_REJECT_internal;
    probe_req_rate_enabled = (*(cfg_psoc_get_values(psoc))).__CFG_OCE_PROBE_REQ_RATE_internal;
    probe_resp_rate_enabled = (*(cfg_psoc_get_values(psoc))).__CFG_OCE_PROBE_RSP_RATE_internal;
    beacon_rate_enabled = (*(cfg_psoc_get_values(psoc))).__CFG_OCE_BEACON_RATE_internal;
    probe_req_deferral_enabled = (*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_PROBE_REQ_DEFERRAL_internal;
    fils_discovery_sap_enabled = (*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_FILS_DISCOVERY_SAP_internal;
    esp_for_roam_enabled = (*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_ESP_FEATURE_internal;
    if (((!(rssi_assoc_reject_enabled))) || ((!((*(oce)).enable_bcast_probe_rsp)))) {
        (*(oce)).oce_sta_enabled = ((0 as i32)) != 0;
    }
    val = ((((((((((((((((probe_req_rate_enabled) as i32)).wrapping_add(((((probe_resp_rate_enabled) as i32)).wrapping_mul((2 as i32)))))).wrapping_add(((((beacon_rate_enabled) as i32)).wrapping_mul((4 as i32)))))).wrapping_add(((((probe_req_deferral_enabled) as i32)).wrapping_mul((8 as i32)))))).wrapping_add(((((fils_discovery_sap_enabled) as i32)).wrapping_mul((16 as i32)))))).wrapping_add(((((esp_for_roam_enabled) as i32)).wrapping_mul((32 as i32)))))).wrapping_add(((((rssi_assoc_reject_enabled) as i32)).wrapping_mul((64 as i32)))))) as u8);
    (*(oce)).feature_bitmap = val;
}

// source line 3461
unsafe extern "C" fn mlme_init_nss_chains(mut psoc: *mut wlan_objmgr_psoc, mut nss_chains: *mut wlan_mlme_nss_chains) {
    (*((((&raw mut (*(nss_chains)).num_rx_chains)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*(cfg_psoc_get_values(psoc))).__CFG_NUM_RX_CHAINS_2G_internal;
    (*((((&raw mut (*(nss_chains)).num_rx_chains)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (*(cfg_psoc_get_values(psoc))).__CFG_NUM_RX_CHAINS_5G_internal;
    (*((((&raw mut (*(nss_chains)).num_tx_chains)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*(cfg_psoc_get_values(psoc))).__CFG_NUM_TX_CHAINS_2G_internal;
    (*((((&raw mut (*(nss_chains)).num_tx_chains)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (*(cfg_psoc_get_values(psoc))).__CFG_NUM_TX_CHAINS_5G_internal;
    (*((((&raw mut (*(nss_chains)).tx_nss)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*(cfg_psoc_get_values(psoc))).__CFG_TX_NSS_2G_internal;
    (*((((&raw mut (*(nss_chains)).tx_nss)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (*(cfg_psoc_get_values(psoc))).__CFG_TX_NSS_5G_internal;
    (*((((&raw mut (*(nss_chains)).rx_nss)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*(cfg_psoc_get_values(psoc))).__CFG_RX_NSS_2G_internal;
    (*((((&raw mut (*(nss_chains)).rx_nss)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (*(cfg_psoc_get_values(psoc))).__CFG_RX_NSS_5G_internal;
    (*(nss_chains)).num_tx_chains_11b = (*(cfg_psoc_get_values(psoc))).__CFG_NUM_TX_CHAINS_11b_internal;
    (*(nss_chains)).num_tx_chains_11g = (*(cfg_psoc_get_values(psoc))).__CFG_NUM_TX_CHAINS_11g_internal;
    (*(nss_chains)).num_tx_chains_11a = (*(cfg_psoc_get_values(psoc))).__CFG_NUM_TX_CHAINS_11a_internal;
    (*((((&raw mut (*(nss_chains)).disable_rx_mrc)) as *mut bool)).wrapping_offset(((0 as i32)) as isize)) = (*(cfg_psoc_get_values(psoc))).__CFG_DISABLE_RX_MRC_2G_internal;
    (*((((&raw mut (*(nss_chains)).disable_rx_mrc)) as *mut bool)).wrapping_offset(((1 as i32)) as isize)) = (*(cfg_psoc_get_values(psoc))).__CFG_DISABLE_RX_MRC_5G_internal;
    (*((((&raw mut (*(nss_chains)).disable_tx_mrc)) as *mut bool)).wrapping_offset(((0 as i32)) as isize)) = (*(cfg_psoc_get_values(psoc))).__CFG_DISABLE_TX_MRC_2G_internal;
    (*((((&raw mut (*(nss_chains)).disable_tx_mrc)) as *mut bool)).wrapping_offset(((1 as i32)) as isize)) = (*(cfg_psoc_get_values(psoc))).__CFG_DISABLE_TX_MRC_5G_internal;
    (*(nss_chains)).enable_dynamic_nss_chains_cfg = (*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_DYNAMIC_NSS_CHAIN_CONFIG_internal;
    (*(nss_chains)).restart_sap_on_dyn_nss_chains_cfg = (*(cfg_psoc_get_values(psoc))).__CFG_RESTART_SAP_ON_DYNAMIC_NSS_CHAINS_CONFIG_internal;
    (*(nss_chains)).fast_chain_selection = (*(cfg_psoc_get_values(psoc))).__CFG_FAST_CHAIN_SELECTION_CONFIG_internal;
    (*(nss_chains)).better_chain_rssi_threshold = (*(cfg_psoc_get_values(psoc))).__CFG_BETTER_CHAIN_RSSI_THRESHOLD_CONFIG_internal;
}

// source line 3501
unsafe extern "C" fn mlme_init_wep_cfg(mut wep_params: *mut wlan_mlme_wep_cfg) {
    (*(wep_params)).is_privacy_enabled = ((0 as i32)) != 0;
    (*(wep_params)).auth_type = (0 as u8);
    (*(wep_params)).is_shared_key_auth = ((1 as i32)) != 0;
    (*(wep_params)).is_auth_open_system = ((1 as i32)) != 0;
    (*(wep_params)).wep_default_key_id = (0 as u8);
}

// source line 3515
unsafe extern "C" fn mlme_init_wifi_pos_11az_config(mut psoc: *mut wlan_objmgr_psoc, mut wifi_pos_cfg: *mut wlan_mlme_wifi_pos_cfg) {
    let mut rsta_sec_ltf_enabled: bool = (*(cfg_psoc_get_values(psoc))).__CFG_RESPONDER_SECURE_LTF_SUPPORT_internal;
    let mut rsta_11az_ranging_enabled: u32 = (*(cfg_psoc_get_values(psoc))).__CFG_RESPONDER_11AZ_SUPPORT_internal;
    wifi_pos_set_rsta_11az_ranging_cap(rsta_11az_ranging_enabled);
    wifi_pos_set_rsta_sec_ltf_cap(rsta_sec_ltf_enabled);
}

// source line 3533
unsafe extern "C" fn mlme_init_wifi_pos_cfg(mut psoc: *mut wlan_objmgr_psoc, mut wifi_pos_cfg: *mut wlan_mlme_wifi_pos_cfg) {
    (*(wifi_pos_cfg)).fine_time_meas_cap = (*(cfg_psoc_get_values(psoc))).__CFG_FINE_TIME_MEAS_CAPABILITY_internal;
    (*(wifi_pos_cfg)).oem_6g_support_disable = (*(cfg_psoc_get_values(psoc))).__CFG_OEM_SIXG_SUPPORT_DISABLE_internal;
    mlme_init_wifi_pos_11az_config(psoc, wifi_pos_cfg);
}

// source line 3545
unsafe extern "C" fn mlme_init_inactivity_intv(mut psoc: *mut wlan_objmgr_psoc, mut wmm_params: *mut wlan_mlme_wmm_params) {
    ((*(wmm_params)).wmm_tspec_element).inactivity_intv = (*(cfg_psoc_get_values(psoc))).__CFG_QOS_WMM_INACTIVITY_INTERVAL_internal;
}

// source line 3559
unsafe extern "C" fn mlme_init_wmm_in_cfg(mut psoc: *mut wlan_objmgr_psoc, mut wmm_params: *mut wlan_mlme_wmm_params) {
    (*(wmm_params)).qos_enabled = ((0 as i32)) != 0;
    (*(wmm_params)).wme_enabled = ((1 as i32)) != 0;
    (*(wmm_params)).max_sp_length = (0 as u8);
    (*(wmm_params)).wsm_enabled = ((0 as i32)) != 0;
    (*(wmm_params)).edca_profile = (((1 as i32)) as u32);
    ((*(wmm_params)).ac_vo).dir_ac_vo = (((*(cfg_psoc_get_values(psoc))).__CFG_QOS_WMM_DIR_AC_VO_internal) as u8);
    ((*(wmm_params)).ac_vo).nom_msdu_size_ac_vo = (((*(cfg_psoc_get_values(psoc))).__CFG_QOS_WMM_NOM_MSDU_SIZE_AC_VO_internal) as u16);
    ((*(wmm_params)).ac_vo).mean_data_rate_ac_vo = (*(cfg_psoc_get_values(psoc))).__CFG_QOS_WMM_MEAN_DATA_RATE_AC_VO_internal;
    ((*(wmm_params)).ac_vo).min_phy_rate_ac_vo = (*(cfg_psoc_get_values(psoc))).__CFG_QOS_WMM_MIN_PHY_RATE_AC_VO_internal;
    ((*(wmm_params)).ac_vo).sba_ac_vo = (((*(cfg_psoc_get_values(psoc))).__CFG_QOS_WMM_SBA_AC_VO_internal) as u16);
    ((*(wmm_params)).ac_vo).uapsd_vo_srv_intv = (*(cfg_psoc_get_values(psoc))).__CFG_QOS_WMM_UAPSD_VO_SRV_INTV_internal;
    ((*(wmm_params)).ac_vo).uapsd_vo_sus_intv = (*(cfg_psoc_get_values(psoc))).__CFG_QOS_WMM_UAPSD_VO_SUS_INTV_internal;
    ((*(wmm_params)).ac_vi).dir_ac_vi = (((*(cfg_psoc_get_values(psoc))).__CFG_QOS_WMM_DIR_AC_VI_internal) as u8);
    ((*(wmm_params)).ac_vi).nom_msdu_size_ac_vi = (((*(cfg_psoc_get_values(psoc))).__CFG_QOS_WMM_NOM_MSDU_SIZE_AC_VI_internal) as u16);
    ((*(wmm_params)).ac_vi).mean_data_rate_ac_vi = (*(cfg_psoc_get_values(psoc))).__CFG_QOS_WMM_MEAN_DATA_RATE_AC_VI_internal;
    ((*(wmm_params)).ac_vi).min_phy_rate_ac_vi = (*(cfg_psoc_get_values(psoc))).__CFG_QOS_WMM_MIN_PHY_RATE_AC_VI_internal;
    ((*(wmm_params)).ac_vi).sba_ac_vi = (((*(cfg_psoc_get_values(psoc))).__CFG_QOS_WMM_SBA_AC_VI_internal) as u16);
    ((*(wmm_params)).ac_vi).uapsd_vi_srv_intv = (*(cfg_psoc_get_values(psoc))).__CFG_QOS_WMM_UAPSD_VI_SRV_INTV_internal;
    ((*(wmm_params)).ac_vi).uapsd_vi_sus_intv = (*(cfg_psoc_get_values(psoc))).__CFG_QOS_WMM_UAPSD_VI_SUS_INTV_internal;
    ((*(wmm_params)).ac_be).dir_ac_be = (((*(cfg_psoc_get_values(psoc))).__CFG_QOS_WMM_DIR_AC_BE_internal) as u8);
    ((*(wmm_params)).ac_be).nom_msdu_size_ac_be = (((*(cfg_psoc_get_values(psoc))).__CFG_QOS_WMM_NOM_MSDU_SIZE_AC_BE_internal) as u16);
    ((*(wmm_params)).ac_be).mean_data_rate_ac_be = (*(cfg_psoc_get_values(psoc))).__CFG_QOS_WMM_MEAN_DATA_RATE_AC_BE_internal;
    ((*(wmm_params)).ac_be).min_phy_rate_ac_be = (*(cfg_psoc_get_values(psoc))).__CFG_QOS_WMM_MIN_PHY_RATE_AC_BE_internal;
    ((*(wmm_params)).ac_be).sba_ac_be = (((*(cfg_psoc_get_values(psoc))).__CFG_QOS_WMM_SBA_AC_BE_internal) as u16);
    ((*(wmm_params)).ac_be).uapsd_be_srv_intv = (*(cfg_psoc_get_values(psoc))).__CFG_QOS_WMM_UAPSD_BE_SRV_INTV_internal;
    ((*(wmm_params)).ac_be).uapsd_be_sus_intv = (*(cfg_psoc_get_values(psoc))).__CFG_QOS_WMM_UAPSD_BE_SUS_INTV_internal;
    ((*(wmm_params)).ac_bk).dir_ac_bk = (((*(cfg_psoc_get_values(psoc))).__CFG_QOS_WMM_DIR_AC_BK_internal) as u8);
    ((*(wmm_params)).ac_bk).nom_msdu_size_ac_bk = (((*(cfg_psoc_get_values(psoc))).__CFG_QOS_WMM_NOM_MSDU_SIZE_AC_BK_internal) as u16);
    ((*(wmm_params)).ac_bk).mean_data_rate_ac_bk = (*(cfg_psoc_get_values(psoc))).__CFG_QOS_WMM_MEAN_DATA_RATE_AC_BK_internal;
    ((*(wmm_params)).ac_bk).min_phy_rate_ac_bk = (*(cfg_psoc_get_values(psoc))).__CFG_QOS_WMM_MIN_PHY_RATE_AC_BK_internal;
    ((*(wmm_params)).ac_bk).sba_ac_bk = (((*(cfg_psoc_get_values(psoc))).__CFG_QOS_WMM_SBA_AC_BK_internal) as u16);
    ((*(wmm_params)).ac_bk).uapsd_bk_srv_intv = (*(cfg_psoc_get_values(psoc))).__CFG_QOS_WMM_UAPSD_BK_SRV_INTV_internal;
    ((*(wmm_params)).ac_bk).uapsd_bk_sus_intv = (*(cfg_psoc_get_values(psoc))).__CFG_QOS_WMM_UAPSD_BK_SUS_INTV_internal;
    ((*(wmm_params)).wmm_config).wmm_mode = (((*(cfg_psoc_get_values(psoc))).__CFG_QOS_WMM_MODE_internal) as u8);
    ((*(wmm_params)).wmm_config).b80211e_is_enabled = (*(cfg_psoc_get_values(psoc))).__CFG_QOS_WMM_80211E_ENABLED_internal;
    ((*(wmm_params)).wmm_config).uapsd_mask = (((*(cfg_psoc_get_values(psoc))).__CFG_QOS_WMM_UAPSD_MASK_internal) as u8);
    mlme_init_inactivity_intv(psoc, wmm_params);
    ((*(wmm_params)).wmm_tspec_element).burst_size_def = (*(cfg_psoc_get_values(psoc))).__CFG_QOS_WMM_BURST_SIZE_DEFN_internal;
    ((*(wmm_params)).wmm_tspec_element).ts_ack_policy = (*(cfg_psoc_get_values(psoc))).__CFG_QOS_WMM_TS_INFO_ACK_POLICY_internal;
    ((*(wmm_params)).wmm_tspec_element).ts_acm_is_off = (*(cfg_psoc_get_values(psoc))).__CFG_QOS_ADDTS_WHEN_ACM_IS_OFF_internal;
    (*(wmm_params)).delayed_trigger_frm_int = (*(cfg_psoc_get_values(psoc))).__CFG_TL_DELAYED_TRGR_FRM_INTERVAL_internal;
}

// source line 3645
unsafe extern "C" fn mlme_init_wps_params_cfg(mut psoc: *mut wlan_objmgr_psoc, mut wps_params: *mut wlan_mlme_wps_params) {
    (*(wps_params)).enable_wps = (0 as u8);
    (*(wps_params)).wps_cfg_method = (((8 as i32)) as u32);
    (*(wps_params)).wps_device_password_id = (0 as u32);
    (*(wps_params)).wps_device_sub_category = (((1 as i32)) as u16);
    (*(wps_params)).wps_primary_device_category = (((1 as i32)) as u32);
    (*(wps_params)).wps_primary_device_oui = (((5304836 as i32)) as u32);
    (*(wps_params)).wps_state = (((1 as i32)) as u8);
    (*(wps_params)).wps_version = (((16 as i32)) as u8);
    ((*(wps_params)).wps_uuid).max_len = (((16 as i32)) as u64);
    qdf_uint8_array_parse(((b"0xa, 0xb, 0xc, 0xd, 0xe, 0xf\0".as_ptr()) as *const u8), (((&raw mut ((*(wps_params)).wps_uuid).data)) as *mut u8), (((16 as i32)) as u64), (((&raw mut ((*(wps_params)).wps_uuid).len)) as *mut u64));
}

// source line 3667
unsafe extern "C" fn mlme_init_btm_cfg(mut psoc: *mut wlan_objmgr_psoc, mut btm: *mut wlan_mlme_btm) {
    (*(btm)).btm_offload_config = (*(cfg_psoc_get_values(psoc))).__CFG_BTM_ENABLE_internal;
    (*(btm)).prefer_btm_query = (*(cfg_psoc_get_values(psoc))).__CFG_PREFER_BTM_QUERY_internal;
    if (*(btm)).prefer_btm_query {
        { let __lp = ((&raw mut (*(btm)).btm_offload_config)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((256 as i32)) as u32))); *__lp = __nv; __nv };
    }
    (*(btm)).abridge_flag = (*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_BTM_ABRIDGE_internal;
    if (*(btm)).abridge_flag {
        { let __lp = ((&raw mut (*(btm)).btm_offload_config)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((128 as i32)) as u32))); *__lp = __nv; __nv };
    }
    wlan_mlme_set_btm_abridge_flag(psoc, (*(btm)).abridge_flag);
    (*(btm)).btm_solicited_timeout = (*(cfg_psoc_get_values(psoc))).__CFG_BTM_SOLICITED_TIMEOUT_internal;
    (*(btm)).btm_max_attempt_cnt = (*(cfg_psoc_get_values(psoc))).__CFG_BTM_MAX_ATTEMPT_CNT_internal;
    (*(btm)).btm_sticky_time = (*(cfg_psoc_get_values(psoc))).__CFG_BTM_STICKY_TIME_internal;
    (*(btm)).rct_validity_timer = (*(cfg_psoc_get_values(psoc))).__CFG_BTM_VALIDITY_TIMER_internal;
    (*(btm)).disassoc_timer_threshold = (*(cfg_psoc_get_values(psoc))).__CFG_BTM_DISASSOC_TIMER_THRESHOLD_internal;
    (*(btm)).btm_query_bitmask = (*(cfg_psoc_get_values(psoc))).__CFG_BTM_QUERY_BITMASK_internal;
    (*(btm)).btm_trig_min_candidate_score = (*(cfg_psoc_get_values(psoc))).__CFG_MIN_BTM_CANDIDATE_SCORE_internal;
}

// source line 3700
unsafe extern "C" fn mlme_init_roam_score_delta(mut psoc: *mut wlan_objmgr_psoc, mut mlme_cfg: *mut wlan_mlme_cfg) {
    let mut trig_score_delta: [u8; 40] = core::mem::zeroed::<[u8; 40]>();
    let mut trig_score_delta_num: u64 = (0 as u64);
    let mut roam_trig: u32 = 0 as u32;
    let mut score_delta: u8 = 0 as u8;
    let mut i: u32 = 0 as u32;
    let mut score_delta_param: *mut roam_trigger_score_delta = (core::ptr::null_mut::<core::ffi::c_void>() as *mut roam_trigger_score_delta);
    let mut mlme_psoc_obj: *mut psoc_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut psoc_mlme_obj);
    let mut score_config: *mut scoring_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scoring_cfg);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((20 as i32)) as u32)))) { break '__kf_loop_1; }
            score_delta_param = (((((((&raw mut (*(mlme_cfg)).trig_score_delta)) as *mut roam_trigger_score_delta)).wrapping_offset((i) as isize))) as *mut roam_trigger_score_delta);
            (*(score_delta_param)).roam_score_delta = (4294967295 as u32);
        }
    }
    qdf_uint8_array_parse((((&raw mut (*(cfg_psoc_get_values(psoc))).__CFG_ROAM_TRIGGER_SCORE_DELTA_internal)) as *const u8), (((&raw mut (trig_score_delta))) as *mut u8), (((40 as i32)) as u64), (((&raw mut (trig_score_delta_num))) as *mut u64));
    {
        i = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = __old.wrapping_add((((2 as i32)) as u32)); i = __nv; __nv }; }
            if !(((((((i).wrapping_add((((1 as i32)) as u32)))) as u64)) < (trig_score_delta_num))) { break '__kf_loop_2; }
            roam_trig = (((*((((&raw mut (trig_score_delta))) as *mut u8)).wrapping_offset((i) as isize))) as u32);
            score_delta = (*((((&raw mut (trig_score_delta))) as *mut u8)).wrapping_offset((((i).wrapping_add((((1 as i32)) as u32)))) as isize));
            if ((((roam_trig) < ((((20 as i32)) as u32)))) && (((roam_trig) > ((0 as u32))))) {
                score_delta_param = (((((((&raw mut (*(mlme_cfg)).trig_score_delta)) as *mut roam_trigger_score_delta)).wrapping_offset((roam_trig) as isize))) as *mut roam_trigger_score_delta);
                (*(score_delta_param)).roam_score_delta = ((score_delta) as u32);
                (*(score_delta_param)).trigger_reason = roam_trig;
            }
        }
    }
    mlme_psoc_obj = wlan_psoc_mlme_get_cmpt_obj(psoc);
    if (!(!(mlme_psoc_obj).is_null())) {
        return;
    }
    score_config = (((&raw mut ((*(mlme_psoc_obj)).psoc_cfg).score_config)) as *mut scoring_cfg);
    if (!((scoring_cfg::__bf_get_vendor_roam_score_algorithm(((score_config) as *const scoring_cfg))) != 0)) {
        return;
    }
    score_delta_param = (((((((&raw mut (*(mlme_cfg)).trig_score_delta)) as *mut roam_trigger_score_delta)).wrapping_offset(((14 as i32)) as isize))) as *mut roam_trigger_score_delta);
    (*(score_delta_param)).roam_score_delta = (*(cfg_psoc_get_values(psoc))).__CFG_IDLE_ROAM_SCORE_DELTA_internal;
    (*(score_delta_param)).trigger_reason = (((14 as i32)) as u32);
    score_delta_param = (((((((&raw mut (*(mlme_cfg)).trig_score_delta)) as *mut roam_trigger_score_delta)).wrapping_offset(((10 as i32)) as isize))) as *mut roam_trigger_score_delta);
    (*(score_delta_param)).roam_score_delta = (*(cfg_psoc_get_values(psoc))).__CFG_BTM_ROAM_SCORE_DELTA_internal;
    (*(score_delta_param)).trigger_reason = (((10 as i32)) as u32);
}

// source line 3756
unsafe extern "C" fn mlme_init_roam_score_config(mut psoc: *mut wlan_objmgr_psoc, mut mlme_cfg: *mut wlan_mlme_cfg) {
    let mut min_rssi_param: *mut roam_trigger_min_rssi = (core::ptr::null_mut::<core::ffi::c_void>() as *mut roam_trigger_min_rssi);
    mlme_init_roam_score_delta(psoc, mlme_cfg);
    min_rssi_param = (((((((&raw mut (*(mlme_cfg)).trig_min_rssi)) as *mut roam_trigger_min_rssi)).wrapping_offset(((0 as i32)) as isize))) as *mut roam_trigger_min_rssi);
    (*(min_rssi_param)).min_rssi = (*(cfg_psoc_get_values(psoc))).__CFG_DISCONNECT_ROAM_TRIGGER_MIN_RSSI_internal;
    (*(min_rssi_param)).trigger_reason = (((13 as i32)) as u32);
    min_rssi_param = (((((((&raw mut (*(mlme_cfg)).trig_min_rssi)) as *mut roam_trigger_min_rssi)).wrapping_offset(((1 as i32)) as isize))) as *mut roam_trigger_min_rssi);
    (*(min_rssi_param)).min_rssi = (*(cfg_psoc_get_values(psoc))).__CFG_BMISS_ROAM_MIN_RSSI_internal;
    (*(min_rssi_param)).trigger_reason = (((2 as i32)) as u32);
    min_rssi_param = (((((((&raw mut (*(mlme_cfg)).trig_min_rssi)) as *mut roam_trigger_min_rssi)).wrapping_offset(((2 as i32)) as isize))) as *mut roam_trigger_min_rssi);
    (*(min_rssi_param)).min_rssi = (*(cfg_psoc_get_values(psoc))).__CFG_2G_TO_5G_ROAM_MIN_RSSI_internal;
    (*(min_rssi_param)).trigger_reason = (((4 as i32)) as u32);
}

// source line 3782
unsafe extern "C" fn mlme_init_wlm_multi_client_ll_support(mut psoc: *mut wlan_objmgr_psoc, mut wlm_config: *mut wlan_mlme_fe_wlm) {
    (*(wlm_config)).multi_client_ll_support = (*(cfg_psoc_get_values(psoc))).__CFG_WLM_MULTI_CLIENT_LL_SUPPORT_internal;
}

// source line 3790
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_get_cfg_multi_client_ll_ini_support(mut psoc: *mut wlan_objmgr_psoc, mut multi_client_ll_support: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"mlme_get_cfg_multi_client_ll_ini_support\0".as_ptr()) as *const u8), (((3795 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(multi_client_ll_support)) = (((*(mlme_obj)).cfg).wlm_config).multi_client_ll_support;
    return (0 as u32);
}

// source line 3819
unsafe extern "C" fn mlme_init_fe_wlm_in_cfg(mut psoc: *mut wlan_objmgr_psoc, mut wlm_config: *mut wlan_mlme_fe_wlm) {
    let mut flags: u64 = (0 as u64);
    let mut status: u32 = 0 as u32;
    (*(wlm_config)).latency_enable = (*(cfg_psoc_get_values(psoc))).__CFG_LATENCY_ENABLE_internal;
    (*(wlm_config)).latency_reset = (*(cfg_psoc_get_values(psoc))).__CFG_LATENCY_RESET_internal;
    (*(wlm_config)).latency_level = (((*(cfg_psoc_get_values(psoc))).__CFG_LATENCY_LEVEL_internal) as u8);
    mlme_init_wlm_multi_client_ll_support(psoc, wlm_config);
    status = qdf_uint64_parse((((&raw mut (*(cfg_psoc_get_values(psoc))).__CFG_LATENCY_FLAGS_NORMAL_internal)) as *const u8), (((&raw mut (flags))) as *mut u64));
    if ((status) != ((0 as u32))) {
        flags = (0 as u64);
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: normal latency flags parsing failed\0".as_ptr()) as *const u8), ((b"mlme_init_fe_wlm_in_cfg\0".as_ptr()) as *const u8));
    }
    (*((((&raw mut (*(wlm_config)).latency_flags)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = ((((flags) & ((((4294967295 as u32)) as u64)))) as u32);
    (*((((&raw mut (*(wlm_config)).latency_host_flags)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = ((((flags) >> (((32 as i32)) as u32))) as u32);
    __qdf_trace_noop((((31 as i32)) as u32), ((b"normal latency flags 0x%x host flags 0x%x\0".as_ptr()) as *const u8), (*((((&raw mut (*(wlm_config)).latency_flags)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (*(wlm_config)).latency_host_flags)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
    status = qdf_uint64_parse((((&raw mut (*(cfg_psoc_get_values(psoc))).__CFG_LATENCY_FLAGS_XR_internal)) as *const u8), (((&raw mut (flags))) as *mut u64));
    if ((status) != ((0 as u32))) {
        flags = (0 as u64);
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: xr latency flags parsing failed\0".as_ptr()) as *const u8), ((b"mlme_init_fe_wlm_in_cfg\0".as_ptr()) as *const u8));
    }
    (*((((&raw mut (*(wlm_config)).latency_flags)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = ((((flags) & ((((4294967295 as u32)) as u64)))) as u32);
    (*((((&raw mut (*(wlm_config)).latency_host_flags)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = ((((flags) >> (((32 as i32)) as u32))) as u32);
    __qdf_trace_noop((((31 as i32)) as u32), ((b"xr latency flags 0x%x host flags 0x%x\0".as_ptr()) as *const u8), (*((((&raw mut (*(wlm_config)).latency_flags)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (*(wlm_config)).latency_host_flags)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)));
    status = qdf_uint64_parse((((&raw mut (*(cfg_psoc_get_values(psoc))).__CFG_LATENCY_FLAGS_LOW_internal)) as *const u8), (((&raw mut (flags))) as *mut u64));
    if ((status) != ((0 as u32))) {
        flags = (0 as u64);
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: low latency flags parsing failed\0".as_ptr()) as *const u8), ((b"mlme_init_fe_wlm_in_cfg\0".as_ptr()) as *const u8));
    }
    (*((((&raw mut (*(wlm_config)).latency_flags)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = ((((flags) & ((((4294967295 as u32)) as u64)))) as u32);
    (*((((&raw mut (*(wlm_config)).latency_host_flags)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = ((((flags) >> (((32 as i32)) as u32))) as u32);
    __qdf_trace_noop((((31 as i32)) as u32), ((b"low latency flags 0x%x host flags 0x%x\0".as_ptr()) as *const u8), (*((((&raw mut (*(wlm_config)).latency_flags)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut (*(wlm_config)).latency_host_flags)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)));
    status = qdf_uint64_parse((((&raw mut (*(cfg_psoc_get_values(psoc))).__CFG_LATENCY_FLAGS_ULTLOW_internal)) as *const u8), (((&raw mut (flags))) as *mut u64));
    if ((status) != ((0 as u32))) {
        flags = (0 as u64);
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ultra-low latency flags parsing failed\0".as_ptr()) as *const u8), ((b"mlme_init_fe_wlm_in_cfg\0".as_ptr()) as *const u8));
    }
    (*((((&raw mut (*(wlm_config)).latency_flags)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)) = ((((flags) & ((((4294967295 as u32)) as u64)))) as u32);
    (*((((&raw mut (*(wlm_config)).latency_host_flags)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)) = ((((flags) >> (((32 as i32)) as u32))) as u32);
    __qdf_trace_noop((((31 as i32)) as u32), ((b"ultra-low latency flags 0x%x host flags 0x%x\0".as_ptr()) as *const u8), (*((((&raw mut (*(wlm_config)).latency_flags)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)), (*((((&raw mut (*(wlm_config)).latency_host_flags)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)));
}

// source line 3890
unsafe extern "C" fn mlme_init_fe_rrm_in_cfg(mut psoc: *mut wlan_objmgr_psoc, mut rrm_config: *mut wlan_mlme_fe_rrm) {
    let mut len: u64 = 0 as u64;
    (*(rrm_config)).rrm_enabled = (*(cfg_psoc_get_values(psoc))).__CFG_RRM_ENABLE_internal;
    (*(rrm_config)).sap_rrm_enabled = (*(cfg_psoc_get_values(psoc))).__CFG_SAP_RRM_ENABLE_internal;
    (*(rrm_config)).rrm_rand_interval = (((*(cfg_psoc_get_values(psoc))).__CFG_RRM_MEAS_RAND_INTVL_internal) as u8);
    qdf_uint8_array_parse((((&raw mut (*(cfg_psoc_get_values(psoc))).__CFG_RM_CAPABILITY_internal)) as *const u8), (((&raw mut (*(rrm_config)).rm_capability)) as *mut u8), (5u64), (((&raw mut (len))) as *mut u64));
    if ((len) < ((((5 as i32)) as u64))) {
        __qdf_trace_noop((((31 as i32)) as u32), ((b"Incorrect RM capability, using default\0".as_ptr()) as *const u8));
        qdf_uint8_array_parse(((b"0x73,0x1A,0x91,0x00,0x04\0".as_ptr()) as *const u8), (((&raw mut (*(rrm_config)).rm_capability)) as *mut u8), (5u64), (((&raw mut (len))) as *mut u64));
    }
}

// source line 3911
unsafe extern "C" fn mlme_init_powersave_params(mut psoc: *mut wlan_objmgr_psoc, mut ps_cfg: *mut wlan_mlme_powersave) {
    (*(ps_cfg)).is_imps_enabled = (*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_IMPS_internal;
    (*(ps_cfg)).is_bmps_enabled = (*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_PS_internal;
    (*(ps_cfg)).auto_bmps_timer_val = (*(cfg_psoc_get_values(psoc))).__CFG_AUTO_BMPS_ENABLE_TIMER_internal;
    (*(ps_cfg)).bmps_min_listen_interval = (*(cfg_psoc_get_values(psoc))).__CFG_BMPS_MINIMUM_LI_internal;
    (*(ps_cfg)).bmps_max_listen_interval = (*(cfg_psoc_get_values(psoc))).__CFG_BMPS_MAXIMUM_LI_internal;
    (*(ps_cfg)).dtim_selection_diversity = (*(cfg_psoc_get_values(psoc))).__CFG_DTIM_SELECTION_DIVERSITY_internal;
}

// source line 3937
#[inline(always)]
unsafe extern "C" fn mlme_init_afc_cfg(mut psoc: *mut wlan_objmgr_psoc, mut reg: *mut wlan_mlme_reg) {
}

// source line 3944
unsafe extern "C" fn mlme_init_mwc_cfg(mut psoc: *mut wlan_objmgr_psoc, mut mwc: *mut wlan_mlme_mwc) {
    (*(mwc)).mws_coex_4g_quick_tdm = (*(cfg_psoc_get_values(psoc))).__CFG_MWS_COEX_4G_QUICK_FTDM_internal;
    (*(mwc)).mws_coex_5g_nr_pwr_limit = (*(cfg_psoc_get_values(psoc))).__CFG_MWS_COEX_5G_NR_PWR_LIMIT_internal;
    (*(mwc)).mws_coex_pcc_channel_avoid_delay = (*(cfg_psoc_get_values(psoc))).__CFG_MWS_COEX_PCC_CHANNEL_AVOID_DELAY_internal;
    (*(mwc)).mws_coex_scc_channel_avoid_delay = (*(cfg_psoc_get_values(psoc))).__CFG_MWS_COEX_SCC_CHANNEL_AVOID_DELAY_internal;
}

// source line 3964
unsafe extern "C" fn mlme_init_acs_avoid_freq_list(mut psoc: *mut wlan_objmgr_psoc, mut reg: *mut wlan_mlme_reg) {
    let mut avoid_acs_freq_list_num: u64 = (0 as u64);
    let mut i: u8 = 0 as u8;
    qdf_uint16_array_parse((((&raw mut (*(cfg_psoc_get_values(psoc))).__CFG_SAP_AVOID_ACS_FREQ_LIST_internal)) as *const u8), (((&raw mut (*(reg)).avoid_acs_freq_list)) as *mut u16), (((100 as i32)) as u64), (((&raw mut (avoid_acs_freq_list_num))) as *mut u64));
    (*(reg)).avoid_acs_freq_list_num = ((avoid_acs_freq_list_num) as u8);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < (avoid_acs_freq_list_num))) { break '__kf_loop_1; }
            __qdf_trace_noop((((31 as i32)) as u32), ((b"avoid_acs_freq %d\0".as_ptr()) as *const u8), (((*((((&raw mut (*(reg)).avoid_acs_freq_list)) as *mut u16)).wrapping_offset((i) as isize))) as i32));
        }
    }
}

// source line 3988
unsafe extern "C" fn mlme_init_coex_unsafe_chan_cfg(mut psoc: *mut wlan_objmgr_psoc, mut reg: *mut wlan_mlme_reg) {
    (*(reg)).coex_unsafe_chan_nb_user_prefer = (*(cfg_psoc_get_values(psoc))).__CFG_COEX_UNSAFE_CHAN_NB_USER_PREFER_internal;
}

// source line 3995
unsafe extern "C" fn mlme_init_coex_unsafe_chan_reg_disable_cfg(mut psoc: *mut wlan_objmgr_psoc, mut reg: *mut wlan_mlme_reg) {
    (*(reg)).coex_unsafe_chan_reg_disable = (*(cfg_psoc_get_values(psoc))).__CFG_COEX_UNSAFE_CHAN_REG_DISABLE_internal;
}

// source line 4013
unsafe extern "C" fn mlme_init_reg_cfg(mut psoc: *mut wlan_objmgr_psoc, mut reg: *mut wlan_mlme_reg) {
    (*(reg)).self_gen_frm_pwr = (*(cfg_psoc_get_values(psoc))).__CFG_SELF_GEN_FRM_PWR_internal;
    (*(reg)).etsi_srd_chan_in_master_mode = (((*(cfg_psoc_get_values(psoc))).__CFG_ETSI_SRD_CHAN_IN_MASTER_MODE_internal) as u8);
    (*(reg)).fcc_5dot9_ghz_chan_in_master_mode = (*(cfg_psoc_get_values(psoc))).__CFG_FCC_5DOT9_GHZ_CHAN_IN_MASTER_MODE_internal;
    (*(reg)).restart_beaconing_on_ch_avoid = (*(cfg_psoc_get_values(psoc))).__CFG_RESTART_BEACONING_ON_CH_AVOID_internal;
    (*(reg)).indoor_channel_support = (*(cfg_psoc_get_values(psoc))).__CFG_INDOOR_CHANNEL_SUPPORT_internal;
    (*(reg)).enable_11d_in_world_mode = (*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_11D_IN_WORLD_MODE_internal;
    (*(reg)).scan_11d_interval = (*(cfg_psoc_get_values(psoc))).__CFG_SCAN_11D_INTERVAL_internal;
    (*(reg)).enable_pending_chan_list_req = (*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_PENDING_CHAN_LIST_REQ_internal;
    (*(reg)).ignore_fw_reg_offload_ind = (*(cfg_psoc_get_values(psoc))).__CFG_IGNORE_FW_REG_OFFLOAD_IND_internal;
    (*(reg)).retain_nol_across_regdmn_update = (*(cfg_psoc_get_values(psoc))).__CFG_RETAIN_NOL_ACROSS_REG_DOMAIN_internal;
    (*(reg)).enable_nan_on_indoor_channels = (*(cfg_psoc_get_values(psoc))).__CFG_INDOOR_CHANNEL_SUPPORT_FOR_NAN_internal;
    mlme_init_afc_cfg(psoc, reg);
    mlme_init_acs_avoid_freq_list(psoc, reg);
    mlme_init_coex_unsafe_chan_cfg(psoc, reg);
    mlme_init_coex_unsafe_chan_reg_disable_cfg(psoc, reg);
}

// source line 4045
unsafe extern "C" fn mlme_init_dot11_mode_cfg(mut psoc: *mut wlan_objmgr_psoc, mut dot11_mode: *mut wlan_mlme_dot11_mode) {
    (*(dot11_mode)).dot11_mode = (0 as u32);
    (*(dot11_mode)).vdev_type_dot11_mode = (*(cfg_psoc_get_values(psoc))).__CFG_VDEV_DOT11_MODE_internal;
}

// source line 4060
unsafe extern "C" fn mlme_iot_parse_aggr_info(mut psoc: *mut wlan_objmgr_psoc, mut iot: *mut wlan_mlme_iot) {
    let mut aggr_info: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut oui: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut msdu: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut mpdu: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut aggr_info_temp: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ampdu_sz: u32 = 0 as u32;
    let mut amsdu_sz: u32 = 0 as u32;
    let mut index: u32 = 0 as u32;
    let mut oui_len: u32 = 0 as u32;
    let mut cfg_str_len: u32 = 0 as u32;
    let mut aggr_info_list: *mut wlan_iot_aggr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_iot_aggr);
    let mut cfg_str: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut ret: i32 = 0 as i32;
    '__lbl_end: {
        index = (0 as u32);
        cfg_str = (((&raw mut (*(cfg_psoc_get_values(psoc))).__CFG_TX_IOT_AGGR_internal)) as *const u8);
        if (!(!(cfg_str).is_null())) {
            return;
        }
        cfg_str_len = ((qdf_str_len(cfg_str)) as u32);
        if (!((cfg_str_len) != 0)) {
            return;
        }
        aggr_info = ((__qdf_mem_malloc(((((cfg_str_len).wrapping_add((((1 as i32)) as u32)))) as u64), ((b"mlme_iot_parse_aggr_info\0".as_ptr()) as *const u8), (((4077 as i32)) as u32))) as *mut u8);
        if (!(!(aggr_info).is_null())) {
            return;
        }
        aggr_info_list = (((&raw mut (*(iot)).aggr)) as *mut wlan_iot_aggr);
        qdf_mem_copy(((aggr_info) as *mut core::ffi::c_void), ((cfg_str) as *const core::ffi::c_void), cfg_str_len);
        __qdf_trace_noop((((31 as i32)) as u32), ((b"aggr_info=[%s]\0".as_ptr()) as *const u8), aggr_info);
        aggr_info_temp = aggr_info;
        '__kf_loop_1: while !(aggr_info_temp).is_null() {
            '__kf_loop_2: while (((((*(aggr_info_temp))) as i32)) == ((32 as i32))) {
                { let __old = aggr_info_temp; let __nv = (__old).wrapping_offset(1); aggr_info_temp = __nv; __old };
            }
            oui = strsep((((&raw mut (aggr_info_temp))) as *mut *mut u8), ((b",\0".as_ptr()) as *const u8));
            if (!(!(oui).is_null())) {
                qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: oui error\0".as_ptr()) as *const u8), ((b"mlme_iot_parse_aggr_info\0".as_ptr()) as *const u8));
                break '__lbl_end;
            }
            oui_len = (({ let __a: u64 = qdf_str_len(((oui) as *const u8)); let __b: u64 = (((2 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
            if ((((oui_len) as u64)) > ((4u64))) {
                qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: size error\0".as_ptr()) as *const u8), ((b"mlme_iot_parse_aggr_info\0".as_ptr()) as *const u8));
                break '__lbl_end;
            }
            amsdu_sz = (0 as u32);
            msdu = strsep((((&raw mut (aggr_info_temp))) as *mut *mut u8), ((b",\0".as_ptr()) as *const u8));
            if (!(!(msdu).is_null())) {
                qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: msdu error\0".as_ptr()) as *const u8), ((b"mlme_iot_parse_aggr_info\0".as_ptr()) as *const u8));
                break '__lbl_end;
            }
            ret = kstrtou32(((msdu) as *const u8), (((10 as i32)) as u32), (((&raw mut (amsdu_sz))) as *mut u32));
            if (((ret) != 0) || (((amsdu_sz) > ((((6 as i32)) as u32))))) {
                qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid msdu no. %s [%u]\0".as_ptr()) as *const u8), ((b"mlme_iot_parse_aggr_info\0".as_ptr()) as *const u8), msdu, amsdu_sz);
                break '__lbl_end;
            }
            ampdu_sz = (0 as u32);
            mpdu = strsep((((&raw mut (aggr_info_temp))) as *mut *mut u8), ((b",\0".as_ptr()) as *const u8));
            if (!(!(mpdu).is_null())) {
                qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mpdu error\0".as_ptr()) as *const u8), ((b"mlme_iot_parse_aggr_info\0".as_ptr()) as *const u8));
                break '__lbl_end;
            }
            ret = kstrtou32(((mpdu) as *const u8), (((10 as i32)) as u32), (((&raw mut (ampdu_sz))) as *mut u32));
            if (((ret) != 0) || (((ampdu_sz) > ((((512 as i32)) as u32))))) {
                qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid mpdu no. %s [%u]\0".as_ptr()) as *const u8), ((b"mlme_iot_parse_aggr_info\0".as_ptr()) as *const u8), mpdu, ampdu_sz);
                break '__lbl_end;
            }
            __qdf_trace_noop((((31 as i32)) as u32), ((b"id %u oui[%s] len %u msdu %u mpdu %u\0".as_ptr()) as *const u8), index, oui, oui_len, amsdu_sz, ampdu_sz);
            ret = qdf_hex_str_to_binary((((&raw mut ((*(aggr_info_list).wrapping_offset((index) as isize))).oui)) as *mut u8), ((oui) as *const u8), ((oui_len) as u64));
            if (ret) != 0 {
                qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: oui error: %d\0".as_ptr()) as *const u8), ((b"mlme_iot_parse_aggr_info\0".as_ptr()) as *const u8), ret);
                break '__lbl_end;
            }
            ((*(aggr_info_list).wrapping_offset((index) as isize))).amsdu_sz = amsdu_sz;
            ((*(aggr_info_list).wrapping_offset((index) as isize))).ampdu_sz = ampdu_sz;
            ((*(aggr_info_list).wrapping_offset((index) as isize))).oui_len = oui_len;
            { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old };
            if ((index) >= ((((32 as i32)) as u32))) {
                qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: exceed max num, index = %d\0".as_ptr()) as *const u8), ((b"mlme_iot_parse_aggr_info\0".as_ptr()) as *const u8), index);
                break '__kf_loop_1;
            }
        }
        (*(iot)).aggr_num = index;
    } // label: end
    __qdf_trace_noop((((31 as i32)) as u32), ((b"configured aggr num %d\0".as_ptr()) as *const u8), (*(iot)).aggr_num);
    __qdf_mem_free(((aggr_info) as *mut core::ffi::c_void));
}

// source line 4165
unsafe extern "C" fn mlme_init_iot_cfg(mut psoc: *mut wlan_objmgr_psoc, mut iot: *mut wlan_mlme_iot) {
    mlme_iot_parse_aggr_info(psoc, iot);
}

// source line 4178
unsafe extern "C" fn mlme_init_dual_sta_config(mut gen: *mut wlan_mlme_generic) {
    ((*(gen)).dual_sta_policy).primary_vdev_id = (((255 as i32)) as u8);
    ((*(gen)).dual_sta_policy).concurrent_sta_policy = (((1 as i32)) as u8);
}

// source line 4193
unsafe extern "C" fn mlme_init_user_mcc_quota_config(mut gen: *mut wlan_mlme_generic) {
    ((*(gen)).user_mcc_quota).quota = (0 as u8);
    ((*(gen)).user_mcc_quota).op_mode = (((18 as i32)) as u32);
    ((*(gen)).user_mcc_quota).vdev_id = (((255 as i32)) as u8);
}

// source line 4214
unsafe extern "C" fn mlme_init_is_reduced_pwr_scan_mode(mut psoc: *mut wlan_objmgr_psoc, mut scan_mode: *mut bool) {
    (*(scan_mode)) = (*(cfg_psoc_get_values(psoc))).__CFG_REDUCE_PWR_SCAN_MODE_internal;
}

// source line 4220
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_cfg_on_psoc_enable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_psoc_ext_obj);
    let mut mlme_cfg: *mut wlan_mlme_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_cfg);
    let mut status: u32 = (0 as u32);
    mlme_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"mlme_cfg_on_psoc_enable\0".as_ptr()) as *const u8), (((4226 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get MLME Obj\0".as_ptr()) as *const u8), ((b"mlme_cfg_on_psoc_enable\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    mlme_cfg = (((&raw mut (*(mlme_obj)).cfg)) as *mut wlan_mlme_cfg);
    mlme_init_generic_cfg(psoc, (((&raw mut (*(mlme_cfg)).gen)) as *mut wlan_mlme_generic));
    mlme_init_timeout_cfg(psoc, (((&raw mut (*(mlme_cfg)).timeouts)) as *mut wlan_mlme_timeout));
    mlme_init_edca_params(psoc, (((&raw mut (*(mlme_cfg)).edca_params)) as *mut wlan_mlme_edca_params));
    mlme_init_ht_cap_in_cfg(psoc, (((&raw mut (*(mlme_cfg)).ht_caps)) as *mut wlan_mlme_ht_caps));
    mlme_init_wmm_in_cfg(psoc, (((&raw mut (*(mlme_cfg)).wmm_params)) as *mut wlan_mlme_wmm_params));
    mlme_init_mbo_cfg(psoc, (((&raw mut (*(mlme_cfg)).mbo_cfg)) as *mut wlan_mlme_mbo));
    mlme_init_qos_cfg(psoc, (((&raw mut (*(mlme_cfg)).qos_mlme_params)) as *mut wlan_mlme_qos));
    mlme_init_rates_in_cfg(psoc, (((&raw mut (*(mlme_cfg)).rates)) as *mut wlan_mlme_rates));
    mlme_init_dfs_cfg(psoc, (((&raw mut (*(mlme_cfg)).dfs_cfg)) as *mut wlan_mlme_dfs_cfg));
    mlme_init_sap_protection_cfg(psoc, (((&raw mut (*(mlme_cfg)).sap_protection_cfg)) as *mut wlan_mlme_sap_protection));
    mlme_init_vht_cap_cfg(psoc, (((&raw mut ((*(mlme_cfg)).vht_caps).vht_cap_info)) as *mut mlme_vht_capabilities_info));
    mlme_init_chainmask_cfg(psoc, (((&raw mut (*(mlme_cfg)).chainmask_cfg)) as *mut wlan_mlme_chainmask));
    mlme_init_sap_cfg(psoc, (((&raw mut (*(mlme_cfg)).sap_cfg)) as *mut wlan_mlme_cfg_sap));
    mlme_init_nss_chains(psoc, (((&raw mut (*(mlme_cfg)).nss_chains_ini_cfg)) as *mut wlan_mlme_nss_chains));
    mlme_init_twt_cfg(psoc, (((&raw mut (*(mlme_cfg)).twt_cfg)) as *mut wlan_mlme_cfg_twt));
    mlme_init_he_cap_in_cfg(psoc, mlme_cfg);
    mlme_init_eht_cap_in_cfg(psoc, mlme_cfg);
    mlme_init_obss_ht40_cfg(psoc, (((&raw mut (*(mlme_cfg)).obss_ht40)) as *mut wlan_mlme_obss_ht40));
    mlme_init_product_details_cfg((((&raw mut (*(mlme_cfg)).product_details)) as *mut wlan_mlme_product_details_cfg));
    mlme_init_powersave_params(psoc, (((&raw mut (*(mlme_cfg)).ps_params)) as *mut wlan_mlme_powersave));
    mlme_init_sta_cfg(psoc, (((&raw mut (*(mlme_cfg)).sta)) as *mut wlan_mlme_sta_cfg));
    mlme_init_stats_cfg(psoc, (((&raw mut (*(mlme_cfg)).stats)) as *mut wlan_mlme_stats_cfg));
    mlme_init_lfr_cfg(psoc, (((&raw mut (*(mlme_cfg)).lfr)) as *mut wlan_mlme_lfr_cfg));
    mlme_init_feature_flag_in_cfg(psoc, (((&raw mut (*(mlme_cfg)).feature_flags)) as *mut wlan_mlme_feature_flag));
    mlme_init_roam_scoring_cfg(psoc, (((&raw mut (*(mlme_cfg)).roam_scoring)) as *mut wlan_mlme_roam_scoring_cfg));
    mlme_init_dot11_mode_cfg(psoc, (((&raw mut (*(mlme_cfg)).dot11_mode)) as *mut wlan_mlme_dot11_mode));
    mlme_init_threshold_cfg(psoc, (((&raw mut (*(mlme_cfg)).threshold)) as *mut wlan_mlme_threshold));
    mlme_init_acs_cfg(psoc, (((&raw mut (*(mlme_cfg)).acs)) as *mut wlan_mlme_acs));
    mlme_init_power_cfg(psoc, (((&raw mut (*(mlme_cfg)).power)) as *mut wlan_mlme_power));
    mlme_init_oce_cfg(psoc, (((&raw mut (*(mlme_cfg)).oce)) as *mut wlan_mlme_oce));
    mlme_init_wep_cfg((((&raw mut (*(mlme_cfg)).wep_params)) as *mut wlan_mlme_wep_cfg));
    mlme_init_wifi_pos_cfg(psoc, (((&raw mut (*(mlme_cfg)).wifi_pos_cfg)) as *mut wlan_mlme_wifi_pos_cfg));
    mlme_init_wps_params_cfg(psoc, (((&raw mut (*(mlme_cfg)).wps_params)) as *mut wlan_mlme_wps_params));
    mlme_init_fe_wlm_in_cfg(psoc, (((&raw mut (*(mlme_cfg)).wlm_config)) as *mut wlan_mlme_fe_wlm));
    mlme_init_fe_rrm_in_cfg(psoc, (((&raw mut (*(mlme_cfg)).rrm_config)) as *mut wlan_mlme_fe_rrm));
    mlme_init_mwc_cfg(psoc, (((&raw mut (*(mlme_cfg)).mwc)) as *mut wlan_mlme_mwc));
    mlme_init_reg_cfg(psoc, (((&raw mut (*(mlme_cfg)).reg)) as *mut wlan_mlme_reg));
    mlme_init_btm_cfg(psoc, (((&raw mut (*(mlme_cfg)).btm)) as *mut wlan_mlme_btm));
    mlme_init_roam_score_config(psoc, mlme_cfg);
    mlme_init_ratemask_cfg(psoc, (((&raw mut (*(mlme_cfg)).ratemask_cfg)) as *mut wlan_mlme_ratemask));
    mlme_init_iot_cfg(psoc, (((&raw mut (*(mlme_cfg)).iot)) as *mut wlan_mlme_iot));
    mlme_init_dual_sta_config((((&raw mut (*(mlme_cfg)).gen)) as *mut wlan_mlme_generic));
    mlme_init_user_mcc_quota_config((((&raw mut (*(mlme_cfg)).gen)) as *mut wlan_mlme_generic));
    mlme_init_is_reduced_pwr_scan_mode(psoc, (((&raw mut (*(mlme_cfg)).reduce_pwr_scan_mode)) as *mut bool));
    return status;
}

// source line 4282
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_get_sae_auth_retry(mut vdev: *mut wlan_objmgr_vdev) -> *mut sae_auth_retry {
    let mut mlme_priv: *mut mlme_legacy_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"mlme_get_sae_auth_retry\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sae_auth_retry);
    }
    return (((&raw mut (*(mlme_priv)).sae_retry)) as *mut sae_auth_retry);
}

// source line 4295
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_free_sae_auth_retry(mut vdev: *mut wlan_objmgr_vdev) {
    let mut mlme_priv: *mut mlme_legacy_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"mlme_free_sae_auth_retry\0".as_ptr()) as *const u8));
        return;
    }
    ((*(mlme_priv)).sae_retry).sae_auth_max_retry = (0 as u8);
    if !((((*(mlme_priv)).sae_retry).sae_auth).ptr).is_null() {
        __qdf_mem_free((((((*(mlme_priv)).sae_retry).sae_auth).ptr) as *mut core::ffi::c_void));
    }
    (((*(mlme_priv)).sae_retry).sae_auth).ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    (((*(mlme_priv)).sae_retry).sae_auth).len = (0 as u32);
}

// source line 4312
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_set_peer_disconnect_ies(mut vdev: *mut wlan_objmgr_vdev, mut ie: *mut element_info) {
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    if (((((!(!(ie).is_null()))) || ((!(((*(ie)).len) != 0))))) || ((!(!((*(ie)).ptr).is_null())))) {
        __qdf_trace_noop((((31 as i32)) as u32), ((b"disocnnect IEs are NULL\0".as_ptr()) as *const u8));
        return;
    }
    mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"mlme_set_peer_disconnect_ies\0".as_ptr()) as *const u8));
        return;
    }
    if !((((*(mlme_priv)).disconnect_info).peer_discon_ies).ptr).is_null() {
        __qdf_mem_free((((((*(mlme_priv)).disconnect_info).peer_discon_ies).ptr) as *mut core::ffi::c_void));
        (((*(mlme_priv)).disconnect_info).peer_discon_ies).len = (0 as u32);
    }
    (((*(mlme_priv)).disconnect_info).peer_discon_ies).ptr = ((__qdf_mem_malloc((((*(ie)).len) as u64), ((b"mlme_set_peer_disconnect_ies\0".as_ptr()) as *const u8), (((4334 as i32)) as u32))) as *mut u8);
    if (!(!((((*(mlme_priv)).disconnect_info).peer_discon_ies).ptr).is_null())) {
        return;
    }
    qdf_mem_copy((((((*(mlme_priv)).disconnect_info).peer_discon_ies).ptr) as *mut core::ffi::c_void), (((*(ie)).ptr) as *const core::ffi::c_void), (*(ie)).len);
    (((*(mlme_priv)).disconnect_info).peer_discon_ies).len = (*(ie)).len;
    __qdf_trace_noop((((31 as i32)) as u32), ((b"peer disconnect IEs\0".as_ptr()) as *const u8));
    qdf_trace_hex_dump((((31 as i32)) as u32), (((8 as i32)) as u32), (((((*(mlme_priv)).disconnect_info).peer_discon_ies).ptr) as *mut core::ffi::c_void), (((((*(mlme_priv)).disconnect_info).peer_discon_ies).len) as i32));
}

// source line 4348
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_free_peer_disconnect_ies(mut vdev: *mut wlan_objmgr_vdev) {
    let mut mlme_priv: *mut mlme_legacy_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"mlme_free_peer_disconnect_ies\0".as_ptr()) as *const u8));
        return;
    }
    if !((((*(mlme_priv)).disconnect_info).peer_discon_ies).ptr).is_null() {
        __qdf_mem_free((((((*(mlme_priv)).disconnect_info).peer_discon_ies).ptr) as *mut core::ffi::c_void));
        (((*(mlme_priv)).disconnect_info).peer_discon_ies).ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        (((*(mlme_priv)).disconnect_info).peer_discon_ies).len = (0 as u32);
    }
}

// source line 4365
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_get_peer_disconnect_ies(mut vdev: *mut wlan_objmgr_vdev) -> *mut element_info {
    let mut mlme_priv: *mut mlme_legacy_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"mlme_get_peer_disconnect_ies\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut element_info);
    }
    return (((&raw mut ((*(mlme_priv)).disconnect_info).peer_discon_ies)) as *mut element_info);
}

// source line 4378
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_free_peer_assoc_rsp_ie(mut peer_priv: *mut peer_mlme_priv_obj) {
    if (!(!(peer_priv).is_null())) {
        __qdf_trace_noop((((31 as i32)) as u32), ((b"peer priv is NULL\0".as_ptr()) as *const u8));
        return;
    }
    if !(((*(peer_priv)).assoc_rsp).ptr).is_null() {
        __qdf_mem_free(((((*(peer_priv)).assoc_rsp).ptr) as *mut core::ffi::c_void));
        ((*(peer_priv)).assoc_rsp).ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        ((*(peer_priv)).assoc_rsp).len = (0 as u32);
    }
}

// source line 4392
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_set_peer_assoc_rsp_ie(mut psoc: *mut wlan_objmgr_psoc, mut peer_addr: *mut u8, mut ie: *mut element_info) {
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut peer_priv: *mut peer_mlme_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_mlme_priv_obj);
    '__lbl_end: {
        if (((((((!(!(ie).is_null()))) || ((!(((*(ie)).len) != 0))))) || ((!(!((*(ie)).ptr).is_null()))))) || ((!(!(peer_addr).is_null())))) {
            __qdf_trace_noop((((31 as i32)) as u32), ((b"Assoc IE is NULL\0".as_ptr()) as *const u8));
            return;
        }
        peer = wlan_objmgr_get_peer_by_mac(psoc, peer_addr, (((7 as i32)) as u32));
        if (!(!(peer).is_null())) {
            return;
        }
        peer_priv = ((wlan_objmgr_peer_get_comp_private_obj(peer, (0 as u32))) as *mut peer_mlme_priv_obj);
        if (!(!(peer_priv).is_null())) {
            break '__lbl_end;
        }
        mlme_free_peer_assoc_rsp_ie(peer_priv);
        ((*(peer_priv)).assoc_rsp).ptr = ((__qdf_mem_malloc((((*(ie)).len) as u64), ((b"mlme_set_peer_assoc_rsp_ie\0".as_ptr()) as *const u8), (((4416 as i32)) as u32))) as *mut u8);
        if (!(!(((*(peer_priv)).assoc_rsp).ptr).is_null())) {
            break '__lbl_end;
        }
        qdf_mem_copy(((((*(peer_priv)).assoc_rsp).ptr) as *mut core::ffi::c_void), (((*(ie)).ptr) as *const core::ffi::c_void), (*(ie)).len);
        ((*(peer_priv)).assoc_rsp).len = (*(ie)).len;
    } // label: end
    wlan_objmgr_peer_release_ref(peer, (((7 as i32)) as u32));
}

// source line 4426
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_set_follow_ap_edca_flag(mut vdev: *mut wlan_objmgr_vdev, mut flag: bool) {
    let mut mlme_priv: *mut mlme_legacy_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"mlme_set_follow_ap_edca_flag\0".as_ptr()) as *const u8));
        return;
    }
    (*(mlme_priv)).follow_ap_edca = flag;
}

// source line 4439
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_get_follow_ap_edca_flag(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut mlme_priv: *mut mlme_legacy_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"mlme_get_follow_ap_edca_flag\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return (*(mlme_priv)).follow_ap_edca;
}

// source line 4452
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_set_best_6g_power_type(mut vdev: *mut wlan_objmgr_vdev, mut best_6g_power_type: u32) {
    let mut mlme_priv: *mut mlme_legacy_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"mlme_set_best_6g_power_type\0".as_ptr()) as *const u8));
        return;
    }
    (*(mlme_priv)).best_6g_power_type = best_6g_power_type;
}

// source line 4466
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_get_best_6g_power_type(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut mlme_priv: *mut mlme_legacy_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"mlme_get_best_6g_power_type\0".as_ptr()) as *const u8));
        return (((2 as i32)) as u32);
    }
    return (*(mlme_priv)).best_6g_power_type;
}

// source line 4479
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_set_reconn_after_assoc_timeout_flag(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut flag: bool) {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    if (!(!(psoc).is_null())) {
        return;
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((7 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        return;
    }
    mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"mlme_set_reconn_after_assoc_timeout_flag\0".as_ptr()) as *const u8));
        wlan_objmgr_vdev_release_ref(vdev, (((7 as i32)) as u32));
        return;
    }
    (*(mlme_priv)).reconn_after_assoc_timeout = flag;
    wlan_objmgr_vdev_release_ref(vdev, (((7 as i32)) as u32));
}

// source line 4503
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_get_reconn_after_assoc_timeout_flag(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> bool {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    let mut reconn_after_assoc_timeout: bool = false;
    if (!(!(psoc).is_null())) {
        return ((0 as i32)) != 0;
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((7 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        return ((0 as i32)) != 0;
    }
    mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"mlme_get_reconn_after_assoc_timeout_flag\0".as_ptr()) as *const u8));
        wlan_objmgr_vdev_release_ref(vdev, (((7 as i32)) as u32));
        return ((0 as i32)) != 0;
    }
    reconn_after_assoc_timeout = (*(mlme_priv)).reconn_after_assoc_timeout;
    wlan_objmgr_vdev_release_ref(vdev, (((7 as i32)) as u32));
    return reconn_after_assoc_timeout;
}

// source line 4530
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_set_peer_pmf_status(mut peer: *mut wlan_objmgr_peer, mut is_pmf_enabled: bool) {
    let mut peer_priv: *mut peer_mlme_priv_obj = ((wlan_objmgr_peer_get_comp_private_obj(peer, (0 as u32))) as *mut peer_mlme_priv_obj);
    if (!(!(peer_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:  peer mlme component object is NULL\0".as_ptr()) as *const u8), ((b"mlme_set_peer_pmf_status\0".as_ptr()) as *const u8));
        return;
    }
    (*(peer_priv)).is_pmf_enabled = is_pmf_enabled;
}

// source line 4544
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_get_peer_pmf_status(mut peer: *mut wlan_objmgr_peer) -> bool {
    let mut peer_priv: *mut peer_mlme_priv_obj = ((wlan_objmgr_peer_get_comp_private_obj(peer, (0 as u32))) as *mut peer_mlme_priv_obj);
    if (!(!(peer_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer mlme component object is NULL\0".as_ptr()) as *const u8), ((b"mlme_get_peer_pmf_status\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return (*(peer_priv)).is_pmf_enabled;
}

// source line 4558
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_get_opmode_from_vdev_id(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut opmode: u32 = (((18 as i32)) as u32);
    if (!(!(pdev).is_null())) {
        return opmode;
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_pdev(pdev, vdev_id, (((7 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        return opmode;
    }
    opmode = wlan_vdev_mlme_get_opmode(vdev);
    wlan_objmgr_vdev_release_ref(vdev, (((7 as i32)) as u32));
    return opmode;
}

// source line 4578
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_bssid_vdev_id(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8, mut bss_peer_mac: *mut qdf_mac_addr) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut status: u32 = 0 as u32;
    if (!(!(pdev).is_null())) {
        return (((4 as i32)) as u32);
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_pdev(pdev, vdev_id, (((7 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        return (((4 as i32)) as u32);
    }
    status = wlan_vdev_get_bss_peer_mac(vdev, bss_peer_mac);
    wlan_objmgr_vdev_release_ref(vdev, (((7 as i32)) as u32));
    return status;
}

// source line 4599
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_get_operation_chan_freq(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut chan_freq: u32 = (0 as u32);
    let mut chan: *mut wlan_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_channel);
    if (!(!(vdev).is_null())) {
        return chan_freq;
    }
    chan = wlan_vdev_get_active_channel(vdev);
    if !(chan).is_null() {
        chan_freq = (((*(chan)).ch_freq) as u32);
    }
    return chan_freq;
}

// source line 4614
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_get_operation_chan_freq_vdev_id(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8) -> u32 {
    let mut chan_freq: u32 = (0 as u32);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    if (!(!(pdev).is_null())) {
        return chan_freq;
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_pdev(pdev, vdev_id, (((7 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        return chan_freq;
    }
    chan_freq = wlan_get_operation_chan_freq(vdev);
    wlan_objmgr_vdev_release_ref(vdev, (((7 as i32)) as u32));
    return chan_freq;
}

// source line 4633
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_vdev_set_dot11mode(mut mac_mlme_cfg: *mut wlan_mlme_cfg, mut device_mode: u32, mut vdev_mlme: *mut vdev_mlme_obj) {
    let mut dot11_mode_indx: u8 = 0 as u8;
    let mut mld_addr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut vdev_dot11_mode: u32 = 0 as u32;
    let mut mac_dot11_mode: u32 = ((*(mac_mlme_cfg)).dot11_mode).vdev_type_dot11_mode;
    match ((device_mode) as i128) {
        2 | 7 => '__kf_sw_1: {
            dot11_mode_indx = (((4 as i32)) as u8);
            break '__kf_sw_1;
        },
        15 => '__kf_sw_1: {
            dot11_mode_indx = (((16 as i32)) as u8);
            break '__kf_sw_1;
        },
        16 => '__kf_sw_1: {
            dot11_mode_indx = (((8 as i32)) as u8);
            break '__kf_sw_1;
        },
        11 => '__kf_sw_1: {
            dot11_mode_indx = (((20 as i32)) as u8);
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            dot11_mode_indx = (((12 as i32)) as u8);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            dot11_mode_indx = (0 as u8);
            break '__kf_sw_1;
        },
    }
    vdev_dot11_mode = ((((mac_dot11_mode) >> ((((dot11_mode_indx) as i32)) as u32))) & ((((15 as i32)) as u32)));
    if ((((((device_mode) != ((((16 as i32)) as u32)))) && (((device_mode) != ((((11 as i32)) as u32)))))) && (((((vdev_dot11_mode) == ((0 as u32)))) || (((vdev_dot11_mode) == ((((4 as i32)) as u32))))))) {
        mld_addr = wlan_vdev_mlme_get_mldaddr((*(vdev_mlme)).vdev);
        if qdf_is_macaddr_zero(((((mld_addr) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
            vdev_dot11_mode = (((3 as i32)) as u32);
            ((*(vdev_mlme)).proto).vdev_dot11_mode = vdev_dot11_mode;
        }
    }
    __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev%d: dot11_mode %d\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(vdev_mlme)).vdev)) as i32), vdev_dot11_mode);
}

// source line 4680
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_is_open_wep_cipher(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8) -> bool {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut ucast_cipher: i32 = 0 as i32;
    let mut is_open_wep: bool = ((0 as i32)) != 0;
    if (!(!(pdev).is_null())) {
        return is_open_wep;
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_pdev(pdev, vdev_id, (((7 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        return is_open_wep;
    }
    ucast_cipher = wlan_crypto_get_param(vdev, (((1 as i32)) as u32));
    if (((((((((!((ucast_cipher) != 0))) || (((((ucast_cipher) & ((131072 as i32)))) == (ucast_cipher))))) || ((((ucast_cipher) & ((1 as i32)))) != 0))) || ((((ucast_cipher) & ((32768 as i32)))) != 0))) || ((((ucast_cipher) & ((65536 as i32)))) != 0)) {
        is_open_wep = ((1 as i32)) != 0;
    }
    wlan_objmgr_vdev_release_ref(vdev, (((7 as i32)) as u32));
    return is_open_wep;
}

// source line 4707
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_vdev_is_open_mode(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut ucast_cipher: i32 = wlan_crypto_get_param(vdev, (((1 as i32)) as u32));
    if (((!((ucast_cipher) != 0))) || (((((ucast_cipher) & ((131072 as i32)))) == (ucast_cipher)))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 4721
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_vdev_id_is_open_cipher(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8) -> bool {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut is_open: bool = ((0 as i32)) != 0;
    if (!(!(pdev).is_null())) {
        return is_open;
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_pdev(pdev, vdev_id, (((7 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        return is_open;
    }
    is_open = wlan_vdev_is_open_mode(vdev);
    wlan_objmgr_vdev_release_ref(vdev, (((7 as i32)) as u32));
    return is_open;
}

// source line 4739
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_vdev_id_is_11n_allowed(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8) -> bool {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut is_11n_allowed: bool = false;
    let mut ucast_cipher: i32 = 0 as i32;
    '__lbl_err: {
        is_11n_allowed = ((1 as i32)) != 0;
        if (!(!(pdev).is_null())) {
            return is_11n_allowed;
        }
        vdev = wlan_objmgr_get_vdev_by_id_from_pdev(pdev, vdev_id, (((7 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            return is_11n_allowed;
        }
        ucast_cipher = wlan_crypto_get_param(vdev, (((1 as i32)) as u32));
        if ((ucast_cipher) == (((1 as i32)).wrapping_neg())) {
            break '__lbl_err;
        }
        if (((((((((ucast_cipher) & ((2 as i32)))) != 0) || ((((ucast_cipher) & ((1 as i32)))) != 0))) || ((((ucast_cipher) & ((32768 as i32)))) != 0))) || ((((ucast_cipher) & ((65536 as i32)))) != 0)) {
            { let __old = ucast_cipher; let __nv = (__old & ((!((2 as i32))))); ucast_cipher = __nv; __nv };
            { let __old = ucast_cipher; let __nv = (__old & ((!((1 as i32))))); ucast_cipher = __nv; __nv };
            { let __old = ucast_cipher; let __nv = (__old & ((!((32768 as i32))))); ucast_cipher = __nv; __nv };
            { let __old = ucast_cipher; let __nv = (__old & ((!((65536 as i32))))); ucast_cipher = __nv; __nv };
            if (!((ucast_cipher) != 0)) {
                is_11n_allowed = ((0 as i32)) != 0;
            }
        }
    } // label: err
    wlan_objmgr_vdev_release_ref(vdev, (((7 as i32)) as u32));
    return is_11n_allowed;
    false
}

// source line 4775
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_is_vdev_id_up(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8) -> bool {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut is_up: bool = ((0 as i32)) != 0;
    if (!(!(pdev).is_null())) {
        return is_up;
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_pdev(pdev, vdev_id, (((7 as i32)) as u32));
    if !(vdev).is_null() {
        is_up = (((0 as u32)) == (wlan_vdev_is_up(vdev)));
        wlan_objmgr_vdev_release_ref(vdev, (((7 as i32)) as u32));
    }
    return is_up;
}

// source line 4795
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_get_op_chan_freq_info_vdev_id(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8, mut op_freq: *mut u32, mut freq_seg_0: *mut u32, mut ch_width: *mut u32) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut chan: *mut wlan_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_channel);
    let mut status: u32 = 0 as u32;
    '__lbl_rel_ref: {
        status = (((4 as i32)) as u32);
        (*(op_freq)) = (0 as u32);
        (*(freq_seg_0)) = (0 as u32);
        (*(ch_width)) = (0 as u32);
        if (!(!(pdev).is_null())) {
            return (((4 as i32)) as u32);
        }
        vdev = wlan_objmgr_get_vdev_by_id_from_pdev(pdev, vdev_id, (((7 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            break '__lbl_rel_ref;
        }
        if ((wlan_vdev_mlme_is_active(vdev)) != ((0 as u32))) {
            break '__lbl_rel_ref;
        }
        chan = wlan_vdev_get_active_channel(vdev);
        if (!(!(chan).is_null())) {
            break '__lbl_rel_ref;
        }
        status = wlan_mlme_get_sta_ch_width(vdev, ch_width, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32));
        if (((0 as u32)) != (status)) {
            (*(ch_width)) = (*(chan)).ch_width;
        }
        (*(op_freq)) = (((*(chan)).ch_freq) as u32);
        (*(freq_seg_0)) = (*(chan)).ch_cfreq1;
        status = (0 as u32);
    } // label: rel_ref
    wlan_objmgr_vdev_release_ref(vdev, (((7 as i32)) as u32));
    return status;
    0 as u32
}

// source line 4842
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_strip_ie(mut addn_ie: *mut u8, mut addn_ielen: *mut u16, mut eid: u8, mut size_of_len_field: u32, mut oui: *mut u8, mut oui_length: u8, mut extracted_ie: *mut u8, mut eid_max_len: u32) -> u32 {
    let mut tmp_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut tmp_len: u16 = (0 as u16);
    let mut left: i32 = (((*(addn_ielen))) as i32);
    let mut ptr: *mut u8 = addn_ie;
    let mut elem_id: u8 = 0 as u8;
    let mut elem_len: u16 = 0 as u16;
    let mut ie_len: u16 = 0 as u16;
    let mut extracted_ie_len: u16 = (0 as u16);
    if (!(!(addn_ie).is_null())) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"NULL addn_ie pointer\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (!((left) != 0)) {
        return (((4 as i32)) as u32);
    }
    tmp_buf = ((__qdf_mem_malloc(((left) as u64), ((b"wlan_strip_ie\0".as_ptr()) as *const u8), (((4861 as i32)) as u32))) as *mut u8);
    if (!(!(tmp_buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    if !(extracted_ie).is_null() {
        qdf_mem_zero(((extracted_ie) as *mut core::ffi::c_void), ((((eid_max_len).wrapping_add(size_of_len_field))).wrapping_add((((1 as i32)) as u32))));
    }
    '__kf_loop_1: while ((left) >= ((2 as i32))) {
        elem_id = (*(ptr).wrapping_offset(((0 as i32)) as isize));
        { let __old = left; let __nv = __old.wrapping_sub((1 as i32)); left = __nv; __nv };
        if ((size_of_len_field) == ((((2 as i32)) as u32))) {
            elem_len = (*(((((((ptr).wrapping_offset(((1 as i32)) as isize))) as *mut u8)) as *mut u16)));
            { let __old = left; let __nv = __old.wrapping_sub((2 as i32)); left = __nv; __nv };
        } else {
            elem_len = (((*(ptr).wrapping_offset(((1 as i32)) as isize))) as u16);
            { let __old = left; let __nv = __old.wrapping_sub((1 as i32)); left = __nv; __nv };
        }
        if ((((elem_len) as i32)) > (left)) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid IEs eid: %d elem_len: %d left: %d\0".as_ptr()) as *const u8), ((b"wlan_strip_ie\0".as_ptr()) as *const u8), ((elem_id) as i32), ((elem_len) as i32), left);
            __qdf_mem_free(((tmp_buf) as *mut core::ffi::c_void));
            return (((16 as i32)) as u32);
        }
        ie_len = ((((((((elem_len) as u32)).wrapping_add(size_of_len_field))).wrapping_add((((1 as i32)) as u32)))) as u16);
        if ((((((eid) as i32)) != (((elem_id) as i32)))) || (((!(oui).is_null()) && ((qdf_mem_cmp(((oui) as *const core::ffi::c_void), ((((((ptr).wrapping_offset((((size_of_len_field).wrapping_add((((1 as i32)) as u32)))) as isize))) as *mut u8)) as *const core::ffi::c_void), ((oui_length) as u64))) != 0)))) {
            qdf_mem_copy((((tmp_buf).wrapping_offset((((tmp_len) as i32)) as isize)) as *mut core::ffi::c_void), ((((((ptr).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), ((ie_len) as u32));
            { let __old = tmp_len; let __nv = __old.wrapping_add(((((ie_len) as i32)) as u16)); tmp_len = __nv; __nv };
        } else {
            if !(extracted_ie).is_null() {
                if ((((ie_len) as u32)) <= (((((((eid_max_len).wrapping_add(size_of_len_field))).wrapping_add((((1 as i32)) as u32)))).wrapping_sub(((extracted_ie_len) as u32))))) {
                    qdf_mem_copy((((extracted_ie).wrapping_offset((((extracted_ie_len) as i32)) as isize)) as *mut core::ffi::c_void), ((((((ptr).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), ((ie_len) as u32));
                    { let __old = extracted_ie_len; let __nv = __old.wrapping_add(((((ie_len) as i32)) as u16)); extracted_ie_len = __nv; __nv };
                } else {
                    qdf_mem_copy((((tmp_buf).wrapping_offset((((tmp_len) as i32)) as isize)) as *mut core::ffi::c_void), ((((((ptr).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), ((ie_len) as u32));
                    { let __old = tmp_len; let __nv = __old.wrapping_add(((((ie_len) as i32)) as u16)); tmp_len = __nv; __nv };
                }
            }
        }
        { let __old = left; let __nv = __old.wrapping_sub(((elem_len) as i32)); left = __nv; __nv };
        { let __old = ptr; let __nv = __old.wrapping_offset((((ie_len) as i32)) as isize); ptr = __nv; __nv };
    }
    qdf_mem_copy(((addn_ie) as *mut core::ffi::c_void), ((tmp_buf) as *const core::ffi::c_void), ((tmp_len) as u32));
    (*(addn_ielen)) = tmp_len;
    __qdf_mem_free(((tmp_buf) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 4922
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_is_channel_present_in_list(mut freq_lst: *mut u32, mut num_chan: u32, mut chan_freq: u32) -> bool {
    let mut i: i32 = (0 as i32);
    if (((!(!(freq_lst).is_null()))) || (((num_chan) == ((0 as u32))))) {
        return ((0 as i32)) != 0;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as u32)) < (num_chan))) && (((i) < ((100 as i32)))))) { break '__kf_loop_1; }
            if (((*(freq_lst).wrapping_offset((i) as isize))) == (chan_freq)) {
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 4940
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_roam_is_channel_valid(mut reg: *mut wlan_mlme_reg, mut chan_freq: u32) -> bool {
    let mut valid: bool = ((0 as i32)) != 0;
    let mut i: u32 = 0 as u32;
    let mut len: u32 = (*(reg)).valid_channel_list_num;
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (len))) { break '__kf_loop_1; }
            if wlan_reg_is_dsrc_freq((*((((&raw mut (*(reg)).valid_channel_freq_list)) as *mut u32)).wrapping_offset((i) as isize))) {
                continue '__kf_loop_1;
            }
            if ((chan_freq) == ((*((((&raw mut (*(reg)).valid_channel_freq_list)) as *mut u32)).wrapping_offset((i) as isize)))) {
                valid = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    return valid;
}

// source line 4960
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_get_cfg_max_tx_power(mut psoc: *mut wlan_objmgr_psoc, mut pdev: *mut wlan_objmgr_pdev, mut ch_freq: u32) -> i8 {
    let mut cfg_length: u32 = 0 as u32;
    let mut max_tx_pwr: i8 = 0 as i8;
    let mut country_info: *mut pwr_channel_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pwr_channel_info);
    let mut count: u8 = 0 as u8;
    let mut maxChannels: u8 = 0 as u8;
    let mut rem_length: i32 = 0 as i32;
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_psoc_ext_obj);
    '__lbl_error: {
        cfg_length = (0 as u32);
        max_tx_pwr = (0 as i8);
        country_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pwr_channel_info);
        count = (0 as u8);
        rem_length = (0 as i32);
        mlme_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_get_cfg_max_tx_power\0".as_ptr()) as *const u8), (((4972 as i32)) as u32));
        if (!(!(mlme_obj).is_null())) {
            return max_tx_pwr;
        }
        if wlan_reg_is_5ghz_ch_freq(ch_freq) {
            cfg_length = ((((((*(mlme_obj)).cfg).power).max_tx_power_5).len) as u32);
        } else {
            if wlan_reg_is_24ghz_ch_freq(ch_freq) {
                cfg_length = ((((((*(mlme_obj)).cfg).power).max_tx_power_24).len) as u32);
            } else {
                if wlan_reg_is_6ghz_chan_freq(((ch_freq) as u16)) {
                    return ((wlan_reg_get_channel_reg_power_for_freq(pdev, ch_freq)) as i8);
                } else {
                    return max_tx_pwr;
                }
            }
        }
        if (!((cfg_length) != 0)) {
            break '__lbl_error;
        }
        country_info = ((__qdf_mem_malloc(((cfg_length) as u64), ((b"wlan_get_cfg_max_tx_power\0".as_ptr()) as *const u8), (((4991 as i32)) as u32))) as *mut pwr_channel_info);
        if (!(!(country_info).is_null())) {
            break '__lbl_error;
        }
        if wlan_reg_is_5ghz_ch_freq(ch_freq) {
            if ((cfg_length) > ((((256 as i32)) as u32))) {
                break '__lbl_error;
            }
            qdf_mem_copy(((country_info) as *mut core::ffi::c_void), (((((&raw mut ((((*(mlme_obj)).cfg).power).max_tx_power_5).data)) as *mut u8)) as *const core::ffi::c_void), cfg_length);
        } else {
            if wlan_reg_is_24ghz_ch_freq(ch_freq) {
                if ((cfg_length) > ((((128 as i32)) as u32))) {
                    break '__lbl_error;
                }
                qdf_mem_copy(((country_info) as *mut core::ffi::c_void), (((((&raw mut ((((*(mlme_obj)).cfg).power).max_tx_power_24).data)) as *mut u8)) as *const core::ffi::c_void), cfg_length);
            }
        }
        rem_length = ((cfg_length) as i32);
        '__kf_loop_1: while ((((rem_length) as u64)) >= ((8u64))) {
            maxChannels = ((*(country_info).wrapping_offset((count) as isize))).num_chan;
            max_tx_pwr = ((*(country_info).wrapping_offset((count) as isize))).max_tx_pwr;
            { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
            { let __old = rem_length; let __nv = __old.wrapping_sub((((8u64)) as i32)); rem_length = __nv; __nv };
            if ((((ch_freq) >= (((*(country_info).wrapping_offset((count) as isize))).first_freq))) && (((ch_freq) < (((((*(country_info).wrapping_offset((count) as isize))).first_freq).wrapping_add(((maxChannels) as u32))))))) {
                break '__kf_loop_1;
            }
        }
    } // label: error
    if !(country_info).is_null() {
        __qdf_mem_free(((country_info) as *mut core::ffi::c_void));
    }
    return max_tx_pwr;
    0 as i8
}

// source line 5032
unsafe extern "C" fn mlme_roam_state_to_string(mut state: u32) -> *const u8 {
    match ((state) as i128) {
        1 => '__kf_sw_1: {
            return ((b"ROAM_INIT\0".as_ptr()) as *const u8);
        },
        0 => '__kf_sw_1: {
            return ((b"ROAM_DEINIT\0".as_ptr()) as *const u8);
        },
        2 => '__kf_sw_1: {
            return ((b"ROAM_RSO_ENABLED\0".as_ptr()) as *const u8);
        },
        3 => '__kf_sw_1: {
            return ((b"ROAM_RSO_STOPPED\0".as_ptr()) as *const u8);
        },
        4 => '__kf_sw_1: {
            return ((b"ROAMING_IN_PROG\0".as_ptr()) as *const u8);
        },
        5 => '__kf_sw_1: {
            return ((b"ROAM_SYNCH_IN_PROG\0".as_ptr()) as *const u8);
        },
        6 => '__kf_sw_1: {
            return ((b"MLO_ROAM_SYNCH_IN_PROG\0".as_ptr()) as *const u8);
        },
        _ => '__kf_sw_1: {
            return ((b"\0".as_ptr()) as *const u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *const u8)
}

// source line 5055
unsafe extern "C" fn mlme_print_roaming_state(mut vdev_id: u8, mut cur_state: u32, mut new_state: u32) {
    __qdf_trace_noop((((104 as i32)) as u32), ((b"CM_RSO: vdev%d: [%s(%d)] --> [%s(%d)]\0".as_ptr()) as *const u8), ((vdev_id) as i32), mlme_roam_state_to_string(cur_state), cur_state, mlme_roam_state_to_string(new_state), new_state);
}

// source line 5067
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_get_supplicant_disabled_roaming(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> bool {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    let mut value: bool = false;
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((67 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev object is NULL\0".as_ptr()) as *const u8), ((b"mlme_get_supplicant_disabled_roaming\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"mlme_get_supplicant_disabled_roaming\0".as_ptr()) as *const u8));
        wlan_objmgr_vdev_release_ref(vdev, (((67 as i32)) as u32));
        return ((0 as i32)) != 0;
    }
    value = (((*(mlme_priv)).mlme_roam).roam_cfg).supplicant_disabled_roaming;
    wlan_objmgr_vdev_release_ref(vdev, (((67 as i32)) as u32));
    return value;
}

// source line 5095
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_set_supplicant_disabled_roaming(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut val: bool) {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((67 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev object is NULL\0".as_ptr()) as *const u8), ((b"mlme_set_supplicant_disabled_roaming\0".as_ptr()) as *const u8));
        return;
    }
    mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"mlme_set_supplicant_disabled_roaming\0".as_ptr()) as *const u8));
        wlan_objmgr_vdev_release_ref(vdev, (((67 as i32)) as u32));
        return;
    }
    (((*(mlme_priv)).mlme_roam).roam_cfg).supplicant_disabled_roaming = val;
    wlan_objmgr_vdev_release_ref(vdev, (((67 as i32)) as u32));
}

// source line 5121
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_get_roam_trigger_bitmap(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    let mut roam_bitmap: u32 = 0 as u32;
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((67 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev object is NULL\0".as_ptr()) as *const u8), ((b"mlme_get_roam_trigger_bitmap\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"mlme_get_roam_trigger_bitmap\0".as_ptr()) as *const u8));
        wlan_objmgr_vdev_release_ref(vdev, (((67 as i32)) as u32));
        return (0 as u32);
    }
    roam_bitmap = (((*(mlme_priv)).mlme_roam).roam_cfg).roam_trigger_bitmap;
    wlan_objmgr_vdev_release_ref(vdev, (((67 as i32)) as u32));
    return roam_bitmap;
}

// source line 5148
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_set_roam_trigger_bitmap(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut val: u32) {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((67 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev object is NULL\0".as_ptr()) as *const u8), ((b"mlme_set_roam_trigger_bitmap\0".as_ptr()) as *const u8));
        return;
    }
    mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"mlme_set_roam_trigger_bitmap\0".as_ptr()) as *const u8));
        wlan_objmgr_vdev_release_ref(vdev, (((67 as i32)) as u32));
        return;
    }
    (((*(mlme_priv)).mlme_roam).roam_cfg).roam_trigger_bitmap = val;
    wlan_objmgr_vdev_release_ref(vdev, (((67 as i32)) as u32));
}

// source line 5173
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_get_rso_disabled_bitmap(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> u8 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    let mut bitmap: u8 = 0 as u8;
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((67 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev object is NULL\0".as_ptr()) as *const u8), ((b"mlme_get_rso_disabled_bitmap\0".as_ptr()) as *const u8));
        return (((255 as i32)) as u8);
    }
    mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"mlme_get_rso_disabled_bitmap\0".as_ptr()) as *const u8));
        wlan_objmgr_vdev_release_ref(vdev, (((67 as i32)) as u32));
        return (((255 as i32)) as u8);
    }
    bitmap = (((*(mlme_priv)).mlme_roam).roam_sm).rso_disabled_status_bitmap;
    __qdf_trace_noop((((31 as i32)) as u32), ((b"vdev[%d] bitmap[0x%x]\0".as_ptr()) as *const u8), ((vdev_id) as i32), (((((*(mlme_priv)).mlme_roam).roam_sm).rso_disabled_status_bitmap) as i32));
    wlan_objmgr_vdev_release_ref(vdev, (((67 as i32)) as u32));
    return bitmap;
}

// source line 5203
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_set_rso_disabled_bitmap(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut reqs: u32, mut clear: bool) {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    let mut rso_disabled_status_bitmap: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((67 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev object is NULL\0".as_ptr()) as *const u8), ((b"mlme_set_rso_disabled_bitmap\0".as_ptr()) as *const u8));
        return;
    }
    mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"mlme_set_rso_disabled_bitmap\0".as_ptr()) as *const u8));
        wlan_objmgr_vdev_release_ref(vdev, (((67 as i32)) as u32));
        return;
    }
    rso_disabled_status_bitmap = (((&raw mut (((*(mlme_priv)).mlme_roam).roam_sm).rso_disabled_status_bitmap)) as *mut u8);
    if clear {
        { let __lp = (rso_disabled_status_bitmap) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!(reqs))) as u8))); *__lp = __nv; __nv };
    } else {
        { let __lp = (rso_disabled_status_bitmap) as *mut u8; let __old = *__lp; let __nv = (__old | (((reqs) as u8))); *__lp = __nv; __nv };
    }
    __qdf_trace_noop((((31 as i32)) as u32), ((b"vdev[%d] bitmap[0x%x], reqs: %d, clear: %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), (((*(rso_disabled_status_bitmap))) as i32), reqs, ((clear) as i32));
    wlan_objmgr_vdev_release_ref(vdev, (((67 as i32)) as u32));
}

// source line 5239
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_clear_rso_disabled_bitmap(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((67 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev object is NULL\0".as_ptr()) as *const u8), ((b"mlme_clear_rso_disabled_bitmap\0".as_ptr()) as *const u8));
        return;
    }
    mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"mlme_clear_rso_disabled_bitmap\0".as_ptr()) as *const u8));
        wlan_objmgr_vdev_release_ref(vdev, (((67 as i32)) as u32));
        return;
    }
    (((*(mlme_priv)).mlme_roam).roam_sm).rso_disabled_status_bitmap = (0 as u8);
    wlan_objmgr_vdev_release_ref(vdev, (((67 as i32)) as u32));
}

// source line 5263
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_get_rso_pending_disable_req_bitmap(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> u8 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    let mut bitmap: u8 = 0 as u8;
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((67 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev object is NULL\0".as_ptr()) as *const u8), ((b"mlme_get_rso_pending_disable_req_bitmap\0".as_ptr()) as *const u8));
        return (0 as u8);
    }
    mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"mlme_get_rso_pending_disable_req_bitmap\0".as_ptr()) as *const u8));
        wlan_objmgr_vdev_release_ref(vdev, (((67 as i32)) as u32));
        return (0 as u8);
    }
    bitmap = (((*(mlme_priv)).mlme_roam).roam_sm).rso_pending_disable_req_bitmap;
    __qdf_trace_noop((((31 as i32)) as u32), ((b"vdev[%d] rso_disable req bitmap[0x%x]\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((bitmap) as i32));
    wlan_objmgr_vdev_release_ref(vdev, (((67 as i32)) as u32));
    return bitmap;
}

// source line 5294
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_set_rso_pending_disable_req_bitmap(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut reqs: u32, mut clear: bool) {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    let mut bitmap: u8 = 0 as u8;
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((67 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev object is NULL\0".as_ptr()) as *const u8), ((b"mlme_set_rso_pending_disable_req_bitmap\0".as_ptr()) as *const u8));
        return;
    }
    mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"mlme_set_rso_pending_disable_req_bitmap\0".as_ptr()) as *const u8));
        wlan_objmgr_vdev_release_ref(vdev, (((67 as i32)) as u32));
        return;
    }
    bitmap = (((*(mlme_priv)).mlme_roam).roam_sm).rso_pending_disable_req_bitmap;
    if clear {
        { let __old = bitmap; let __nv = (__old & ((((!(reqs))) as u8))); bitmap = __nv; __nv };
    } else {
        { let __old = bitmap; let __nv = (__old | (((reqs) as u8))); bitmap = __nv; __nv };
    }
    __qdf_trace_noop((((31 as i32)) as u32), ((b"vdev[%d] req bitmap[0x%x], reqs: %d, clear: %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((bitmap) as i32), reqs, ((clear) as i32));
    (((*(mlme_priv)).mlme_roam).roam_sm).rso_pending_disable_req_bitmap = bitmap;
    wlan_objmgr_vdev_release_ref(vdev, (((67 as i32)) as u32));
}

// source line 5332
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_clear_rso_pending_disable_req_bitmap(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((67 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev object is NULL\0".as_ptr()) as *const u8), ((b"mlme_clear_rso_pending_disable_req_bitmap\0".as_ptr()) as *const u8));
        return;
    }
    mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"mlme_clear_rso_pending_disable_req_bitmap\0".as_ptr()) as *const u8));
        wlan_objmgr_vdev_release_ref(vdev, (((67 as i32)) as u32));
        return;
    }
    (((*(mlme_priv)).mlme_roam).roam_sm).rso_pending_disable_req_bitmap = (0 as u8);
    wlan_objmgr_vdev_release_ref(vdev, (((67 as i32)) as u32));
}

// source line 5356
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_get_cfg_wlm_level(mut psoc: *mut wlan_objmgr_psoc, mut level: *mut u8) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"mlme_get_cfg_wlm_level\0".as_ptr()) as *const u8), (((5361 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(level)) = (((*(mlme_obj)).cfg).wlm_config).latency_level;
    return (0 as u32);
}

// source line 5370
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_get_cfg_wlm_reset(mut psoc: *mut wlan_objmgr_psoc, mut reset: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"mlme_get_cfg_wlm_reset\0".as_ptr()) as *const u8), (((5375 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(reset)) = (((*(mlme_obj)).cfg).wlm_config).latency_reset;
    return (0 as u32);
}

// source line 5385
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_get_roam_state(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    let mut roam_state: u32 = 0 as u32;
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((67 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        return (0 as u32);
    }
    mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"mlme_get_roam_state\0".as_ptr()) as *const u8));
        wlan_objmgr_vdev_release_ref(vdev, (((67 as i32)) as u32));
        return (0 as u32);
    }
    roam_state = (((*(mlme_priv)).mlme_roam).roam_sm).state;
    wlan_objmgr_vdev_release_ref(vdev, (((67 as i32)) as u32));
    return roam_state;
}

// source line 5410
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_set_roam_policy(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut roam_policy: u32) {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((67 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev%d: vdev object is NULL\0".as_ptr()) as *const u8), ((b"mlme_set_roam_policy\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return;
    }
    mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev%d: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"mlme_set_roam_policy\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        wlan_objmgr_vdev_release_ref(vdev, (((67 as i32)) as u32));
        return;
    }
    (((*(mlme_priv)).mlme_roam).roam_cfg).roam_policy = roam_policy;
    wlan_objmgr_vdev_release_ref(vdev, (((67 as i32)) as u32));
}

// source line 5435
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_get_roam_policy(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((67 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev%d: vdev object is NULL\0".as_ptr()) as *const u8), ((b"mlme_get_roam_policy\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (0 as u32);
    }
    mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev%d: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"mlme_get_roam_policy\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        wlan_objmgr_vdev_release_ref(vdev, (((67 as i32)) as u32));
        return (0 as u32);
    }
    wlan_objmgr_vdev_release_ref(vdev, (((67 as i32)) as u32));
    return (((*(mlme_priv)).mlme_roam).roam_cfg).roam_policy;
}

// source line 5460
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_set_roam_state(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut new_state: u32) {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((67 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev%d: vdev object is NULL\0".as_ptr()) as *const u8), ((b"mlme_set_roam_state\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return;
    }
    mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev%d: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"mlme_set_roam_state\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        wlan_objmgr_vdev_release_ref(vdev, (((67 as i32)) as u32));
        return;
    }
    mlme_print_roaming_state(vdev_id, (((*(mlme_priv)).mlme_roam).roam_sm).state, new_state);
    (((*(mlme_priv)).mlme_roam).roam_sm).state = new_state;
    wlan_objmgr_vdev_release_ref(vdev, (((67 as i32)) as u32));
}

// source line 5488
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_store_fw_scan_channels(mut psoc: *mut wlan_objmgr_psoc, mut chan_list: *mut sSirUpdateChan) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_psoc_ext_obj);
    let mut lfr: *mut wlan_mlme_lfr_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_lfr_cfg);
    let mut i: u16 = 0 as u16;
    mlme_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"mlme_store_fw_scan_channels\0".as_ptr()) as *const u8), (((5495 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get MLME Obj\0".as_ptr()) as *const u8), ((b"mlme_store_fw_scan_channels\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    lfr = (((&raw mut ((*(mlme_obj)).cfg).lfr)) as *mut wlan_mlme_lfr_cfg);
    qdf_mem_zero((((((&raw mut (*(lfr)).saved_freq_list)) as *mut fw_scan_channels)) as *mut core::ffi::c_void), (((412u64)) as u32));
    ((*(lfr)).saved_freq_list).num_channels = (*(chan_list)).numChan;
    {
        i = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(chan_list)).numChan) as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut ((*(lfr)).saved_freq_list).freq)) as *mut u32)).wrapping_offset((i) as isize)) = ((*((((&raw mut (*(chan_list)).chanParam)) as *mut sSirUpdateChanParam)).wrapping_offset((i) as isize))).freq;
        }
    }
    __qdf_trace_noop((((31 as i32)) as u32), ((b"ROAM: save %d channels\0".as_ptr()) as *const u8), (((*(chan_list)).numChan) as i32));
    return (0 as u32);
}

// source line 5513
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_get_fw_scan_channels(mut psoc: *mut wlan_objmgr_psoc, mut freq_list: *mut u32, mut saved_num_chan: *mut u8) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_psoc_ext_obj);
    let mut lfr: *mut wlan_mlme_lfr_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_lfr_cfg);
    let mut i: u16 = 0 as u16;
    if (!(!(freq_list).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ROAM: Freq list is NULL\0".as_ptr()) as *const u8), ((b"mlme_get_fw_scan_channels\0".as_ptr()) as *const u8));
        (*(saved_num_chan)) = (0 as u8);
        return (((16 as i32)) as u32);
    }
    mlme_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"mlme_get_fw_scan_channels\0".as_ptr()) as *const u8), (((5527 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get MLME Obj\0".as_ptr()) as *const u8), ((b"mlme_get_fw_scan_channels\0".as_ptr()) as *const u8));
        (*(saved_num_chan)) = (0 as u8);
        return (((16 as i32)) as u32);
    }
    lfr = (((&raw mut ((*(mlme_obj)).cfg).lfr)) as *mut wlan_mlme_lfr_cfg);
    (*(saved_num_chan)) = ((*(lfr)).saved_freq_list).num_channels;
    {
        i = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((((*(lfr)).saved_freq_list).num_channels) as i32)))) { break '__kf_loop_1; }
            (*(freq_list).wrapping_offset((i) as isize)) = (*((((&raw mut ((*(lfr)).saved_freq_list).freq)) as *mut u32)).wrapping_offset((i) as isize));
        }
    }
    return (0 as u32);
}

// source line 5544
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_mac_vdev_id(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8, mut self_mac: *mut qdf_mac_addr) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    if (!(!(pdev).is_null())) {
        return (((4 as i32)) as u32);
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_pdev(pdev, vdev_id, (((7 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        return (((4 as i32)) as u32);
    }
    qdf_mem_copy((((((&raw mut (*(self_mac)).bytes)) as *mut u8)) as *mut core::ffi::c_void), ((wlan_vdev_mlme_get_macaddr(vdev)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    wlan_objmgr_vdev_release_ref(vdev, (((7 as i32)) as u32));
    return (0 as u32);
}

// source line 5565
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_get_sap_ch_sw_info(mut vdev: *mut wlan_objmgr_vdev) -> *mut sap_ch_switch_info {
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    let mut opmode: u32 = (((18 as i32)) as u32);
    mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"wlan_get_sap_ch_sw_info\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_ch_switch_info);
    }
    opmode = wlan_vdev_mlme_get_opmode(vdev);
    if ((((opmode) != ((((1 as i32)) as u32)))) && (((opmode) != ((((3 as i32)) as u32))))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Cannot get ch_sw_info for mode %d\0".as_ptr()) as *const u8), ((b"wlan_get_sap_ch_sw_info\0".as_ptr()) as *const u8), opmode);
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_ch_switch_info);
    }
    return (((&raw mut ((*(mlme_priv)).mlme_ap).ch_switch_info)) as *mut sap_ch_switch_info);
}

// source line 5588
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_get_sap_user_config_freq(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    let mut opmode: u32 = (((18 as i32)) as u32);
    mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"wlan_get_sap_user_config_freq\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    opmode = wlan_vdev_mlme_get_opmode(vdev);
    if ((((opmode) != ((((1 as i32)) as u32)))) && (((opmode) != ((((3 as i32)) as u32))))) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"Cannot get user config freq for mode %d\0".as_ptr()) as *const u8), opmode);
        return (0 as u32);
    }
    return ((*(mlme_priv)).mlme_ap).user_config_sap_ch_freq;
}

// source line 5609
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_set_sap_user_config_freq(mut vdev: *mut wlan_objmgr_vdev, mut freq: u32) -> u32 {
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    let mut opmode: u32 = (((18 as i32)) as u32);
    mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"wlan_set_sap_user_config_freq\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    opmode = wlan_vdev_mlme_get_opmode(vdev);
    if ((((opmode) != ((((1 as i32)) as u32)))) && (((opmode) != ((((3 as i32)) as u32))))) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"Cannot set user config freq for mode %d\0".as_ptr()) as *const u8), opmode);
        return (((16 as i32)) as u32);
    }
    ((*(mlme_priv)).mlme_ap).user_config_sap_ch_freq = freq;
    return (0 as u32);
}

// source line 5633
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_get_tpc_update_required_for_sta(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    let mut opmode: u32 = 0 as u32;
    mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"wlan_get_tpc_update_required_for_sta\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    opmode = wlan_vdev_mlme_get_opmode(vdev);
    if ((((opmode) != ((((1 as i32)) as u32)))) && (((opmode) != ((((3 as i32)) as u32))))) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"Invalid opmode %d\0".as_ptr()) as *const u8), opmode);
        return ((0 as i32)) != 0;
    }
    return ((*(mlme_priv)).mlme_ap).update_required_scc_sta_power;
}

// source line 5654
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_set_tpc_update_required_for_sta(mut vdev: *mut wlan_objmgr_vdev, mut value: bool) -> u32 {
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    let mut opmode: u32 = 0 as u32;
    mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"wlan_set_tpc_update_required_for_sta\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    opmode = wlan_vdev_mlme_get_opmode(vdev);
    if ((((opmode) != ((((1 as i32)) as u32)))) && (((opmode) != ((((3 as i32)) as u32))))) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"Invalid mode %d\0".as_ptr()) as *const u8), opmode);
        {
            {
            }
        }
        return (((16 as i32)) as u32);
    }
    ((*(mlme_priv)).mlme_ap).update_required_scc_sta_power = value;
    __qdf_trace_noop((((104 as i32)) as u32), ((b"Set change scc power as %d\0".as_ptr()) as *const u8), ((value) as i32));
    return (0 as u32);
}

// source line 5678
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_sta_num_tx_chains(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut tx_chains: *mut u8) -> u32 {
    let mut dynamic_nss_chains_support: bool = false;
    let mut dynamic_cfg: *mut wlan_mlme_nss_chains = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_nss_chains);
    let mut operating_band: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut vdev_mlme: *mut vdev_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_obj);
    status = wlan_mlme_cfg_get_dynamic_nss_chains_support(psoc, (((&raw mut (dynamic_nss_chains_support))) as *mut bool));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get dynamic_nss_chains_support\0".as_ptr()) as *const u8), ((b"wlan_mlme_get_sta_num_tx_chains\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    vdev_mlme = ((wlan_objmgr_vdev_get_comp_private_obj(vdev, (0 as u32))) as *mut vdev_mlme_obj);
    if (!(!(vdev_mlme).is_null())) {
        {
            {
            }
        }
        return (0 as u32);
    }
    if dynamic_nss_chains_support {
        dynamic_cfg = mlme_get_dynamic_vdev_config(vdev);
        if (!(!(dynamic_cfg).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nss chain dynamic config NULL\0".as_ptr()) as *const u8), ((b"wlan_mlme_get_sta_num_tx_chains\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        operating_band = ucfg_cm_get_connected_band(vdev);
        match ((operating_band) as i128) {
            1 => '__kf_sw_1: {
                (*(tx_chains)) = (((*((((&raw mut (*(dynamic_cfg)).num_tx_chains)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as u8);
                break '__kf_sw_1;
            },
            2 => '__kf_sw_1: {
                (*(tx_chains)) = (((*((((&raw mut (*(dynamic_cfg)).num_tx_chains)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as u8);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Band %d Not 2G or 5G\0".as_ptr()) as *const u8), ((b"wlan_mlme_get_sta_num_tx_chains\0".as_ptr()) as *const u8), operating_band);
                return (((4 as i32)) as u32);
            },
        }
    }
    return (0 as u32);
}

// source line 5729
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_sta_tx_nss(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut tx_nss: *mut u8) -> u32 {
    let mut proto_generic_nss: u8 = 0 as u8;
    let mut dynamic_nss_chains_support: bool = false;
    let mut dynamic_cfg: *mut wlan_mlme_nss_chains = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_nss_chains);
    let mut operating_band: u32 = 0 as u32;
    let mut status: u32 = wlan_mlme_cfg_get_dynamic_nss_chains_support(psoc, (((&raw mut (dynamic_nss_chains_support))) as *mut bool));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get dynamic_nss_chains_support\0".as_ptr()) as *const u8), ((b"wlan_mlme_get_sta_tx_nss\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    proto_generic_nss = wlan_vdev_mlme_get_nss(vdev);
    if dynamic_nss_chains_support {
        dynamic_cfg = mlme_get_dynamic_vdev_config(vdev);
        if (!(!(dynamic_cfg).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nss chain dynamic config NULL\0".as_ptr()) as *const u8), ((b"wlan_mlme_get_sta_tx_nss\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        operating_band = ucfg_cm_get_connected_band(vdev);
        match ((operating_band) as i128) {
            1 => '__kf_sw_1: {
                (*(tx_nss)) = (((*((((&raw mut (*(dynamic_cfg)).tx_nss)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as u8);
                break '__kf_sw_1;
            },
            2 => '__kf_sw_1: {
                (*(tx_nss)) = (((*((((&raw mut (*(dynamic_cfg)).tx_nss)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as u8);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Band %d Not 2G or 5G\0".as_ptr()) as *const u8), ((b"wlan_mlme_get_sta_tx_nss\0".as_ptr()) as *const u8), operating_band);
                return (((4 as i32)) as u32);
            },
        }
        if (((((*(tx_nss))) as i32)) > (((proto_generic_nss) as i32))) {
            (*(tx_nss)) = proto_generic_nss;
        }
    } else {
        (*(tx_nss)) = proto_generic_nss;
    }
    return (0 as u32);
}

// source line 5776
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_sta_num_rx_chains(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut rx_chains: *mut u8) -> u32 {
    let mut dynamic_nss_chains_support: bool = false;
    let mut dynamic_cfg: *mut wlan_mlme_nss_chains = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_nss_chains);
    let mut operating_band: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut vdev_mlme: *mut vdev_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_obj);
    status = wlan_mlme_cfg_get_dynamic_nss_chains_support(psoc, (((&raw mut (dynamic_nss_chains_support))) as *mut bool));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get dynamic_nss_chains_support\0".as_ptr()) as *const u8), ((b"wlan_mlme_get_sta_num_rx_chains\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    vdev_mlme = ((wlan_objmgr_vdev_get_comp_private_obj(vdev, (0 as u32))) as *mut vdev_mlme_obj);
    if (!(!(vdev_mlme).is_null())) {
        {
            {
            }
        }
        return (0 as u32);
    }
    if dynamic_nss_chains_support {
        dynamic_cfg = mlme_get_dynamic_vdev_config(vdev);
        if (!(!(dynamic_cfg).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nss chain dynamic config NULL\0".as_ptr()) as *const u8), ((b"wlan_mlme_get_sta_num_rx_chains\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        operating_band = ucfg_cm_get_connected_band(vdev);
        match ((operating_band) as i128) {
            1 => '__kf_sw_1: {
                (*(rx_chains)) = (((*((((&raw mut (*(dynamic_cfg)).num_rx_chains)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as u8);
                break '__kf_sw_1;
            },
            2 => '__kf_sw_1: {
                (*(rx_chains)) = (((*((((&raw mut (*(dynamic_cfg)).num_rx_chains)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as u8);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Band %d Not 2G or 5G\0".as_ptr()) as *const u8), ((b"wlan_mlme_get_sta_num_rx_chains\0".as_ptr()) as *const u8), operating_band);
                return (((4 as i32)) as u32);
            },
        }
    }
    return (0 as u32);
}

// source line 5826
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_sta_rx_nss(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut rx_nss: *mut u8) -> u32 {
    let mut proto_generic_nss: u8 = 0 as u8;
    let mut dynamic_nss_chains_support: bool = false;
    let mut dynamic_cfg: *mut wlan_mlme_nss_chains = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_nss_chains);
    let mut operating_band: u32 = 0 as u32;
    let mut status: u32 = wlan_mlme_cfg_get_dynamic_nss_chains_support(psoc, (((&raw mut (dynamic_nss_chains_support))) as *mut bool));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get dynamic_nss_chains_support\0".as_ptr()) as *const u8), ((b"wlan_mlme_get_sta_rx_nss\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    proto_generic_nss = wlan_vdev_mlme_get_nss(vdev);
    if dynamic_nss_chains_support {
        dynamic_cfg = mlme_get_dynamic_vdev_config(vdev);
        if (!(!(dynamic_cfg).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nss chain dynamic config NULL\0".as_ptr()) as *const u8), ((b"wlan_mlme_get_sta_rx_nss\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        operating_band = ucfg_cm_get_connected_band(vdev);
        match ((operating_band) as i128) {
            1 => '__kf_sw_1: {
                (*(rx_nss)) = (((*((((&raw mut (*(dynamic_cfg)).rx_nss)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as u8);
                break '__kf_sw_1;
            },
            2 => '__kf_sw_1: {
                (*(rx_nss)) = (((*((((&raw mut (*(dynamic_cfg)).rx_nss)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as u8);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Band %d Not 2G or 5G\0".as_ptr()) as *const u8), ((b"wlan_mlme_get_sta_rx_nss\0".as_ptr()) as *const u8), operating_band);
                return (((4 as i32)) as u32);
            },
        }
        if (((((*(rx_nss))) as i32)) > (((proto_generic_nss) as i32))) {
            (*(rx_nss)) = proto_generic_nss;
        }
    } else {
        (*(rx_nss)) = proto_generic_nss;
    }
    return (0 as u32);
}

// source line 5875
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_peer_oper_mode_event(mut wmi_handle: *mut wmi_unified, mut event: *mut u8, mut len: u32, mut data: *mut peer_oper_mode_event) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_peer_oper_mode_event).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_peer_oper_mode_event).unwrap_unchecked())(wmi_handle, event, len, data);
    }
    return (((16 as i32)) as u32);
}

// source line 5887
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_peer_oper_mode_change_event_handler(mut scn: *mut core::ffi::c_void, mut event: *mut u8, mut len: u32) -> i32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut data: peer_oper_mode_event = { let mut __init: peer_oper_mode_event = core::mem::zeroed();
__init };
    let mut mlme_rx_ops: *mut wlan_mlme_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_rx_ops);
    let mut qdf_status: u32 = 0 as u32;
    psoc = target_if_get_psoc_from_scn_hdl(scn);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"mlme_peer_oper_mode_change_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"mlme_peer_oper_mode_change_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    qdf_status = wmi_extract_peer_oper_mode_event(wmi_handle, event, len, (((&raw mut (data))) as *mut peer_oper_mode_event));
    if (((0 as u32)) != (qdf_status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: parsing of event failed, %d\0".as_ptr()) as *const u8), ((b"mlme_peer_oper_mode_change_event_handler\0".as_ptr()) as *const u8), qdf_status);
        return ((22 as i32)).wrapping_neg();
    }
    mlme_rx_ops = mlme_get_rx_ops(psoc);
    if (((!(!(mlme_rx_ops).is_null()))) || ((!(((*(mlme_rx_ops)).peer_oper_mode_eventid).is_some())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No valid roam rx ops\0".as_ptr()) as *const u8), ((b"mlme_peer_oper_mode_change_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    qdf_status = (((*(mlme_rx_ops)).peer_oper_mode_eventid).unwrap_unchecked())(psoc, (((&raw mut (data))) as *mut peer_oper_mode_event));
    if (((0 as u32)) != (qdf_status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer_oper_mode_change_event Failed\0".as_ptr()) as *const u8), ((b"mlme_peer_oper_mode_change_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 5931
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_register_common_events(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut ret: u32 = 0 as u32;
    let mut handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(handle).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: handle is NULL\0".as_ptr()) as *const u8), ((b"wlan_mlme_register_common_events\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    ret = wmi_unified_register_event_handler(handle, (((275 as i32)) as u32), Some(mlme_peer_oper_mode_change_event_handler), (((2 as i32)) as u8));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi event(%u) registration failed, ret: %d\0".as_ptr()) as *const u8), ((b"wlan_mlme_register_common_events\0".as_ptr()) as *const u8), (275 as i32), ret);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 5956
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_send_csa_event_status_ind_cmd(mut vdev: *mut wlan_objmgr_vdev, mut csa_status: u8) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut tx_ops: *mut wlan_mlme_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_tx_ops);
    let mut mlme_priv: *mut wlan_mlme_psoc_ext_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_psoc_ext_obj);
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev_id %d psoc object is NULL\0".as_ptr()) as *const u8), ((b"wlan_mlme_send_csa_event_status_ind_cmd\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
        return (((16 as i32)) as u32);
    }
    mlme_priv = wlan_psoc_mlme_get_ext_hdl(psoc);
    if (!(!(mlme_priv).is_null())) {
        return (((16 as i32)) as u32);
    }
    tx_ops = (((&raw mut (*(mlme_priv)).mlme_tx_ops)) as *mut wlan_mlme_tx_ops);
    if (((!(!(tx_ops).is_null()))) || ((!(((*(tx_ops)).send_csa_event_status_ind).is_some())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: CSA no op defined\0".as_ptr()) as *const u8), ((b"wlan_mlme_send_csa_event_status_ind_cmd\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return (((*(tx_ops)).send_csa_event_status_ind).unwrap_unchecked())(vdev, csa_status);
}

// source line 5985
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_set_vdev_mac_id(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8, mut mac_id: u32) {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut vdev_mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    let mut old_mac_id: u8 = 0 as u8;
    '__lbl_rel_ref: {
        vdev = wlan_objmgr_get_vdev_by_id_from_pdev(pdev, vdev_id, (((7 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            return;
        }
        vdev_mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
        if (!(!(vdev_mlme_priv).is_null())) {
            qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d private object is NULL\0".as_ptr()) as *const u8), ((b"wlan_mlme_set_vdev_mac_id\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            break '__lbl_rel_ref;
        }
        old_mac_id = (((*(vdev_mlme_priv)).mac_id) as u8);
        (*(vdev_mlme_priv)).mac_id = mac_id;
        wlan_dp_notify_vdev_mac_id_migration(vdev, ((old_mac_id) as u32), mac_id);
    } // label: rel_ref
    wlan_objmgr_vdev_release_ref(vdev, (((7 as i32)) as u32));
}

// source line 6011
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_vdev_mac_id(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut vdev_mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    let mut mac_id: u32 = (((255 as i32)) as u32);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid VDEV\0".as_ptr()) as *const u8), ((b"wlan_mlme_get_vdev_mac_id\0".as_ptr()) as *const u8));
        return mac_id;
    }
    vdev_mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(vdev_mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d private object is NULL\0".as_ptr()) as *const u8), ((b"wlan_mlme_get_vdev_mac_id\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
        return mac_id;
    }
    return (*(vdev_mlme_priv)).mac_id;
}

// source line 6032
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_sap_psd_for_20mhz(mut vdev: *mut wlan_objmgr_vdev) -> u8 {
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    let mut opmode: u32 = (((18 as i32)) as u32);
    mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"wlan_mlme_get_sap_psd_for_20mhz\0".as_ptr()) as *const u8));
        return (0 as u8);
    }
    opmode = wlan_vdev_mlme_get_opmode(vdev);
    if ((opmode) != ((((1 as i32)) as u32))) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"Invalid opmode %d\0".as_ptr()) as *const u8), opmode);
        return (0 as u8);
    }
    return ((*(mlme_priv)).mlme_ap).psd_20mhz;
}

// source line 6053
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_set_sap_psd_for_20mhz(mut vdev: *mut wlan_objmgr_vdev, mut psd_power: u8) -> u32 {
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    let mut opmode: u32 = (((18 as i32)) as u32);
    mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"wlan_mlme_set_sap_psd_for_20mhz\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    opmode = wlan_vdev_mlme_get_opmode(vdev);
    if ((opmode) != ((((1 as i32)) as u32))) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"Invalid opmode %d\0".as_ptr()) as *const u8), opmode);
        return (((4 as i32)) as u32);
    }
    ((*(mlme_priv)).mlme_ap).psd_20mhz = psd_power;
    return (0 as u32);
}

// source line 6085
unsafe extern "C" fn wlan_peer_find_mld_peer_n_get_mac_info(mut psoc: *mut wlan_objmgr_psoc, mut obj: *mut core::ffi::c_void, mut args: *mut core::ffi::c_void) {
    let mut peer: *mut wlan_objmgr_peer = ((obj) as *mut wlan_objmgr_peer);
    let mut peer_mac_info: *mut peer_mac_addresses = ((args) as *mut peer_mac_addresses);
    let mut mld_mac: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut peer_mac: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut given_mac: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    mld_mac = wlan_peer_mlme_get_mldaddr(peer);
    peer_mac = wlan_peer_get_macaddr(peer);
    given_mac = (((&raw mut ((*(peer_mac_info)).mac).bytes)) as *mut u8);
    if (((!(!(mld_mac).is_null()))) || (((qdf_mem_cmp(((mld_mac) as *const core::ffi::c_void), ((given_mac) as *const core::ffi::c_void), (((6 as i32)) as u64))) != ((0 as i32))))) {
        return;
    }
    qdf_copy_macaddr((((&raw mut (*(peer_mac_info)).peer_mac)) as *mut qdf_mac_addr), ((((peer_mac) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
    qdf_copy_macaddr((((&raw mut (*(peer_mac_info)).peer_mld)) as *mut qdf_mac_addr), ((((mld_mac) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
}

// source line 6105
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_find_peer_and_get_mac_and_mld_addr(mut psoc: *mut wlan_objmgr_psoc, mut peer_mac_info: *mut peer_mac_addresses) -> u32 {
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut status: u32 = (0 as u32);
    peer = wlan_objmgr_get_peer_by_mac(psoc, (((&raw mut ((*(peer_mac_info)).mac).bytes)) as *mut u8), (((7 as i32)) as u32));
    if !(peer).is_null() {
        qdf_copy_macaddr((((&raw mut (*(peer_mac_info)).peer_mac)) as *mut qdf_mac_addr), ((((wlan_peer_get_macaddr(peer)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
        if !(wlan_peer_mlme_get_mldaddr(peer)).is_null() {
            qdf_copy_macaddr((((&raw mut (*(peer_mac_info)).peer_mld)) as *mut qdf_mac_addr), ((((wlan_peer_mlme_get_mldaddr(peer)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
        }
        wlan_objmgr_peer_release_ref(peer, (((7 as i32)) as u32));
        return status;
    }
    wlan_objmgr_iterate_obj_list(psoc, (((3 as i32)) as u32), Some(wlan_peer_find_mld_peer_n_get_mac_info), ((peer_mac_info) as *mut core::ffi::c_void), (0 as u8), (((7 as i32)) as u32));
    if qdf_is_macaddr_zero((((((&raw mut (*(peer_mac_info)).peer_mac)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer is null for mac:%pM\0".as_ptr()) as *const u8), ((b"wlan_find_peer_and_get_mac_and_mld_addr\0".as_ptr()) as *const u8), (((&raw mut ((*(peer_mac_info)).mac).bytes)) as *mut u8));
        return (((14 as i32)) as u32);
    }
    return status;
}

// source line 6141
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_set_p2p_device_mac_addr(mut vdev: *mut wlan_objmgr_vdev, mut mac_addr: *mut qdf_mac_addr) -> u32 {
    let mut vdev_mlme: *mut vdev_mlme_obj = wlan_vdev_mlme_get_cmpt_obj(vdev);
    if (!(!(vdev_mlme).is_null())) {
        return (((16 as i32)) as u32);
    }
    if (!(!(mac_addr).is_null())) {
        qdf_mem_set((((((&raw mut ((*(vdev_mlme)).p2p_dev_data).p2p_dev_addr)) as *mut qdf_mac_addr)) as *mut core::ffi::c_void), (((6 as i32)) as u32), (0 as u32));
    } else {
        qdf_copy_macaddr((((&raw mut ((*(vdev_mlme)).p2p_dev_data).p2p_dev_addr)) as *mut qdf_mac_addr), ((mac_addr) as *const qdf_mac_addr));
        __qdf_trace_noop((((104 as i32)) as u32), ((b"set mac_addr %pM\0".as_ptr()) as *const u8), (((&raw mut (((*(vdev_mlme)).p2p_dev_data).p2p_dev_addr).bytes)) as *mut u8));
    }
    return (0 as u32);
}

// source line 6164
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_get_p2p_device_mac_addr(mut vdev: *mut wlan_objmgr_vdev, mut mac_addr: *mut qdf_mac_addr) -> u32 {
    let mut vdev_mlme: *mut vdev_mlme_obj = wlan_vdev_mlme_get_cmpt_obj(vdev);
    if (!(!(vdev_mlme).is_null())) {
        return (((16 as i32)) as u32);
    }
    qdf_copy_macaddr(mac_addr, (((((&raw mut ((*(vdev_mlme)).p2p_dev_data).p2p_dev_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
    return (0 as u32);
}

// source line 6179
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_set_p2p_device_seq_num(mut vdev: *mut wlan_objmgr_vdev, mut seq_num: u16) -> u32 {
    let mut vdev_mlme: *mut vdev_mlme_obj = wlan_vdev_mlme_get_cmpt_obj(vdev);
    if (!(!(vdev_mlme).is_null())) {
        return (((16 as i32)) as u32);
    }
    ((*(vdev_mlme)).p2p_dev_data).seq_num = seq_num;
    return (0 as u32);
}

// source line 6192
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_get_p2p_device_seq_num(mut vdev: *mut wlan_objmgr_vdev) -> u16 {
    let mut vdev_mlme: *mut vdev_mlme_obj = wlan_vdev_mlme_get_cmpt_obj(vdev);
    if (!(!(vdev_mlme).is_null())) {
        return (0 as u16);
    }
    return ((*(vdev_mlme)).p2p_dev_data).seq_num;
}

// source line 6224
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_clear_peer_private_object_data(mut peer: *mut wlan_objmgr_peer) -> u32 {
    let mut peer_priv: *mut peer_mlme_priv_obj = ((wlan_objmgr_peer_get_comp_private_obj(peer, (0 as u32))) as *mut peer_mlme_priv_obj);
    if (!(!(peer_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer MLME component object is NULL\0".as_ptr()) as *const u8), ((b"mlme_clear_peer_private_object_data\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(peer_priv)).last_pn_valid = (0 as u8);
    (*(peer_priv)).last_pn = (0 as u64);
    (*(peer_priv)).rmf_pn_replays = (0 as u32);
    return (0 as u32);
}

