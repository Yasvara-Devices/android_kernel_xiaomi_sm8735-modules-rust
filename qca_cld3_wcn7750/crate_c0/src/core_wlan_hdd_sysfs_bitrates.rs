// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_sysfs_bitrates
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_sysfs_bitrates.c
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
    pub static mut dev_attr_sta_bitrates: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"sta_bitrates\0".as_ptr()) as *const u8);
__init.attr.mode = (((144 as i32)) as u16);
__init.show = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *mut u8) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init.store = Some(hdd_sysfs_sta_bitrates_store);
__init } };
    pub static mut dev_attr_sap_bitrates: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"sap_bitrates\0".as_ptr()) as *const u8);
__init.attr.mode = (((144 as i32)) as u16);
__init.show = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *mut u8) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init.store = Some(hdd_sysfs_sap_bitrates_store);
__init } };
}
use __globals::dev_attr_sta_bitrates;
use __globals::dev_attr_sap_bitrates;

// source line 33
unsafe extern "C" fn wlan_hdd_sta_set_11n_rate(mut adapter: *mut hdd_adapter, mut rate_code: i32) -> i32 {
    let mut preamble: u8 = (0 as u8);
    let mut nss: u8 = (0 as u8);
    let mut rix: u8 = (0 as u8);
    let mut ret: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    let mut hdd_ctx: *mut hdd_context = (*(adapter)).hdd_ctx;
    let mut peer_phymode: u32 = 0 as u32;
    let mut peer_mac: *mut u8 = (((&raw mut (((((*((*(adapter)).deflink)).session).station).conn_info).bssid).bytes)) as *mut u8);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Rate code %d\0".as_ptr()) as *const u8), rate_code);
    ret = __wlan_hdd_validate_context(hdd_ctx, ((b"wlan_hdd_sta_set_11n_rate\0".as_ptr()) as *const u8));
    if (ret) != 0 {
        return ret;
    }
    if (!(wlan_hdd_validate_modules_state(hdd_ctx))) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((rate_code) != ((65535 as i32))) {
        rix = ((((rate_code) & ((7 as i32)))) as u8);
        if (((rate_code) & ((128 as i32)))) != 0 {
            preamble = (((2 as i32)) as u8);
            nss = ((((((((((rate_code) & ((120 as i32)))) >> (((3 as i32)) as u32))).wrapping_add((1 as i32)))).wrapping_sub((1 as i32)))) as u8);
        } else {
            status = ucfg_mlme_get_peer_phymode((*(hdd_ctx)).psoc, peer_mac, (((&raw mut (peer_phymode))) as *mut u32));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set rate\0".as_ptr()) as *const u8), ((b"wlan_hdd_sta_set_11n_rate\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            if ({ let mut mode: u32 = peer_phymode;
((((((((((((((((((((((mode) == ((((21 as i32)) as u32)))) || (((mode) == ((((22 as i32)) as u32)))))) || (((mode) == ((((23 as i32)) as u32)))))) || (((mode) == ((((26 as i32)) as u32)))))) || (((mode) == ((((24 as i32)) as u32)))))) || (((mode) == ((((25 as i32)) as u32)))))) || (((mode) == ((((27 as i32)) as u32)))))) || (((mode) == ((((28 as i32)) as u32)))))) || (((mode) == ((((29 as i32)) as u32)))))) || (((mode) == ((((30 as i32)) as u32)))))) as i32) }) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Do not set legacy rate %d in HE mode\0".as_ptr()) as *const u8), ((b"wlan_hdd_sta_set_11n_rate\0".as_ptr()) as *const u8), rate_code);
                return ((22 as i32)).wrapping_neg();
            }
            nss = (0 as u8);
            rix = ((((rate_code) & ((7 as i32)))) as u8);
            if (((rate_code) & ((16 as i32)))) != 0 {
                preamble = (((1 as i32)) as u8);
                if ((((rix) as i32)) != ((3 as i32))) {
                    { let __old = rix; let __nv = (__old | ((((4 as i32)) as u8))); rix = __nv; __nv };
                }
            } else {
                preamble = (0 as u8);
            }
        }
        rate_code = hdd_assemble_rate_code(preamble, nss, rix);
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"wmi_vdev_param_fixed_rate val %d rix %d preamble %x nss %d\0".as_ptr()) as *const u8), rate_code, ((rix) as i32), ((preamble) as i32), ((nss) as i32));
    ret = wma_cli_set_command((((*((*(adapter)).deflink)).vdev_id) as i32), (27 as i32), ((rate_code) as u32), (1 as i32));
    return ret;
}

// source line 95
unsafe extern "C" fn wlan_hdd_sta_set_vht_rate(mut adapter: *mut hdd_adapter, mut rate_code: i32) -> i32 {
    let mut preamble: u8 = (0 as u8);
    let mut nss: u8 = (0 as u8);
    let mut rix: u8 = (0 as u8);
    let mut ret: i32 = 0 as i32;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Rate code %d\0".as_ptr()) as *const u8), rate_code);
    if ((rate_code) != ((65535 as i32))) {
        rix = ((((rate_code) & ((15 as i32)))) as u8);
        preamble = (((3 as i32)) as u8);
        nss = ((((((((((rate_code) & ((48 as i32)))) >> (((4 as i32)) as u32))).wrapping_add((1 as i32)))).wrapping_sub((1 as i32)))) as u8);
        rate_code = hdd_assemble_rate_code(preamble, nss, rix);
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"wmi_vdev_param_fixed_rate val %d rix %d preamble %x nss %d\0".as_ptr()) as *const u8), rate_code, ((rix) as i32), ((preamble) as i32), ((nss) as i32));
    ret = wma_cli_set_command((((*((*(adapter)).deflink)).vdev_id) as i32), (27 as i32), ((rate_code) as u32), (1 as i32));
    return ret;
}

// source line 119
unsafe extern "C" fn wlan_hdd_sta_set_11ax_rate(mut adapter: *mut hdd_adapter, mut rate: i32) -> i32 {
    return hdd_set_11ax_rate(adapter, rate, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_config));
}

// source line 124
unsafe extern "C" fn wlan_hdd_sap_set_11n_rate(mut adapter: *mut hdd_adapter, mut rate_code: i32) -> i32 {
    let mut preamble: u8 = (0 as u8);
    let mut nss: u8 = (0 as u8);
    let mut rix: u8 = (0 as u8);
    let mut config: *mut sap_config = (((&raw mut (((*((*(adapter)).deflink)).session).ap).sap_config)) as *mut sap_config);
    let mut ret: i32 = 0 as i32;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"SET_HT_RATE val %d\0".as_ptr()) as *const u8), rate_code);
    if ((rate_code) != ((255 as i32))) {
        rix = ((((rate_code) & ((7 as i32)))) as u8);
        if (((rate_code) & ((128 as i32)))) != 0 {
            if (((((((((((((*(config)).SapHw_mode) == ((((4 as i32)) as u32)))) || ((((*(config)).SapHw_mode) == ((((128 as i32)) as u32)))))) || ((((*(config)).SapHw_mode) == ((((8 as i32)) as u32)))))) || ((((*(config)).SapHw_mode) == ((((32 as i32)) as u32)))))) || ((((*(config)).SapHw_mode) == ((((1 as i32)) as u32)))))) || ((((*(config)).SapHw_mode) == ((((2 as i32)) as u32))))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Not valid mode for HT\0".as_ptr()) as *const u8), ((b"wlan_hdd_sap_set_11n_rate\0".as_ptr()) as *const u8));
                ret = ((5 as i32)).wrapping_neg();
                return ret;
            }
            preamble = (((2 as i32)) as u8);
            nss = ((((((((((rate_code) & ((120 as i32)))) >> (((3 as i32)) as u32))).wrapping_add((1 as i32)))).wrapping_sub((1 as i32)))) as u8);
        } else {
            if (((rate_code) & ((16 as i32)))) != 0 {
                if (((*(config)).SapHw_mode) == ((((2 as i32)) as u32))) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Not valid for cck\0".as_ptr()) as *const u8), ((b"wlan_hdd_sap_set_11n_rate\0".as_ptr()) as *const u8));
                    ret = ((5 as i32)).wrapping_neg();
                    return ret;
                }
                preamble = (((1 as i32)) as u8);
                if ((((rix) as i32)) != ((3 as i32))) {
                    { let __old = rix; let __nv = (__old | ((((4 as i32)) as u8))); rix = __nv; __nv };
                }
            } else {
                if (((((*(config)).SapHw_mode) == ((((4 as i32)) as u32)))) || ((((*(config)).SapHw_mode) == ((((128 as i32)) as u32))))) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Not valid for OFDM\0".as_ptr()) as *const u8), ((b"wlan_hdd_sap_set_11n_rate\0".as_ptr()) as *const u8));
                    ret = ((5 as i32)).wrapping_neg();
                    return ret;
                }
                preamble = (0 as u8);
            }
        }
        __qdf_trace_noop((((51 as i32)) as u32), ((b"SET_HT_RATE val %d rix %d preamble %x nss %d\0".as_ptr()) as *const u8), rate_code, ((rix) as i32), ((preamble) as i32), ((nss) as i32));
        ret = wma_cli_set_command((((*((*(adapter)).deflink)).vdev_id) as i32), (27 as i32), ((rate_code) as u32), (1 as i32));
        return ret;
    }
    return ((22 as i32)).wrapping_neg();
}

// source line 177
unsafe extern "C" fn wlan_hdd_sap_set_vht_rate(mut adapter: *mut hdd_adapter, mut rate_code: i32) -> i32 {
    let mut preamble: u8 = (0 as u8);
    let mut nss: u8 = (0 as u8);
    let mut rix: u8 = (0 as u8);
    let mut ret: i32 = 0 as i32;
    let mut config: *mut sap_config = (((&raw mut (((*((*(adapter)).deflink)).session).ap).sap_config)) as *mut sap_config);
    if (((((((*(config)).SapHw_mode) < ((((256 as i32)) as u32)))) || ((((*(config)).SapHw_mode) == ((((4096 as i32)) as u32)))))) || ((((*(config)).SapHw_mode) == ((((16384 as i32)) as u32))))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: SET_VHT_RATE: SapHw_mode= 0x%x, ch_freq: %d\0".as_ptr()) as *const u8), ((b"wlan_hdd_sap_set_vht_rate\0".as_ptr()) as *const u8), (*(config)).SapHw_mode, (*(config)).chan_freq);
        ret = ((5 as i32)).wrapping_neg();
        return ret;
    }
    if ((rate_code) != ((255 as i32))) {
        rix = ((((rate_code) & ((15 as i32)))) as u8);
        preamble = (((3 as i32)) as u8);
        nss = ((((((((((rate_code) & ((48 as i32)))) >> (((4 as i32)) as u32))).wrapping_add((1 as i32)))).wrapping_sub((1 as i32)))) as u8);
        rate_code = hdd_assemble_rate_code(preamble, nss, rix);
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"SET_VHT_RATE val %d rix %d preamble %x nss %d\0".as_ptr()) as *const u8), rate_code, ((rix) as i32), ((preamble) as i32), ((nss) as i32));
    ret = wma_cli_set_command((((*((*(adapter)).deflink)).vdev_id) as i32), (27 as i32), ((rate_code) as u32), (1 as i32));
    return ret;
}

// source line 210
unsafe extern "C" fn wlan_hdd_sap_set_11ax_rate(mut adapter: *mut hdd_adapter, mut rate_code: i32) -> i32 {
    let mut config: *mut sap_config = (((&raw mut (((*((*(adapter)).deflink)).session).ap).sap_config)) as *mut sap_config);
    return hdd_set_11ax_rate(adapter, rate_code, config);
}

// source line 218
unsafe extern "C" fn __hdd_sysfs_sta_bitrates_store(mut net_dev: *mut net_device, mut buf: *const u8, mut count: u64) -> i64 {
    let mut adapter: *mut hdd_adapter = ((netdev_priv(((net_dev) as *const net_device))) as *mut hdd_adapter);
    let mut buf_local: [u8; 33] = core::mem::zeroed::<[u8; 33]>();
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut sptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut token: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ret: i32 = 0 as i32;
    let mut rate: i32 = 0 as i32;
    let mut rate_code: i32 = 0 as i32;
    if (__hdd_validate_adapter(adapter, ((b"__hdd_sysfs_sta_bitrates_store\0".as_ptr()) as *const u8))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    hdd_ctx = (*(adapter)).hdd_ctx;
    ret = __wlan_hdd_validate_context(hdd_ctx, ((b"__hdd_sysfs_sta_bitrates_store\0".as_ptr()) as *const u8));
    if (ret) != 0 {
        return ((ret) as i64);
    }
    if (!(wlan_hdd_validate_modules_state(hdd_ctx))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    ret = hdd_sysfs_validate_and_copy_buf((((&raw mut (buf_local))) as *mut u8), (33u64), buf, count);
    if (ret) != 0 {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid input\0".as_ptr()) as *const u8), ((b"__hdd_sysfs_sta_bitrates_store\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((ret) as i64);
    }
    sptr = (((&raw mut (buf_local))) as *mut u8);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"sta_bitrates: count %zu buf_local:(%s)\0".as_ptr()) as *const u8), count, (((&raw mut (buf_local))) as *mut u8));
    token = strsep((((&raw mut (sptr))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
    if (!(!(token).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (kstrtoint(((token) as *const u8), (0 as u32), (((&raw mut (rate))) as *mut i32))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    token = strsep((((&raw mut (sptr))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
    if (!(!(token).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (kstrtoint(((token) as *const u8), (0 as u32), (((&raw mut (rate_code))) as *mut i32))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    match ((rate) as i128) {
        0 => '__kf_sw_1: {
            ret = wlan_hdd_sta_set_11n_rate(adapter, rate_code);
            if (ret) != 0 {
                { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to set 11n rates\0".as_ptr()) as *const u8), ((b"__hdd_sysfs_sta_bitrates_store\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                return ((ret) as i64);
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            ret = wlan_hdd_sta_set_vht_rate(adapter, rate_code);
            if (ret) != 0 {
                { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to set 11ac rates\0".as_ptr()) as *const u8), ((b"__hdd_sysfs_sta_bitrates_store\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                return ((ret) as i64);
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            ret = wlan_hdd_sta_set_11ax_rate(adapter, rate_code);
            if (ret) != 0 {
                { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to set 11ax rates\0".as_ptr()) as *const u8), ((b"__hdd_sysfs_sta_bitrates_store\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                return ((ret) as i64);
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid rate mode %u\0".as_ptr()) as *const u8), ((b"__hdd_sysfs_sta_bitrates_store\0".as_ptr()) as *const u8), rate);
            return ((((22 as i32)).wrapping_neg()) as i64);
        },
    }
    return ((count) as i64);
}

// source line 294
unsafe extern "C" fn __hdd_sysfs_sap_bitrates_store(mut net_dev: *mut net_device, mut buf: *const u8, mut count: u64) -> i64 {
    let mut adapter: *mut hdd_adapter = ((netdev_priv(((net_dev) as *const net_device))) as *mut hdd_adapter);
    let mut buf_local: [u8; 33] = core::mem::zeroed::<[u8; 33]>();
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut sptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut token: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ret: i32 = 0 as i32;
    let mut rate: i32 = 0 as i32;
    let mut rate_code: i32 = 0 as i32;
    if (__hdd_validate_adapter(adapter, ((b"__hdd_sysfs_sap_bitrates_store\0".as_ptr()) as *const u8))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    hdd_ctx = (*(adapter)).hdd_ctx;
    ret = __wlan_hdd_validate_context(hdd_ctx, ((b"__hdd_sysfs_sap_bitrates_store\0".as_ptr()) as *const u8));
    if (ret) != 0 {
        return ((ret) as i64);
    }
    if (!(wlan_hdd_validate_modules_state(hdd_ctx))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    ret = hdd_sysfs_validate_and_copy_buf((((&raw mut (buf_local))) as *mut u8), (33u64), buf, count);
    if (ret) != 0 {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid input\0".as_ptr()) as *const u8), ((b"__hdd_sysfs_sap_bitrates_store\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((ret) as i64);
    }
    sptr = (((&raw mut (buf_local))) as *mut u8);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"sta_bitrates: count %zu buf_local:(%s)\0".as_ptr()) as *const u8), count, (((&raw mut (buf_local))) as *mut u8));
    token = strsep((((&raw mut (sptr))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
    if (!(!(token).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (kstrtoint(((token) as *const u8), (0 as u32), (((&raw mut (rate))) as *mut i32))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    token = strsep((((&raw mut (sptr))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
    if (!(!(token).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (kstrtoint(((token) as *const u8), (0 as u32), (((&raw mut (rate_code))) as *mut i32))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    match ((rate) as i128) {
        0 => '__kf_sw_1: {
            ret = wlan_hdd_sap_set_11n_rate(adapter, rate_code);
            if (ret) != 0 {
                { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to set 11n rates\0".as_ptr()) as *const u8), ((b"__hdd_sysfs_sap_bitrates_store\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                return ((ret) as i64);
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            ret = wlan_hdd_sap_set_vht_rate(adapter, rate_code);
            if (ret) != 0 {
                { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to set 11ac rates\0".as_ptr()) as *const u8), ((b"__hdd_sysfs_sap_bitrates_store\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                return ((ret) as i64);
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            ret = wlan_hdd_sap_set_11ax_rate(adapter, rate_code);
            if (ret) != 0 {
                { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to set 11ax rates\0".as_ptr()) as *const u8), ((b"__hdd_sysfs_sap_bitrates_store\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                return ((ret) as i64);
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid rate mode %u\0".as_ptr()) as *const u8), ((b"__hdd_sysfs_sap_bitrates_store\0".as_ptr()) as *const u8), rate);
            return ((((22 as i32)).wrapping_neg()) as i64);
        },
    }
    return ((count) as i64);
}

// source line 370
unsafe extern "C" fn hdd_sysfs_sap_bitrates_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut net_dev: *mut net_device = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1536 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut net_device) };
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    let mut err_size: i64 = ((__osif_vdev_sync_op_start(net_dev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"hdd_sysfs_sap_bitrates_store\0".as_ptr()) as *const u8))) as i64);
    if (err_size) != 0 {
        return err_size;
    }
    err_size = __hdd_sysfs_sap_bitrates_store(net_dev, buf, count);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"hdd_sysfs_sap_bitrates_store\0".as_ptr()) as *const u8));
    return err_size;
}

// source line 390
unsafe extern "C" fn hdd_sysfs_sta_bitrates_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut net_dev: *mut net_device = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1536 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut net_device) };
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    let mut err_size: i64 = ((__osif_vdev_sync_op_start(net_dev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"hdd_sysfs_sta_bitrates_store\0".as_ptr()) as *const u8))) as i64);
    if (err_size) != 0 {
        return err_size;
    }
    err_size = __hdd_sysfs_sta_bitrates_store(net_dev, buf, count);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"hdd_sysfs_sta_bitrates_store\0".as_ptr()) as *const u8));
    return err_size;
}

// source line 415
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_sysfs_sta_bitrates_create(mut adapter: *mut hdd_adapter) -> i32 {
    let mut error: i32 = device_create_file((((&raw mut (*((*(adapter)).dev)).dev)) as *mut device), (((((&raw mut (dev_attr_sta_bitrates))) as *mut device_attribute)) as *const device_attribute));
    if (error) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not create sta_bitrates sysfs file\0".as_ptr()) as *const u8), ((b"hdd_sysfs_sta_bitrates_create\0".as_ptr()) as *const u8));
    }
    return error;
}

// source line 427
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_sysfs_sap_bitrates_create(mut adapter: *mut hdd_adapter) -> i32 {
    let mut error: i32 = device_create_file((((&raw mut (*((*(adapter)).dev)).dev)) as *mut device), (((((&raw mut (dev_attr_sap_bitrates))) as *mut device_attribute)) as *const device_attribute));
    if (error) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not create sap_bitrates sysfs file\0".as_ptr()) as *const u8), ((b"hdd_sysfs_sap_bitrates_create\0".as_ptr()) as *const u8));
    }
    return error;
}

// source line 438
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_sysfs_sta_bitrates_destroy(mut adapter: *mut hdd_adapter) {
    device_remove_file((((&raw mut (*((*(adapter)).dev)).dev)) as *mut device), (((((&raw mut (dev_attr_sta_bitrates))) as *mut device_attribute)) as *const device_attribute));
}

// source line 443
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_sysfs_sap_bitrates_destroy(mut adapter: *mut hdd_adapter) {
    device_remove_file((((&raw mut (*((*(adapter)).dev)).dev)) as *mut device), (((((&raw mut (dev_attr_sap_bitrates))) as *mut device_attribute)) as *const device_attribute));
}

