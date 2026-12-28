// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_nan_datapath
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_nan_datapath.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 61
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_nan_datapath_target_config(mut hdd_ctx: *mut hdd_context, mut tgt_cfg: *mut wma_tgt_cfg) {
    (*(hdd_ctx)).nan_datapath_enabled = (((((cfg_nan_get_datapath_enable((*(hdd_ctx)).psoc)) as i32)) != 0) && (((((*(tgt_cfg)).nan_datapath_enabled) as i32)) != 0));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"NAN Datapath Enable: %d (Host: %d FW: %d)\0".as_ptr()) as *const u8), (((*(hdd_ctx)).nan_datapath_enabled) as i32), ((cfg_nan_get_datapath_enable((*(hdd_ctx)).psoc)) as i32), (((*(tgt_cfg)).nan_datapath_enabled) as i32));
}

// source line 82
unsafe extern "C" fn hdd_close_ndi_adapter(mut hdd_ctx: *mut hdd_context, mut adapter: *mut hdd_adapter, mut value: bool) {
}

// source line 102
unsafe extern "C" fn hdd_close_ndi(mut adapter: *mut hdd_adapter) -> i32 {
    let mut errno: i32 = 0 as i32;
    let mut hdd_ctx: *mut hdd_context = (*(adapter)).hdd_ctx;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    if (((((11 as i32)) as u32)) != ((*(adapter)).device_mode)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Interface is not in NDI mode\0".as_ptr()) as *const u8), ((b"hdd_close_ndi\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    wlan_hdd_netif_queue_control(adapter, (((4 as i32)) as u32), (((1 as i32)) as u32));
    hdd_cancel_ip_notifier_work(adapter);
    hdd_adapter_deregister_fc(adapter);
    errno = hdd_vdev_destroy((*(adapter)).deflink);
    if (errno) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to destroy vdev: %d\0".as_ptr()) as *const u8), ((b"hdd_close_ndi\0".as_ptr()) as *const u8), errno);
    }
    (*(adapter)).is_virtual_iface = ((1 as i32)) != 0;
    hdd_close_ndi_adapter(hdd_ctx, adapter, ((1 as i32)) != 0);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 189
unsafe extern "C" fn hdd_is_ndp_allowed(mut hdd_ctx: *mut hdd_context) -> bool {
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut next_adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut dbgid: u32 = (((46 as i32)) as u32);
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut psoc: *mut wlan_objmgr_psoc = (*(hdd_ctx)).psoc;
    {
        { { { { { qdf_spin_lock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock), ((b"hdd_is_ndp_allowed\0".as_ptr()) as *const u8)); hdd_get_front_adapter_no_lock(hdd_ctx, (((&raw mut (adapter))) as *mut *mut hdd_adapter)) }; (if !(adapter).is_null() { { hdd_adapter_dev_hold_debug(adapter, dbgid); } } else { { (0 as i32); } }) }; hdd_get_next_adapter_no_lock(hdd_ctx, adapter, (((&raw mut (next_adapter))) as *mut *mut hdd_adapter)) }; (if !(next_adapter).is_null() { { hdd_adapter_dev_hold_debug(next_adapter, dbgid); } } else { { (0 as i32); } }) }; qdf_spin_unlock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock)) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { { { { qdf_spin_lock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock), ((b"hdd_is_ndp_allowed\0".as_ptr()) as *const u8)); { let __v: *mut hdd_adapter = next_adapter; adapter = __v; __v } }; hdd_get_next_adapter_no_lock(hdd_ctx, adapter, (((&raw mut (next_adapter))) as *mut *mut hdd_adapter)) }; hdd_validate_next_adapter((((&raw mut (adapter))) as *mut *mut hdd_adapter), (((&raw mut (next_adapter))) as *mut *mut hdd_adapter), dbgid) }; (if !(next_adapter).is_null() { { hdd_adapter_dev_hold_debug(next_adapter, dbgid); } } else { { (0 as i32); } }) }; qdf_spin_unlock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock)) }; }
            if !((!((!(!(adapter).is_null()))))) { break '__kf_loop_1; }
            {
                { { let __v: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info); link_info = __v; __v }; hdd_adapter_get_next_active_link_info(adapter, (((&raw mut (link_info))) as *mut *mut wlan_hdd_link_info)) };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { hdd_adapter_get_next_active_link_info(adapter, (((&raw mut (link_info))) as *mut *mut wlan_hdd_link_info)); }
                    if !((!((!(!(link_info).is_null()))))) { break '__kf_loop_2; }
                    match (((*(adapter)).device_mode) as i128) {
                        1 => '__kf_sw_3: {
                            if (((!(wlan_nan_is_sta_sap_nan_allowed((*(hdd_ctx)).psoc)))) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(link_info)).link_flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(link_info)).link_flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(link_info)).link_flags)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                                hdd_adapter_dev_put_debug(adapter, dbgid);
                                if !(next_adapter).is_null() {
                                    hdd_adapter_dev_put_debug(next_adapter, dbgid);
                                }
                                return ((0 as i32)) != 0;
                            }
                            break '__kf_sw_3;
                        },
                        3 => '__kf_sw_3: {
                            if (((!(ucfg_nan_is_sta_p2p_ndp_supported(psoc)))) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(link_info)).link_flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(link_info)).link_flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(link_info)).link_flags)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                                hdd_adapter_dev_put_debug(adapter, dbgid);
                                if !(next_adapter).is_null() {
                                    hdd_adapter_dev_put_debug(next_adapter, dbgid);
                                }
                                return ((0 as i32)) != 0;
                            }
                            break '__kf_sw_3;
                        },
                        2 => '__kf_sw_3: {
                            if (((!(ucfg_nan_is_sta_p2p_ndp_supported(psoc)))) && ((((((hdd_cm_is_vdev_associated(link_info)) as i32)) != 0) || ((((hdd_cm_is_connecting(link_info)) as i32)) != 0)))) {
                                hdd_adapter_dev_put_debug(adapter, dbgid);
                                if !(next_adapter).is_null() {
                                    hdd_adapter_dev_put_debug(next_adapter, dbgid);
                                }
                                return ((0 as i32)) != 0;
                            }
                            break '__kf_sw_3;
                        },
                        _ => '__kf_sw_3: {
                            break '__kf_sw_3;
                        },
                    }
                }
            }
            hdd_adapter_dev_put_debug(adapter, dbgid);
        }
    }
    return ((1 as i32)) != 0;
}

// source line 271
unsafe extern "C" fn hdd_ndi_select_valid_freq(mut hdd_ctx: *mut hdd_context, mut freq: *mut u32) -> u32 {
    static valid_freq: [u32; 3] = unsafe { { let mut __init: [u32; 3] = core::mem::zeroed();
__init[0] = (((5745 as i32)) as u32);
__init[1] = (((5220 as i32)) as u32);
__init[2] = (((2437 as i32)) as u32);
__init } };
    let mut i: u8 = 0 as u8;
    let mut cur_chan_list: *mut regulatory_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulatory_channel);
    let mut status: u32 = 0 as u32;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((3 as u64)))) { break '__kf_loop_1; }
            if wlan_reg_is_freq_enabled((*(hdd_ctx)).pdev, (*((((&raw const (valid_freq))) as *const u32)).wrapping_offset((i) as isize)), (0 as i32)) {
                (*(freq)) = (*((((&raw const (valid_freq))) as *const u32)).wrapping_offset((i) as isize));
                return (0 as u32);
            }
        }
    }
    cur_chan_list = ((__qdf_mem_malloc((3744 as u64), ((b"hdd_ndi_select_valid_freq\0".as_ptr()) as *const u8), (((290 as i32)) as u32))) as *mut regulatory_channel);
    if (!(!(cur_chan_list).is_null())) {
        return (((2 as i32)) as u32);
    }
    status = ucfg_reg_get_current_chan_list((*(hdd_ctx)).pdev, cur_chan_list);
    if (((0 as u32)) != (status)) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get the current channel list\0".as_ptr()) as *const u8), ((b"hdd_ndi_select_valid_freq\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        __qdf_mem_free(((cur_chan_list) as *mut core::ffi::c_void));
        return (((23 as i32)) as u32);
    }
    {
        i = (0 as u8);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((102 as i32)))) { break '__kf_loop_2; }
            if (((((((((*(cur_chan_list).wrapping_offset((i) as isize))).chan_flags) as u64)) & ((1 as u64)))) != 0) || ((((((((*(cur_chan_list).wrapping_offset((i) as isize))).chan_flags) as u64)) & ((8 as u64)))) != 0)) {
                continue '__kf_loop_2;
            }
            if wlan_reg_is_6ghz_chan_freq(((((*(cur_chan_list).wrapping_offset((i) as isize))).center_freq) as u16)) {
                continue '__kf_loop_2;
            }
            if wlan_reg_is_freq_enabled((*(hdd_ctx)).pdev, ((*(cur_chan_list).wrapping_offset((i) as isize))).center_freq, (0 as i32)) {
                (*(freq)) = ((*(cur_chan_list).wrapping_offset((i) as isize))).center_freq;
                __qdf_mem_free(((cur_chan_list) as *mut core::ffi::c_void));
                return (0 as u32);
            }
        }
    }
    __qdf_mem_free(((cur_chan_list) as *mut core::ffi::c_void));
    return (((16 as i32)) as u32);
}

// source line 340
unsafe extern "C" fn hdd_ndi_start_bss(mut adapter: *mut hdd_adapter) -> i32 {
    let mut status: u32 = 0 as u32;
    let mut dot11_cfg: bss_dot11_config = { let mut __init: bss_dot11_config = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
    let mut ndi_bss_cfg: start_bss_config = { let mut __init: start_bss_config = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
    let mut valid_freq: u32 = (0 as u32);
    let mut mac_handle: *mut opaque_mac_handle = hdd_adapter_get_mac_handle(adapter);
    let mut mac: *mut mac_context = MAC_CONTEXT(mac_handle);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    hdd_ctx = (*(adapter)).hdd_ctx;
    if (!(!(mac).is_null())) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"mac ctx NULL\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    status = hdd_ndi_select_valid_freq(hdd_ctx, (((&raw mut (valid_freq))) as *mut u32));
    if (!((((0 as u32)) == (status)))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to retrieve channel list for NAN\0".as_ptr()) as *const u8), ((b"hdd_ndi_start_bss\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    (dot11_cfg).vdev_id = (*((*(adapter)).deflink)).vdev_id;
    (dot11_cfg).bss_op_ch_freq = valid_freq;
    (dot11_cfg).phy_mode = (((1024 as i32)) as u32);
    if (!(wlan_vdev_id_is_open_cipher((*(mac)).pdev, (*((*(adapter)).deflink)).vdev_id))) {
        (dot11_cfg).privacy = (((1 as i32)) as u8);
    }
    sme_get_network_params(mac, (((&raw mut (dot11_cfg))) as *mut bss_dot11_config));
    (ndi_bss_cfg).vdev_id = (*((*(adapter)).deflink)).vdev_id;
    (ndi_bss_cfg).oper_ch_freq = (dot11_cfg).bss_op_ch_freq;
    (ndi_bss_cfg).nwType = (dot11_cfg).nw_type;
    (ndi_bss_cfg).dot11mode = (dot11_cfg).dot11_mode;
    if (core::ptr::read_unaligned(((&raw mut ((dot11_cfg).opr_rates).numRates)) as *const u8)) != 0 {
        qdf_mem_copy((((((&raw mut ((ndi_bss_cfg).operationalRateSet).rate)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((dot11_cfg).opr_rates).rate)) as *mut u8)) as *const core::ffi::c_void), ((core::ptr::read_unaligned(((&raw mut ((dot11_cfg).opr_rates).numRates)) as *const u8)) as u32));
        core::ptr::write_unaligned(((&raw mut ((ndi_bss_cfg).operationalRateSet).numRates)) as *mut u8, core::ptr::read_unaligned(((&raw mut ((dot11_cfg).opr_rates).numRates)) as *const u8));
    }
    if (core::ptr::read_unaligned(((&raw mut ((dot11_cfg).ext_rates).numRates)) as *const u8)) != 0 {
        qdf_mem_copy((((((&raw mut ((ndi_bss_cfg).extendedRateSet).rate)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((dot11_cfg).ext_rates).rate)) as *mut u8)) as *const core::ffi::c_void), ((core::ptr::read_unaligned(((&raw mut ((dot11_cfg).ext_rates).numRates)) as *const u8)) as u32));
        core::ptr::write_unaligned(((&raw mut ((ndi_bss_cfg).extendedRateSet).numRates)) as *mut u8, core::ptr::read_unaligned(((&raw mut ((dot11_cfg).ext_rates).numRates)) as *const u8));
    }
    status = sme_start_bss(mac_handle, (*((*(adapter)).deflink)).vdev_id, (((&raw mut (ndi_bss_cfg))) as *mut start_bss_config));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NDI sme_RoamConnect session %d failed with status %d -> NotConnected\0".as_ptr()) as *const u8), ((b"hdd_ndi_start_bss\0".as_ptr()) as *const u8), (((*((*(adapter)).deflink)).vdev_id) as i32), status);
        hdd_conn_set_connection_state(adapter, (0 as u32));
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 415
unsafe extern "C" fn hdd_get_random_nan_mac_addr(mut hdd_ctx: *mut hdd_context, mut mac_addr: *mut qdf_mac_addr) -> i32 {
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut pos: u8 = 0 as u8;
    let mut bit_pos: u8 = 0 as u8;
    let mut byte_pos: u8 = 0 as u8;
    let mut mask: u8 = 0 as u8;
    let mut i: u8 = 0 as u8;
    let mut attempts: u8 = 0 as u8;
    let mut max_attempt: u8 = (((16 as i32)) as u8);
    let mut found: bool = false;
    {
        attempts = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = attempts; let __nv = (__old).wrapping_add(1); attempts = __nv; __old }; }
            if !(((((attempts) as i32)) < (((max_attempt) as i32)))) { break '__kf_loop_1; }
            found = ((0 as i32)) != 0;
            adapter = hdd_get_adapter(hdd_ctx, (((11 as i32)) as u32));
            if !(adapter).is_null() {
                __qdf_trace_noop((((51 as i32)) as u32), ((b"NDI already exists, deriving next mac\0".as_ptr()) as *const u8));
                qdf_mem_copy(((mac_addr) as *mut core::ffi::c_void), (((((&raw mut (*(adapter)).mac_addr)) as *mut qdf_mac_addr)) as *const core::ffi::c_void), (((6u64)) as u32));
                qdf_get_random_bytes((((((&raw mut (pos))) as *mut u8)) as *mut core::ffi::c_void), (((1u64)) as i32));
                pos = (({ let __a: i32 = ((pos) as i32); let __b: i32 = (32 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as u8);
                bit_pos = (({ let __a: i32 = ((pos) as i32); let __b: i32 = (8 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as u8);
                byte_pos = (({ let __a: i32 = ((pos) as i32); let __b: i32 = (8 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u8);
                mask = (((((1 as i32)) << ((((bit_pos) as i32)) as u32))) as u8);
                { let __lp = ((((((&raw mut (*(mac_addr)).bytes)) as *mut u8)).wrapping_offset((((((byte_pos) as i32)).wrapping_add((1 as i32)))) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old ^ (((((mask) as i32)) as u8))); *__lp = __nv; __nv };
            } else {
                qdf_get_random_bytes(((mac_addr) as *mut core::ffi::c_void), (((6u64)) as i32));
                (*((((&raw mut (*(mac_addr)).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((2 as i32)) as u8);
                { let __lp = ((((((&raw mut (*(mac_addr)).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old & ((((254 as i32)) as u8))); *__lp = __nv; __nv };
            }
            {
                i = (0 as u8);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < ((*(hdd_ctx)).num_provisioned_addr))) { break '__kf_loop_2; }
                    if (!((qdf_mem_cmp((((((&raw mut ((*((((&raw mut (*(hdd_ctx)).provisioned_mac_addr)) as *mut qdf_mac_addr)).wrapping_offset((i) as isize))).bytes)) as *mut u8)) as *const core::ffi::c_void), ((mac_addr) as *const core::ffi::c_void), (6u64))) != 0)) {
                        found = ((1 as i32)) != 0;
                        break '__kf_loop_2;
                    }
                }
            }
            if found {
                continue '__kf_loop_1;
            }
            {
                i = (0 as u8);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < ((*(hdd_ctx)).num_derived_addr))) { break '__kf_loop_3; }
                    if (!((qdf_mem_cmp((((((&raw mut ((*((((&raw mut (*(hdd_ctx)).derived_mac_addr)) as *mut qdf_mac_addr)).wrapping_offset((i) as isize))).bytes)) as *mut u8)) as *const core::ffi::c_void), ((mac_addr) as *const core::ffi::c_void), (6u64))) != 0)) {
                        found = ((1 as i32)) != 0;
                        break '__kf_loop_3;
                    }
                }
            }
            if found {
                continue '__kf_loop_1;
            }
            adapter = hdd_get_adapter_by_macaddr(hdd_ctx, (((&raw mut (*(mac_addr)).bytes)) as *mut u8));
            if (!(!(adapter).is_null())) {
                return (0 as i32);
            }
        }
    }
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to get non-pre-existing mac address in %d attempts\0".as_ptr()) as *const u8), ((b"hdd_get_random_nan_mac_addr\0".as_ptr()) as *const u8), ((max_attempt) as i32));
    return ((22 as i32)).wrapping_neg();
}

// source line 487
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_ndp_event_handler(mut link_info: *mut wlan_hdd_link_info, mut roam_info: *mut csr_roam_info, mut roam_status: u32, mut roam_result: u32) {
    let mut success: bool = false;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut vdev: *mut wlan_objmgr_vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((82 as i32)) as u32), ((b"hdd_ndp_event_handler\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"hdd_ndp_event_handler\0".as_ptr()) as *const u8));
        return;
    }
    psoc = wlan_vdev_get_psoc(vdev);
    __hdd_objmgr_put_vdev_by_user(vdev, (((82 as i32)) as u32), ((b"hdd_ndp_event_handler\0".as_ptr()) as *const u8));
    if ((roam_status) == ((((43 as i32)) as u32))) {
        match ((roam_result) as i128) {
            20 => '__kf_sw_1: {
                success = (((((*(roam_info)).ndp).ndi_create_params).status) == ((0 as u32)));
                __qdf_trace_noop((((51 as i32)) as u32), ((b"posting ndi create status: %d (%s) to umac\0".as_ptr()) as *const u8), ((success) as i32), (if (((success) as i32)) != 0 { ((b"Success\0".as_ptr()) as *mut u8) } else { ((b"Failure\0".as_ptr()) as *mut u8) }));
                os_if_nan_post_ndi_create_rsp(psoc, (*(link_info)).vdev_id, success);
                return;
            },
            21 => '__kf_sw_1: {
                success = (((((*(roam_info)).ndp).ndi_create_params).status) == ((0 as u32)));
                __qdf_trace_noop((((51 as i32)) as u32), ((b"posting ndi delete status: %d (%s) to umac\0".as_ptr()) as *const u8), ((success) as i32), (if (((success) as i32)) != 0 { ((b"Success\0".as_ptr()) as *mut u8) } else { ((b"Failure\0".as_ptr()) as *mut u8) }));
                os_if_nan_post_ndi_delete_rsp(psoc, (*(link_info)).vdev_id, success);
                return;
            },
            _ => '__kf_sw_1: {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: in correct roam_result: %d\0".as_ptr()) as *const u8), ((b"hdd_ndp_event_handler\0".as_ptr()) as *const u8), roam_result);
                return;
            },
        }
    } else {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: in correct roam_status: %d\0".as_ptr()) as *const u8), ((b"hdd_ndp_event_handler\0".as_ptr()) as *const u8), roam_status);
        return;
    }
}

// source line 543
unsafe extern "C" fn __wlan_hdd_cfg80211_process_ndp_cmd(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut ret_val: i32 = 0 as i32;
    let mut hdd_ctx: *mut hdd_context = ((wiphy_priv(wiphy)) as *mut hdd_context);
    ret_val = __wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_cfg80211_process_ndp_cmd\0".as_ptr()) as *const u8));
    if (ret_val) != 0 {
        return ret_val;
    }
    if (((((5 as i32)) as u32)) == (hdd_get_conparam())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_process_ndp_cmd\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((1 as i32)).wrapping_neg();
    }
    if (!((*(hdd_ctx)).nan_datapath_enabled)) {
        __qdf_trace_noop_ret((((51 as i32)) as u32), ((b"NAN datapath is not enabled\0".as_ptr()) as *const u8));
        return ((1 as i32)).wrapping_neg();
    }
    return os_if_nan_process_ndp_cmd((*(hdd_ctx)).psoc, data, data_len, hdd_is_ndp_allowed(hdd_ctx), wdev);
}

// source line 579
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_process_ndp_cmd(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    return __wlan_hdd_cfg80211_process_ndp_cmd(wiphy, wdev, data, data_len);
}

// source line 590
unsafe extern "C" fn update_ndi_state(mut adapter: *mut hdd_adapter, mut state: u32) -> i32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut status: u32 = 0 as u32;
    vdev = __hdd_objmgr_get_vdev_by_user((*(adapter)).deflink, (((82 as i32)) as u32), ((b"update_ndi_state\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"update_ndi_state\0".as_ptr()) as *const u8));
        return (29 as i32);
    }
    status = os_if_nan_set_ndi_state(vdev, state);
    __hdd_objmgr_put_vdev_by_user(vdev, (((82 as i32)) as u32), ((b"update_ndi_state\0".as_ptr()) as *const u8));
    return ((status) as i32);
}

// source line 612
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_init_nan_data_mode(mut adapter: *mut hdd_adapter) -> i32 {
    let mut wlan_dev: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut status: u32 = 0 as u32;
    let mut ret_val: i32 = 0 as i32;
    let mut mac_handle: *mut opaque_mac_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut opaque_mac_handle);
    let mut bval: bool = false;
    let mut enable_sifs_burst: u8 = 0 as u8;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut rts_profile: u16 = 0 as u16;
    '__lbl_wext_unregister: {
        '__lbl_error_wmm_init: {
            wlan_dev = (*(adapter)).dev;
            hdd_ctx = (*(adapter)).hdd_ctx;
            bval = ((0 as i32)) != 0;
            enable_sifs_burst = (0 as u8);
            rts_profile = (0 as u16);
            status = hdd_adapter_fill_link_address(adapter);
            if (((0 as u32)) != (status)) {
                __qdf_trace_noop((((51 as i32)) as u32), ((b"Link address derive failed\0".as_ptr()) as *const u8));
                return qdf_status_to_os_return(status);
            }
            status = hdd_adapter_check_duplicate_session(adapter);
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Duplicate session is existing with same mac address\0".as_ptr()) as *const u8), ((b"hdd_init_nan_data_mode\0".as_ptr()) as *const u8));
                return qdf_status_to_os_return(status);
            }
            ret_val = hdd_vdev_create((*(adapter)).deflink);
            if (ret_val) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to create vdev: %d\0".as_ptr()) as *const u8), ((b"hdd_init_nan_data_mode\0".as_ptr()) as *const u8), ret_val);
                return ret_val;
            }
            mac_handle = (*(hdd_ctx)).mac_handle;
            status = ucfg_mlme_get_vht_enable2x2((*(hdd_ctx)).psoc, (((&raw mut (bval))) as *mut bool));
            if (!((((0 as u32)) == (status)))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to get vht_enable2x2\0".as_ptr()) as *const u8), ((b"hdd_init_nan_data_mode\0".as_ptr()) as *const u8));
            }
            sme_set_pdev_ht_vht_ies(mac_handle, bval);
            sme_set_vdev_ies_per_band(mac_handle, (*((*(adapter)).deflink)).vdev_id, (*(adapter)).device_mode);
            hdd_roam_profile_init((*(adapter)).deflink);
            hdd_register_wext(wlan_dev);
            vdev = __hdd_objmgr_get_vdev_by_user((*(adapter)).deflink, (((97 as i32)) as u32), ((b"hdd_init_nan_data_mode\0".as_ptr()) as *const u8));
            if (!(!(vdev).is_null())) {
                ret_val = ((11 as i32)).wrapping_neg();
                break '__lbl_wext_unregister;
            }
            status = hdd_wmm_adapter_init(adapter);
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hdd_wmm_adapter_init() failed, status %d\0".as_ptr()) as *const u8), ((b"hdd_init_nan_data_mode\0".as_ptr()) as *const u8), status);
                ret_val = ((11 as i32)).wrapping_neg();
                break '__lbl_error_wmm_init;
            }
            set_bit((((1 as i32)) as i64), (((((&raw mut (*(adapter)).event_flags)) as *mut u64)) as *mut u64));
            status = ucfg_get_enable_sifs_burst((*(hdd_ctx)).psoc, (((&raw mut (enable_sifs_burst))) as *mut u8));
            if (!((((0 as u32)) == (status)))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get sifs burst value, use default\0".as_ptr()) as *const u8), ((b"hdd_init_nan_data_mode\0".as_ptr()) as *const u8));
            }
            ret_val = wma_cli_set_command((((*((*(adapter)).deflink)).vdev_id) as i32), (48 as i32), ((enable_sifs_burst) as u32), (2 as i32));
            if (((0 as i32)) != (ret_val)) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_pdev_param_burst_enable set failed %d\0".as_ptr()) as *const u8), ((b"hdd_init_nan_data_mode\0".as_ptr()) as *const u8), ret_val);
            }
            status = ucfg_fwol_get_rts_profile((*(hdd_ctx)).psoc, (((&raw mut (rts_profile))) as *mut u16));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: FAILED TO GET RTSCTS Profile status:%d\0".as_ptr()) as *const u8), ((b"hdd_init_nan_data_mode\0".as_ptr()) as *const u8), status);
            }
            ret_val = sme_cli_set_command((((*((*(adapter)).deflink)).vdev_id) as i32), (44 as i32), ((rts_profile) as u32), (1 as i32));
            if (ret_val) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: FAILED TO SET RTSCTS Profile ret:%d\0".as_ptr()) as *const u8), ((b"hdd_init_nan_data_mode\0".as_ptr()) as *const u8), ret_val);
            }
            hdd_set_netdev_flags(adapter);
            hdd_tsf_auto_report_init(adapter);
            update_ndi_state(adapter, (0 as u32));
            __hdd_objmgr_put_vdev_by_user(vdev, (((97 as i32)) as u32), ((b"hdd_init_nan_data_mode\0".as_ptr()) as *const u8));
            return ret_val;
        } // label: error_wmm_init
        __hdd_objmgr_put_vdev_by_user(vdev, (((97 as i32)) as u32), ((b"hdd_init_nan_data_mode\0".as_ptr()) as *const u8));
    } // label: wext_unregister
    hdd_wext_unregister(wlan_dev, ((1 as i32)) != 0);
    {
        if (!((!((hdd_vdev_destroy((*(adapter)).deflink)) != 0)))) {
        }
    }
    return ret_val;
    0 as i32
}

// source line 719
unsafe extern "C" fn hdd_is_max_ndi_count_reached(mut hdd_ctx: *mut hdd_context) -> bool {
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut next_adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut ndi_adapter_count: u8 = (0 as u8);
    let mut status: u32 = 0 as u32;
    let mut max_ndi: u32 = 0 as u32;
    if (!(!(hdd_ctx).is_null())) {
        return ((1 as i32)) != 0;
    }
    {
        { { { { { qdf_spin_lock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock), ((b"hdd_is_max_ndi_count_reached\0".as_ptr()) as *const u8)); hdd_get_front_adapter_no_lock(hdd_ctx, (((&raw mut (adapter))) as *mut *mut hdd_adapter)) }; (if !(adapter).is_null() { { hdd_adapter_dev_hold_debug(adapter, (((47 as i32)) as u32)); } } else { { (0 as i32); } }) }; hdd_get_next_adapter_no_lock(hdd_ctx, adapter, (((&raw mut (next_adapter))) as *mut *mut hdd_adapter)) }; (if !(next_adapter).is_null() { { hdd_adapter_dev_hold_debug(next_adapter, (((47 as i32)) as u32)); } } else { { (0 as i32); } }) }; qdf_spin_unlock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock)) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { { { { qdf_spin_lock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock), ((b"hdd_is_max_ndi_count_reached\0".as_ptr()) as *const u8)); { let __v: *mut hdd_adapter = next_adapter; adapter = __v; __v } }; hdd_get_next_adapter_no_lock(hdd_ctx, adapter, (((&raw mut (next_adapter))) as *mut *mut hdd_adapter)) }; hdd_validate_next_adapter((((&raw mut (adapter))) as *mut *mut hdd_adapter), (((&raw mut (next_adapter))) as *mut *mut hdd_adapter), (((47 as i32)) as u32)) }; (if !(next_adapter).is_null() { { hdd_adapter_dev_hold_debug(next_adapter, (((47 as i32)) as u32)); } } else { { (0 as i32); } }) }; qdf_spin_unlock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock)) }; }
            if !((!((!(!(adapter).is_null()))))) { break '__kf_loop_1; }
            if (((*(adapter)).device_mode) == ((((11 as i32)) as u32))) {
                { let __old = ndi_adapter_count; let __nv = (__old).wrapping_add(1); ndi_adapter_count = __nv; __old };
            }
            hdd_adapter_dev_put_debug(adapter, (((47 as i32)) as u32));
        }
    }
    status = cfg_nan_get_max_ndi((*(hdd_ctx)).psoc, (((&raw mut (max_ndi))) as *mut u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:  Unable to fetch Max NDI\0".as_ptr()) as *const u8), ((b"hdd_is_max_ndi_count_reached\0".as_ptr()) as *const u8));
        return ((1 as i32)) != 0;
    }
    if ((((ndi_adapter_count) as u32)) >= (max_ndi)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Can't allow more than %d NDI adapters\0".as_ptr()) as *const u8), ((b"hdd_is_max_ndi_count_reached\0".as_ptr()) as *const u8), max_ndi);
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 751
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_ndi_open(mut iface_name: *const u8, mut is_add_virtual_iface: bool) -> i32 {
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut random_ndi_mac: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut hdd_ctx: *mut hdd_context = ((__cds_get_context((((51 as i32)) as u32), ((b"hdd_ndi_open\0".as_ptr()) as *const u8))) as *mut hdd_context);
    let mut ndi_mac_addr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut params: hdd_adapter_create_param = { let mut __init: hdd_adapter_create_param = core::mem::zeroed();
hdd_adapter_create_param::__bf_set_only_wdev_register(&raw mut __init, (0 as u32));
__init };
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    if hdd_is_max_ndi_count_reached(hdd_ctx) {
        return ((22 as i32)).wrapping_neg();
    }
    hdd_adapter_create_param::__bf_set_is_add_virtual_iface((((&raw mut (params))) as *mut hdd_adapter_create_param), ((is_add_virtual_iface) as u32));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"is_add_virtual_iface %d\0".as_ptr()) as *const u8), ((is_add_virtual_iface) as i32));
    if cfg_nan_get_ndi_mac_randomize((*(hdd_ctx)).psoc) {
        if (hdd_get_random_nan_mac_addr(hdd_ctx, (((&raw mut (random_ndi_mac))) as *mut qdf_mac_addr))) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: get random mac address failed\0".as_ptr()) as *const u8), ((b"hdd_ndi_open\0".as_ptr()) as *const u8));
            return ((14 as i32)).wrapping_neg();
        }
        ndi_mac_addr = (((((((&raw mut (random_ndi_mac).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8);
    } else {
        ndi_mac_addr = wlan_hdd_get_intf_addr(hdd_ctx, (((11 as i32)) as u32));
        if (!(!(ndi_mac_addr).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: get intf address failed\0".as_ptr()) as *const u8), ((b"hdd_ndi_open\0".as_ptr()) as *const u8));
            return ((14 as i32)).wrapping_neg();
        }
    }
    hdd_adapter_create_param::__bf_set_is_add_virtual_iface((((&raw mut (params))) as *mut hdd_adapter_create_param), (((1 as i32)) as u32));
    adapter = hdd_open_adapter(hdd_ctx, (((11 as i32)) as u8), iface_name, ndi_mac_addr, (0 as u8), ((1 as i32)) != 0, (((&raw mut (params))) as *mut hdd_adapter_create_param));
    if (!(!(adapter).is_null())) {
        if (!(cfg_nan_get_ndi_mac_randomize((*(hdd_ctx)).psoc))) {
            wlan_hdd_release_intf_addr(hdd_ctx, ndi_mac_addr);
        }
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hdd_open_adapter failed\0".as_ptr()) as *const u8), ((b"hdd_ndi_open\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 799
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_ndi_set_mode(mut iface_name: *const u8) -> i32 {
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = ((__cds_get_context((((51 as i32)) as u32), ((b"hdd_ndi_set_mode\0".as_ptr()) as *const u8))) as *mut hdd_context);
    let mut random_ndi_mac: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut ndi_mac_addr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    if hdd_is_max_ndi_count_reached(hdd_ctx) {
        return ((22 as i32)).wrapping_neg();
    }
    adapter = hdd_get_adapter_by_iface_name(hdd_ctx, iface_name);
    if (!(!(adapter).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: adapter is null\0".as_ptr()) as *const u8), ((b"hdd_ndi_set_mode\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if cfg_nan_get_ndi_mac_randomize((*(hdd_ctx)).psoc) {
        if (hdd_get_random_nan_mac_addr(hdd_ctx, (((&raw mut (random_ndi_mac))) as *mut qdf_mac_addr))) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: get random mac address failed\0".as_ptr()) as *const u8), ((b"hdd_ndi_set_mode\0".as_ptr()) as *const u8));
            return ((14 as i32)).wrapping_neg();
        }
        ndi_mac_addr = (((((((&raw mut (random_ndi_mac).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8);
        ucfg_dp_update_intf_mac((*(hdd_ctx)).psoc, (((&raw mut (*(adapter)).mac_addr)) as *mut qdf_mac_addr), ((ndi_mac_addr) as *mut qdf_mac_addr), (*((*(adapter)).deflink)).vdev);
        hdd_update_dynamic_mac(hdd_ctx, (((&raw mut (*(adapter)).mac_addr)) as *mut qdf_mac_addr), ((ndi_mac_addr) as *mut qdf_mac_addr));
        qdf_mem_copy((((((&raw mut (*(adapter)).mac_addr)) as *mut qdf_mac_addr)) as *mut core::ffi::c_void), ((ndi_mac_addr) as *const core::ffi::c_void), (((6 as i32)) as u32));
        qdf_net_update_net_device_dev_addr((*(adapter)).dev, ((ndi_mac_addr) as *const core::ffi::c_void), (((6 as i32)) as u64));
    }
    (*(adapter)).device_mode = (((11 as i32)) as u32);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Created NDI with device mode:%d and iface_name:%s\0".as_ptr()) as *const u8), (*(adapter)).device_mode, iface_name);
    return (0 as i32);
}

// source line 840
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_ndi_start(mut iface_name: *const u8, mut transaction_id: u16) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    '__lbl_err_handler: {
        hdd_ctx = ((__cds_get_context((((51 as i32)) as u32), ((b"hdd_ndi_start\0".as_ptr()) as *const u8))) as *mut hdd_context);
        __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        if (!(!(hdd_ctx).is_null())) {
            return ((22 as i32)).wrapping_neg();
        }
        adapter = hdd_get_adapter_by_iface_name(hdd_ctx, iface_name);
        if (!(!(adapter).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: adapter is null\0".as_ptr()) as *const u8), ((b"hdd_ndi_start\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        status = ((hdd_init_nan_data_mode(adapter)) as u32);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to init nan data intf, status :%d\0".as_ptr()) as *const u8), ((b"hdd_ndi_start\0".as_ptr()) as *const u8), status);
            ret = ((14 as i32)).wrapping_neg();
            break '__lbl_err_handler;
        }
        vdev = __hdd_objmgr_get_vdev_by_user((*(adapter)).deflink, (((82 as i32)) as u32), ((b"hdd_ndi_start\0".as_ptr()) as *const u8));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"hdd_ndi_start\0".as_ptr()) as *const u8));
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_err_handler;
        }
        hdd_cstats_log_ndi_create_req_evt(vdev, transaction_id);
        ucfg_nan_set_ndp_create_transaction_id(vdev, transaction_id);
        __ucfg_nan_set_ndi_state(vdev, (0 as i32), ((b"hdd_ndi_start\0".as_ptr()) as *const u8));
        __hdd_objmgr_put_vdev_by_user(vdev, (((82 as i32)) as u32), ((b"hdd_ndi_start\0".as_ptr()) as *const u8));
        if (hdd_ndi_start_bss(adapter)) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NDI start bss failed\0".as_ptr()) as *const u8), ((b"hdd_ndi_start\0".as_ptr()) as *const u8));
            ret = ((14 as i32)).wrapping_neg();
            break '__lbl_err_handler;
        }
        hdd_create_adapter_sysfs_files(adapter);
        __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
        return (0 as i32);
    } // label: err_handler
    hdd_close_ndi(adapter);
    return ret;
    0 as i32
}

// source line 901
unsafe extern "C" fn hdd_delete_ndi_intf(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev) -> i32 {
    let mut dev: *mut net_device = (*(wdev)).netdev;
    let mut hdd_ctx: *mut hdd_context = ((wiphy_priv(wiphy)) as *mut hdd_context);
    let mut adapter: *mut hdd_adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter(%s)\0".as_ptr()) as *const u8), (((&raw mut (*(dev)).name)) as *mut u8));
    wlan_hdd_release_intf_addr(hdd_ctx, (((&raw mut ((*(adapter)).mac_addr).bytes)) as *mut u8));
    hdd_stop_adapter(hdd_ctx, adapter);
    hdd_deinit_adapter(hdd_ctx, adapter, ((1 as i32)) != 0);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 934
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_ndi_delete(mut vdev_id: u8, mut iface_name: *const u8, mut transaction_id: u16) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut sta_ctx: *mut hdd_station_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_ctx);
    let mut hdd_ctx: *mut hdd_context = ((__cds_get_context((((51 as i32)) as u32), ((b"hdd_ndi_delete\0".as_ptr()) as *const u8))) as *mut hdd_context);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    if (!(!(hdd_ctx).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    link_info = hdd_get_link_info_by_vdev(hdd_ctx, ((vdev_id) as u32));
    if (((!(!(link_info).is_null()))) || ((!((((*((*(link_info)).adapter)).device_mode) == ((((11 as i32)) as u32))))))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NAN data interface %s is not available\0".as_ptr()) as *const u8), ((b"hdd_ndi_delete\0".as_ptr()) as *const u8), iface_name);
        return ((22 as i32)).wrapping_neg();
    }
    adapter = (*(link_info)).adapter;
    sta_ctx = (((&raw mut ((*(link_info)).session).station)) as *mut hdd_station_ctx);
    vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((82 as i32)) as u32), ((b"hdd_ndi_delete\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"hdd_ndi_delete\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    os_if_nan_set_ndp_delete_transaction_id(vdev, transaction_id);
    os_if_nan_set_ndi_state(vdev, (((2 as i32)) as u32));
    hdd_cstats_log_ndi_delete_req_evt(vdev, transaction_id);
    __hdd_objmgr_put_vdev_by_user(vdev, (((82 as i32)) as u32), ((b"hdd_ndi_delete\0".as_ptr()) as *const u8));
    (*(adapter)).is_virtual_iface = ((1 as i32)) != 0;
    ret = hdd_delete_ndi_intf((*(hdd_ctx)).wiphy, (((&raw mut (*(adapter)).wdev)) as *mut wireless_dev));
    return ret;
}

// source line 982
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_ndi_drv_ndi_create_rsp_handler(mut vdev_id: u8, mut ndi_rsp: *mut nan_datapath_inf_create_rsp) {
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut sta_ctx: *mut hdd_station_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_ctx);
    let mut roam_info: *mut csr_roam_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut csr_roam_info);
    let mut ndp_inactivity_timeout: u16 = 0 as u16;
    let mut ndp_keep_alive_period: u16 = 0 as u16;
    let mut bc_mac_addr: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut setparam: [dev_set_param; 2] = core::mem::zeroed::<[dev_set_param; 2]>();
    let mut index: u8 = 0 as u8;
    let mut status: u32 = 0 as u32;
    '__lbl_error: {
        ndp_inactivity_timeout = (0 as u16);
        bc_mac_addr = { let mut __init: qdf_mac_addr = core::mem::zeroed();
__init.bytes[0] = (((255 as i32)) as u8);
__init.bytes[1] = (((255 as i32)) as u8);
__init.bytes[2] = (((255 as i32)) as u8);
__init.bytes[3] = (((255 as i32)) as u8);
__init.bytes[4] = (((255 as i32)) as u8);
__init.bytes[5] = (((255 as i32)) as u8);
__init };
        setparam = core::mem::zeroed::<[dev_set_param; 2]>();
        index = (0 as u8);
        hdd_ctx = ((__cds_get_context((((51 as i32)) as u32), ((b"hdd_ndi_drv_ndi_create_rsp_handler\0".as_ptr()) as *const u8))) as *mut hdd_context);
        if (!(!(hdd_ctx).is_null())) {
            return;
        }
        link_info = hdd_get_link_info_by_vdev(hdd_ctx, ((vdev_id) as u32));
        if (!(!(link_info).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev\0".as_ptr()) as *const u8), ((b"hdd_ndi_drv_ndi_create_rsp_handler\0".as_ptr()) as *const u8));
            return;
        }
        sta_ctx = (((&raw mut ((*(link_info)).session).station)) as *mut hdd_station_ctx);
        adapter = (*(link_info)).adapter;
        roam_info = ((__qdf_mem_malloc((384u64), ((b"hdd_ndi_drv_ndi_create_rsp_handler\0".as_ptr()) as *const u8), (((1011 as i32)) as u32))) as *mut csr_roam_info);
        if (!(!(roam_info).is_null())) {
            return;
        }
        if (((*(ndi_rsp)).status) == ((0 as u32))) {
            qdf_trace_msg((((51 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: NDI interface successfully created\0".as_ptr()) as *const u8), ((b"hdd_ndi_drv_ndi_create_rsp_handler\0".as_ptr()) as *const u8));
            vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((82 as i32)) as u32), ((b"hdd_ndi_drv_ndi_create_rsp_handler\0".as_ptr()) as *const u8));
            if (!(!(vdev).is_null())) {
                __qdf_mem_free(((roam_info) as *mut core::ffi::c_void));
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"hdd_ndi_drv_ndi_create_rsp_handler\0".as_ptr()) as *const u8));
                return;
            }
            os_if_nan_set_ndp_create_transaction_id(vdev, (0 as u16));
            os_if_nan_set_ndi_state(vdev, (((1 as i32)) as u32));
            __hdd_objmgr_put_vdev_by_user(vdev, (((82 as i32)) as u32), ((b"hdd_ndi_drv_ndi_create_rsp_handler\0".as_ptr()) as *const u8));
            wlan_hdd_netif_queue_control(adapter, (((5 as i32)) as u32), (((1 as i32)) as u32));
            if (((0 as u32)) != (cfg_nan_get_ndp_inactivity_timeout((*(hdd_ctx)).psoc, (((&raw mut (ndp_inactivity_timeout))) as *mut u16)))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to fetch inactivity timeout value\0".as_ptr()) as *const u8), ((b"hdd_ndi_drv_ndi_create_rsp_handler\0".as_ptr()) as *const u8));
            }
            status = mlme_check_index_setparam((((&raw mut (setparam))) as *mut dev_set_param), (((151 as i32)) as u32), ((ndp_inactivity_timeout) as u32), { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }, (((2 as i32)) as u8));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed at wmi_vdev_param_ndp_inactivity_timeout\0".as_ptr()) as *const u8), ((b"hdd_ndi_drv_ndi_create_rsp_handler\0".as_ptr()) as *const u8));
                break '__lbl_error;
            }
            if (((0 as u32)) == (cfg_nan_get_ndp_keepalive_period((*(hdd_ctx)).psoc, (((&raw mut (ndp_keep_alive_period))) as *mut u16)))) {
                status = mlme_check_index_setparam((((&raw mut (setparam))) as *mut dev_set_param), (((155 as i32)) as u32), ((ndp_keep_alive_period) as u32), { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }, (((2 as i32)) as u8));
                if (((0 as u32)) != (status)) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed at wmi_vdev_param_ndp_keepalive_timeout\0".as_ptr()) as *const u8), ((b"hdd_ndi_drv_ndi_create_rsp_handler\0".as_ptr()) as *const u8));
                    break '__lbl_error;
                }
            }
            status = sme_send_multi_pdev_vdev_set_params((((1 as i32)) as u32), (*(link_info)).vdev_id, (((&raw mut (setparam))) as *mut dev_set_param), index);
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to send vdev set params\0".as_ptr()) as *const u8), ((b"hdd_ndi_drv_ndi_create_rsp_handler\0".as_ptr()) as *const u8));
            }
        } else {
            qdf_trace_msg((((51 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: NDI interface creation failed with reason %d\0".as_ptr()) as *const u8), ((b"hdd_ndi_drv_ndi_create_rsp_handler\0".as_ptr()) as *const u8), (*(ndi_rsp)).reason);
        }
        hdd_cstats_log_ndi_create_resp_evt(link_info, ndi_rsp);
        hdd_save_peer(sta_ctx, (((&raw mut (bc_mac_addr))) as *mut qdf_mac_addr));
        qdf_copy_macaddr((((&raw mut (*(roam_info)).bssid)) as *mut qdf_mac_addr), (((((&raw mut (bc_mac_addr))) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
        hdd_roam_register_sta(link_info, (((&raw mut (*(roam_info)).bssid)) as *mut qdf_mac_addr), (*(roam_info)).fAuthRequired);
    } // label: error
    __qdf_mem_free(((roam_info) as *mut core::ffi::c_void));
}

// source line 1080
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_ndi_close(mut vdev_id: u8) {
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    hdd_ctx = ((__cds_get_context((((51 as i32)) as u32), ((b"hdd_ndi_close\0".as_ptr()) as *const u8))) as *mut hdd_context);
    if (!(!(hdd_ctx).is_null())) {
        return;
    }
    link_info = hdd_get_link_info_by_vdev(hdd_ctx, ((vdev_id) as u32));
    if (!(!(link_info).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev\0".as_ptr()) as *const u8), ((b"hdd_ndi_close\0".as_ptr()) as *const u8));
        return;
    }
    (*((*(link_info)).adapter)).is_virtual_iface = ((1 as i32)) != 0;
    hdd_close_ndi((*(link_info)).adapter);
}

// source line 1099
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_ndi_drv_ndi_delete_rsp_handler(mut vdev_id: u8) {
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut sta_ctx: *mut hdd_station_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_ctx);
    let mut bc_mac_addr: qdf_mac_addr = { let mut __init: qdf_mac_addr = core::mem::zeroed();
__init.bytes[0] = (((255 as i32)) as u8);
__init.bytes[1] = (((255 as i32)) as u8);
__init.bytes[2] = (((255 as i32)) as u8);
__init.bytes[3] = (((255 as i32)) as u8);
__init.bytes[4] = (((255 as i32)) as u8);
__init.bytes[5] = (((255 as i32)) as u8);
__init };
    hdd_ctx = ((__cds_get_context((((51 as i32)) as u32), ((b"hdd_ndi_drv_ndi_delete_rsp_handler\0".as_ptr()) as *const u8))) as *mut hdd_context);
    if (!(!(hdd_ctx).is_null())) {
        return;
    }
    link_info = hdd_get_link_info_by_vdev(hdd_ctx, ((vdev_id) as u32));
    if (!(!(link_info).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev\0".as_ptr()) as *const u8), ((b"hdd_ndi_drv_ndi_delete_rsp_handler\0".as_ptr()) as *const u8));
        return;
    }
    adapter = (*(link_info)).adapter;
    sta_ctx = (((&raw mut ((*(link_info)).session).station)) as *mut hdd_station_ctx);
    hdd_delete_peer(sta_ctx, (((&raw mut (bc_mac_addr))) as *mut qdf_mac_addr));
    wlan_hdd_netif_queue_control(adapter, (((4 as i32)) as u32), (((1 as i32)) as u32));
    if (((*(adapter)).device_mode) == ((((11 as i32)) as u32))) {
        hdd_ndp_session_end_handler(adapter);
    }
    complete((((&raw mut (*(adapter)).disconnect_comp_var)) as *mut completion));
}

// source line 1136
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_ndp_session_end_handler(mut adapter: *mut hdd_adapter) {
    let mut vdev: *mut wlan_objmgr_vdev = __hdd_objmgr_get_vdev_by_user((*(adapter)).deflink, (((82 as i32)) as u32), ((b"hdd_ndp_session_end_handler\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"hdd_ndp_session_end_handler\0".as_ptr()) as *const u8));
        return;
    }
    os_if_nan_ndi_session_end(vdev);
    __hdd_objmgr_put_vdev_by_user(vdev, (((82 as i32)) as u32), ((b"hdd_ndp_session_end_handler\0".as_ptr()) as *const u8));
}

// source line 1157
unsafe extern "C" fn hdd_send_obss_scan_req(mut hdd_ctx: *mut hdd_context, mut val: bool) {
    let mut status: u32 = 0 as u32;
    let mut vdev_id: u32 = (0 as u32);
    status = hdd_get_first_connected_sta_cli_vdev_id(hdd_ctx, (((&raw mut (vdev_id))) as *mut u32), (0 as u32));
    if (((0 as u32)) != (status)) {
        status = hdd_get_first_connected_sta_cli_vdev_id(hdd_ctx, (((&raw mut (vdev_id))) as *mut u32), (((2 as i32)) as u32));
    }
    if (((0 as u32)) == (status)) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"reconfig OBSS scan param: %d\0".as_ptr()) as *const u8), ((val) as i32));
        sme_reconfig_obss_scan_param((*(hdd_ctx)).mac_handle, ((vdev_id) as u8), val);
    } else {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Connected STA not found\0".as_ptr()) as *const u8));
    }
}

// source line 1179
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_ndp_new_peer_handler(mut vdev_id: u8, mut sta_id: u16, mut peer_mac_addr: *mut qdf_mac_addr, mut first_peer: bool) -> i32 {
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut sta_ctx: *mut hdd_station_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_ctx);
    let mut roam_info: *mut csr_roam_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut csr_roam_info);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    '__lbl_mem_free: {
        hdd_ctx = ((__cds_get_context((((51 as i32)) as u32), ((b"hdd_ndp_new_peer_handler\0".as_ptr()) as *const u8))) as *mut hdd_context);
        if (!(!(hdd_ctx).is_null())) {
            return ((22 as i32)).wrapping_neg();
        }
        link_info = hdd_get_link_info_by_vdev(hdd_ctx, ((vdev_id) as u32));
        if (!(!(link_info).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev\0".as_ptr()) as *const u8), ((b"hdd_ndp_new_peer_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        adapter = (*(link_info)).adapter;
        sta_ctx = (((&raw mut ((*(link_info)).session).station)) as *mut hdd_station_ctx);
        if (!(hdd_save_peer(sta_ctx, peer_mac_addr))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Ndp peer table full. cannot save new peer\0".as_ptr()) as *const u8), ((b"hdd_ndp_new_peer_handler\0".as_ptr()) as *const u8));
            return ((1 as i32)).wrapping_neg();
        }
        roam_info = ((__qdf_mem_malloc((384u64), ((b"hdd_ndp_new_peer_handler\0".as_ptr()) as *const u8), (((1209 as i32)) as u32))) as *mut csr_roam_info);
        if (!(!(roam_info).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        qdf_copy_macaddr((((&raw mut (*(roam_info)).bssid)) as *mut qdf_mac_addr), ((peer_mac_addr) as *const qdf_mac_addr));
        hdd_roam_register_sta(link_info, (((&raw mut (*(roam_info)).bssid)) as *mut qdf_mac_addr), (*(roam_info)).fAuthRequired);
        if (!(first_peer)) {
            break '__lbl_mem_free;
        }
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Set ctx connection state to connected\0".as_ptr()) as *const u8));
        if (((((ucfg_dp_is_ol_enabled((*(hdd_ctx)).psoc)) as i32)) != 0) && ((!((((((ucfg_is_nan_dbs_supported((*(hdd_ctx)).psoc)) as i32)) != 0) || ((((ucfg_is_nan_conc_control_supported((*(hdd_ctx)).psoc)) as i32)) != 0)))))) {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Disable LRO/GRO in NDI Mode\0".as_ptr()) as *const u8));
            hdd_disable_rx_ol_in_concurrency(((1 as i32)) != 0);
        }
        ((*(sta_ctx)).conn_info).conn_state = (((2 as i32)) as u32);
        vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((97 as i32)) as u32), ((b"hdd_ndp_new_peer_handler\0".as_ptr()) as *const u8));
        if !(vdev).is_null() {
            ucfg_dp_bus_bw_compute_prev_txrx_stats(vdev);
            ucfg_nan_set_peer_mc_list(vdev, (*(peer_mac_addr)));
            __hdd_objmgr_put_vdev_by_user(vdev, (((97 as i32)) as u32), ((b"hdd_ndp_new_peer_handler\0".as_ptr()) as *const u8));
        }
        ucfg_dp_bus_bw_compute_timer_start((*(hdd_ctx)).psoc);
        hdd_wmm_connect(adapter, roam_info, (((2 as i32)) as u32));
        wlan_hdd_netif_queue_control(adapter, (((5 as i32)) as u32), (((1 as i32)) as u32));
        if (!((((((ucfg_is_ndi_dbs_supported((*(hdd_ctx)).psoc)) as i32)) != 0) || ((((ucfg_is_nan_conc_control_supported((*(hdd_ctx)).psoc)) as i32)) != 0)))) {
            hdd_indicate_active_ndp_cnt((*(hdd_ctx)).psoc, vdev_id, (((1 as i32)) as u8));
        }
        hdd_send_obss_scan_req(hdd_ctx, ((1 as i32)) != 0);
    } // label: mem_free
    __qdf_mem_free(((roam_info) as *mut core::ffi::c_void));
    return (0 as i32);
    0 as i32
}

// source line 1254
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_cleanup_ndi(mut link_info: *mut wlan_hdd_link_info) {
    let mut sta_ctx: *mut hdd_station_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_ctx);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut adapter: *mut hdd_adapter = (*(link_info)).adapter;
    let mut hdd_ctx: *mut hdd_context = (*(adapter)).hdd_ctx;
    sta_ctx = (((&raw mut ((*(link_info)).session).station)) as *mut hdd_station_ctx);
    if ((((*(sta_ctx)).conn_info).conn_state) != ((((2 as i32)) as u32))) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"NDI has no NDPs\0".as_ptr()) as *const u8));
        return;
    }
    ((*(sta_ctx)).conn_info).conn_state = (((1 as i32)) as u32);
    hdd_conn_set_connection_state(adapter, (((1 as i32)) as u32));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"vdev %d Disabling queues\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32));
    wlan_hdd_netif_queue_control(adapter, (((4 as i32)) as u32), (((1 as i32)) as u32));
    vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((97 as i32)) as u32), ((b"hdd_cleanup_ndi\0".as_ptr()) as *const u8));
    if !(vdev).is_null() {
        ucfg_dp_bus_bw_compute_reset_prev_txrx_stats(vdev);
        __hdd_objmgr_put_vdev_by_user(vdev, (((97 as i32)) as u32), ((b"hdd_cleanup_ndi\0".as_ptr()) as *const u8));
    }
    ucfg_dp_bus_bw_compute_timer_try_stop((*(hdd_ctx)).psoc);
    if (((((((ucfg_dp_is_ol_enabled((*(hdd_ctx)).psoc)) as i32)) != 0) && ((!((((((ucfg_is_nan_dbs_supported((*(hdd_ctx)).psoc)) as i32)) != 0) || ((((ucfg_is_nan_conc_control_supported((*(hdd_ctx)).psoc)) as i32)) != 0))))))) && (((((policy_mgr_get_connection_count((*(hdd_ctx)).psoc)) == ((0 as u32)))) || (((((policy_mgr_get_connection_count((*(hdd_ctx)).psoc)) == ((((1 as i32)) as u32)))) && (((policy_mgr_mode_specific_connection_count((*(hdd_ctx)).psoc, (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) == ((((1 as i32)) as u32))))))))) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Enable LRO/GRO\0".as_ptr()) as *const u8));
        ucfg_dp_rx_handle_concurrency((*(hdd_ctx)).psoc, ((0 as i32)) != 0);
    }
}

// source line 1292
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_ndp_peer_departed_handler(mut vdev_id: u8, mut sta_id: u16, mut peer_mac_addr: *mut qdf_mac_addr, mut last_peer: bool) {
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut sta_ctx: *mut hdd_station_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_ctx);
    hdd_ctx = ((__cds_get_context((((51 as i32)) as u32), ((b"hdd_ndp_peer_departed_handler\0".as_ptr()) as *const u8))) as *mut hdd_context);
    if (!(!(hdd_ctx).is_null())) {
        return;
    }
    link_info = hdd_get_link_info_by_vdev(hdd_ctx, ((vdev_id) as u32));
    if (!(!(link_info).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev\0".as_ptr()) as *const u8), ((b"hdd_ndp_peer_departed_handler\0".as_ptr()) as *const u8));
        return;
    }
    adapter = (*(link_info)).adapter;
    sta_ctx = (((&raw mut ((*(link_info)).session).station)) as *mut hdd_station_ctx);
    hdd_delete_peer(sta_ctx, peer_mac_addr);
    ucfg_nan_clear_peer_mc_list((*(hdd_ctx)).psoc, (*(link_info)).vdev, peer_mac_addr);
    if (!(!((*(hdd_ctx)).psoc).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"hdd_ndp_peer_departed_handler\0".as_ptr()) as *const u8));
        return;
    }
    ucfg_nan_remove_ndp_peer_mac_addr((*(hdd_ctx)).psoc, peer_mac_addr);
    if last_peer {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"No more ndp peers.\0".as_ptr()) as *const u8));
        hdd_cleanup_ndi(link_info);
        qdf_event_set((((&raw mut (*(adapter)).peer_cleanup_done)) as *mut qdf_evt));
        if (!((((((ucfg_is_ndi_dbs_supported((*(hdd_ctx)).psoc)) as i32)) != 0) || ((((ucfg_is_nan_conc_control_supported((*(hdd_ctx)).psoc)) as i32)) != 0)))) {
            hdd_indicate_active_ndp_cnt((*(hdd_ctx)).psoc, vdev_id, (0 as u8));
        }
        hdd_send_obss_scan_req(hdd_ctx, ((0 as i32)) != 0);
    }
}

