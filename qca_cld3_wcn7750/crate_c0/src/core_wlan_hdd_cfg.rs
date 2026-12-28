// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_cfg
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_cfg.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 69
unsafe extern "C" fn get_next_line(mut str: *mut u8) -> *mut u8 {
    let mut c: u8 = 0 as u8;
    if (((!(!(str).is_null()))) || ((((((*(str))) as i32)) == ((0 as i32))))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    c = (*(str));
    '__kf_loop_1: while ((((((((c) as i32)) != ((10 as i32)))) && (((((c) as i32)) != ((0 as i32)))))) && (((((c) as i32)) != ((13 as i32))))) {
        str = (str).wrapping_offset(((1 as i32)) as isize);
        c = (*(str));
    }
    if ((((c) as i32)) == ((0 as i32))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    (*(str)) = (0 as u8);
    return (str).wrapping_offset(((1 as i32)) as isize);
}

// source line 105
unsafe extern "C" fn i_trim(mut str: *mut u8) -> *mut u8 {
    let mut ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if (((((*(str))) as i32)) == ((0 as i32))) {
        return str;
    }
    ptr = str;
    '__kf_loop_1: while (((((((((*(ptr))) as i32)) >= ((9 as i32)))) && ((((((*(ptr))) as i32)) <= ((13 as i32)))))) || ((((((*(ptr))) as i32)) == ((32 as i32))))) {
        { let __old = ptr; let __nv = (__old).wrapping_offset(1); ptr = __nv; __old };
    }
    if (((((*(ptr))) as i32)) == ((0 as i32))) {
        return str;
    }
    str = ptr;
    { let __old = ptr; let __nv = __old.wrapping_offset((((strlen(((ptr) as *const u8))).wrapping_sub((((1 as i32)) as u64)))) as isize); ptr = __nv; __nv };
    '__kf_loop_2: while ((((ptr) != (str))) && ((((((((((*(ptr))) as i32)) >= ((9 as i32)))) && ((((((*(ptr))) as i32)) <= ((13 as i32)))))) || ((((((*(ptr))) as i32)) == ((32 as i32))))))) {
        { let __old = ptr; let __nv = (__old).wrapping_offset(-1); ptr = __nv; __old };
    }
    (*(ptr).wrapping_offset(((1 as i32)) as isize)) = (0 as u8);
    return str;
}

// source line 154
unsafe extern "C" fn update_mac_from_string(mut hdd_ctx: *mut hdd_context, mut mac_table: *mut hdd_cfg_entry, mut num: i32) -> u32 {
    let mut i: i32 = (0 as i32);
    let mut j: i32 = (0 as i32);
    let mut res: i32 = (0 as i32);
    let mut candidate: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut macaddr: [qdf_mac_addr; 7] = core::mem::zeroed::<[qdf_mac_addr; 7]>();
    let mut status: u32 = (0 as u32);
    memset((((((&raw mut (macaddr))) as *mut qdf_mac_addr)) as *mut core::ffi::c_void), (0 as i32), (42u64));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (num))) { break '__kf_loop_1; }
            candidate = ((*(mac_table).wrapping_offset((i) as isize))).value;
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((6 as i32)))) { break '__kf_loop_2; }
                    res = hex2bin((((((((&raw mut ((*((((&raw mut (macaddr))) as *mut qdf_mac_addr)).wrapping_offset((i) as isize))).bytes)) as *mut u8)).wrapping_offset((j) as isize))) as *mut u8), ((((((candidate).wrapping_offset((((j) << (((1 as i32)) as u32))) as isize))) as *mut u8)) as *const u8), (((1 as i32)) as u64));
                    if ((res) < ((0 as i32))) {
                        break '__kf_loop_2;
                    }
                }
            }
            if ((((res) == ((0 as i32)))) && ((!(qdf_is_macaddr_zero((((((((((&raw mut (macaddr))) as *mut qdf_mac_addr)).wrapping_offset((i) as isize))) as *mut qdf_mac_addr)) as *const qdf_mac_addr)))))) {
                qdf_mem_copy((((((((((&raw mut ((*((((&raw mut (*(hdd_ctx)).provisioned_mac_addr)) as *mut qdf_mac_addr)).wrapping_offset((i) as isize))).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((((((&raw mut ((*((((&raw mut (macaddr))) as *mut qdf_mac_addr)).wrapping_offset((i) as isize))).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
            } else {
                status = (((16 as i32)) as u32);
                break '__kf_loop_1;
            }
        }
    }
    return status;
}

// source line 189
#[inline(always)]
unsafe extern "C" fn hdd_firmware_request_nowarn(mut fw: *mut *const firmware, mut name: *const u8, mut device: *mut device) -> i32 {
    return firmware_request_nowarn(fw, name, device);
}

// source line 214
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_update_mac_config(mut hdd_ctx: *mut hdd_context) -> u32 {
    let mut status: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut fw: *const firmware = (core::ptr::null_mut::<core::ffi::c_void>() as *const firmware);
    let mut line: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut buffer: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut temp: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut name: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut value: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut max_mac_addr: i32 = 0 as i32;
    let mut mac_table: [hdd_cfg_entry; 7] = core::mem::zeroed::<[hdd_cfg_entry; 7]>();
    let mut custom_mac_addr: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut qdf_status: u32 = 0 as u32;
    '__lbl_config_exit: {
        i = (0 as i32);
        fw = (core::ptr::null_mut::<core::ffi::c_void>() as *const firmware);
        buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        temp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        max_mac_addr = (7 as i32);
        qdf_status = (0 as u32);
        if (!((*((*(hdd_ctx)).config)).read_mac_addr_from_mac_file)) {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Reading MAC address from MAC file is not enabled.\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        memset((((((&raw mut (mac_table))) as *mut hdd_cfg_entry)) as *mut core::ffi::c_void), (0 as i32), (112u64));
        status = hdd_firmware_request_nowarn((((&raw mut (fw))) as *mut *const firmware), ((b"wlan/qca_cld/wcn7750/wlan_mac.bin\0".as_ptr()) as *const u8), (*(hdd_ctx)).parent_dev);
        if (status) != 0 {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"request_firmware failed; status:%d\0".as_ptr()) as *const u8), status);
            return (((16 as i32)) as u32);
        }
        if (((((!(!(fw).is_null()))) || ((!(!((*(fw)).data).is_null()))))) || ((!(((*(fw)).size) != 0)))) {
            qdf_trace_msg((((51 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: invalid firmware\0".as_ptr()) as *const u8), ((b"hdd_update_mac_config\0".as_ptr()) as *const u8));
            qdf_status = (((4 as i32)) as u32);
            break '__lbl_config_exit;
        }
        __qdf_trace_noop((((51 as i32)) as u32), ((b"wlan_mac.bin size %zu\0".as_ptr()) as *const u8), (*(fw)).size);
        temp = ((__qdf_mem_malloc((((*(fw)).size).wrapping_add((((1 as i32)) as u64))), ((b"hdd_update_mac_config\0".as_ptr()) as *const u8), (((252 as i32)) as u32))) as *mut u8);
        if (!(!(temp).is_null())) {
            qdf_status = (((2 as i32)) as u32);
            break '__lbl_config_exit;
        }
        buffer = temp;
        qdf_mem_copy(((buffer) as *mut core::ffi::c_void), (((*(fw)).data) as *const core::ffi::c_void), (((*(fw)).size) as u32));
        (*(buffer).wrapping_offset(((*(fw)).size) as isize)) = (0 as u8);
        '__kf_loop_1: while !(buffer).is_null() {
            line = get_next_line(buffer);
            buffer = i_trim(buffer);
            if ((((strlen(((buffer) as *const u8))) == ((0 as u64)))) || ((((((*(buffer))) as i32)) == ((35 as i32))))) {
                buffer = line;
                continue '__kf_loop_1;
            }
            if ((strncmp(((buffer) as *const u8), ((b"END\0".as_ptr()) as *const u8), (((3 as i32)) as u64))) == ((0 as i32))) {
                break '__kf_loop_1;
            }
            name = buffer;
            buffer = strnchr(((buffer) as *const u8), strlen(((buffer) as *const u8)), (61 as i32));
            if !(buffer).is_null() {
                (*({ let __old = buffer; let __nv = (__old).wrapping_offset(1); buffer = __nv; __old })) = (0 as u8);
                i_trim(name);
                if ((strlen(((name) as *const u8))) != ((0 as u64))) {
                    buffer = i_trim(buffer);
                    if ((strlen(((buffer) as *const u8))) == ((((12 as i32)) as u64))) {
                        value = buffer;
                        ((*((((&raw mut (mac_table))) as *mut hdd_cfg_entry)).wrapping_offset((i) as isize))).name = name;
                        ((*((((&raw mut (mac_table))) as *mut hdd_cfg_entry)).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize))).value = value;
                        if ((i) >= ((7 as i32))) {
                            break '__kf_loop_1;
                        }
                    }
                }
            }
            buffer = line;
        }
        if ((((i) != ((0 as i32)))) && (((i) <= ((7 as i32))))) {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"%d Mac addresses provided\0".as_ptr()) as *const u8), i);
        } else {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid number of Mac address provided, nMac = %d\0".as_ptr()) as *const u8), ((b"hdd_update_mac_config\0".as_ptr()) as *const u8), i);
            qdf_status = (((4 as i32)) as u32);
            break '__lbl_config_exit;
        }
        qdf_status = update_mac_from_string(hdd_ctx, (((((((&raw mut (mac_table))) as *mut hdd_cfg_entry)).wrapping_offset(((0 as i32)) as isize))) as *mut hdd_cfg_entry), i);
        if (((0 as u32)) != (qdf_status)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid MAC addresses provided\0".as_ptr()) as *const u8), ((b"hdd_update_mac_config\0".as_ptr()) as *const u8));
            break '__lbl_config_exit;
        }
        (*(hdd_ctx)).num_provisioned_addr = ((i) as u32);
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Populating remaining %d Mac addresses\0".as_ptr()) as *const u8), ((max_mac_addr).wrapping_sub(i)));
        hdd_populate_random_mac_addr(hdd_ctx, ((((max_mac_addr).wrapping_sub(i))) as u32));
        if ((*(hdd_ctx)).num_provisioned_addr) != 0 {
            qdf_mem_copy((((((&raw mut (custom_mac_addr).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((((((((&raw mut ((*((((&raw mut (*(hdd_ctx)).provisioned_mac_addr)) as *mut qdf_mac_addr)).wrapping_offset(((0 as i32)) as isize))).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (((6u64)) as u32));
        } else {
            qdf_mem_copy((((((&raw mut (custom_mac_addr).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((((((((&raw mut ((*((((&raw mut (*(hdd_ctx)).derived_mac_addr)) as *mut qdf_mac_addr)).wrapping_offset(((0 as i32)) as isize))).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (((6u64)) as u32));
        }
        qdf_status = sme_set_custom_mac_addr((((&raw mut (custom_mac_addr).bytes)) as *mut u8));
    } // label: config_exit
    __qdf_mem_free(((temp) as *mut core::ffi::c_void));
    release_firmware(fw);
    return qdf_status;
    0 as u32
}

// source line 343
unsafe extern "C" fn hdd_set_power_save_offload_config(mut hdd_ctx: *mut hdd_context) {
    let mut listen_interval: u32 = (0 as u32);
    let mut power_usage: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    power_usage = ucfg_mlme_get_power_usage((*(hdd_ctx)).psoc);
    if (!(!(power_usage).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid power usage\0".as_ptr()) as *const u8), ((b"hdd_set_power_save_offload_config\0".as_ptr()) as *const u8));
        return;
    }
    if ((strcmp(((power_usage) as *const u8), ((b"Min\0".as_ptr()) as *const u8))) == ((0 as i32))) {
        ucfg_mlme_get_bmps_min_listen_interval((*(hdd_ctx)).psoc, (((&raw mut (listen_interval))) as *mut u32));
    } else {
        if ((strcmp(((power_usage) as *const u8), ((b"Max\0".as_ptr()) as *const u8))) == ((0 as i32))) {
            ucfg_mlme_get_bmps_max_listen_interval((*(hdd_ctx)).psoc, (((&raw mut (listen_interval))) as *mut u32));
        }
    }
    if (listen_interval) != 0 {
        ucfg_mlme_set_sap_listen_interval((*(hdd_ctx)).psoc, ((listen_interval) as i32));
    }
}

// source line 383
unsafe extern "C" fn hdd_disable_runtime_pm(mut cfg_ini: *mut hdd_config) {
    (*(cfg_ini)).runtime_pm = (0 as u8);
}

// source line 394
unsafe extern "C" fn hdd_restore_runtime_pm(mut hdd_ctx: *mut hdd_context) {
    let mut cfg_ini: *mut hdd_config = (*(hdd_ctx)).config;
    (*(cfg_ini)).runtime_pm = (((*(cfg_psoc_get_values((*(hdd_ctx)).psoc))).__CFG_ENABLE_RUNTIME_PM_internal) as u8);
}

// source line 436
unsafe extern "C" fn hdd_disable_auto_shutdown(mut cfg_ini: *mut hdd_config) {
}

// source line 440
unsafe extern "C" fn hdd_restore_auto_shutdown(mut hdd_ctx: *mut hdd_context) {
}

// source line 445
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_restore_all_ps(mut hdd_ctx: *mut hdd_context) {
    hdd_restore_runtime_pm(hdd_ctx);
    hdd_restore_auto_shutdown(hdd_ctx);
}

// source line 456
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_override_all_ps(mut hdd_ctx: *mut hdd_context) {
    let mut cfg_ini: *mut hdd_config = (*(hdd_ctx)).config;
    ucfg_mlme_override_bmps_imps((*(hdd_ctx)).psoc);
    hdd_disable_runtime_pm(cfg_ini);
    hdd_disable_auto_shutdown(cfg_ini);
}

// source line 473
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_cfg_xlate_to_csr_phy_mode(mut dot11Mode: u32) -> u32 {
    if cds_is_sub_20_mhz_enabled() {
        return (((1 as i32)) as u32);
    }
    match ((dot11Mode) as i128) {
        1 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
        3 => '__kf_sw_1: {
            return (((8 as i32)) as u32);
        },
        5 => '__kf_sw_1: {
            return (((32 as i32)) as u32);
        },
        6 => '__kf_sw_1: {
            return (((64 as i32)) as u32);
        },
        7 => '__kf_sw_1: {
            return (((128 as i32)) as u32);
        },
        8 => '__kf_sw_1: {
            return (((512 as i32)) as u32);
        },
        9 => '__kf_sw_1: {
            return (((256 as i32)) as u32);
        },
        0 => '__kf_sw_1: {
            return (((1024 as i32)) as u32);
        },
        10 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        11 => '__kf_sw_1: {
            return (((4096 as i32)) as u32);
        },
        12 => '__kf_sw_1: {
            return (((2048 as i32)) as u32);
        },
        13 => '__kf_sw_1: {
            return (((8192 as i32)) as u32);
        },
        14 => '__kf_sw_1: {
            return (((16384 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (((16 as i32)) as u32);
        },
    }
    0 as u32
}

// source line 524
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_set_idle_ps_config(mut hdd_ctx: *mut hdd_context, mut val: bool) -> u32 {
    let mut status: u32 = 0 as u32;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Enter Val %d\0".as_ptr()) as *const u8), ((val) as i32));
    if ((hdd_get_conparam()) == ((((5 as i32)) as u32))) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Skipping powersave in FTM\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    if (((((*(hdd_ctx)).imps_enabled) as i32)) == (((val) as i32))) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Already in the requested power state:%d\0".as_ptr()) as *const u8), ((val) as i32));
        return (0 as u32);
    }
    status = sme_set_idle_powersave_config(val);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Fail to Set Idle PS Config val %d\0".as_ptr()) as *const u8), ((b"hdd_set_idle_ps_config\0".as_ptr()) as *const u8), ((val) as i32));
        return status;
    }
    (*(hdd_ctx)).imps_enabled = val;
    return status;
}

// source line 561
unsafe extern "C" fn hdd_set_fine_time_meas_cap(mut hdd_ctx: *mut hdd_context) {
    let mut capability: u32 = (0 as u32);
    ucfg_mlme_get_fine_time_meas_cap((*(hdd_ctx)).psoc, (((&raw mut (capability))) as *mut u32));
    ucfg_wifi_pos_set_ftm_cap((*(hdd_ctx)).psoc, capability);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"fine time meas capability - Enabled: %04x\0".as_ptr()) as *const u8), capability);
}

// source line 580
unsafe extern "C" fn hdd_set_oem_6g_supported(mut hdd_ctx: *mut hdd_context) {
    let mut oem_6g_disable: bool = ((1 as i32)) != 0;
    let mut is_reg_6g_support: bool = false;
    let mut set_wifi_pos_6g_disabled: bool = false;
    ucfg_mlme_get_oem_6g_supported((*(hdd_ctx)).psoc, (((&raw mut (oem_6g_disable))) as *mut bool));
    is_reg_6g_support = wlan_reg_is_6ghz_supported((*(hdd_ctx)).psoc);
    set_wifi_pos_6g_disabled = (((((oem_6g_disable) as i32)) != 0) || ((!(is_reg_6g_support))));
    ucfg_wifi_pos_set_oem_6g_supported((*(hdd_ctx)).psoc, set_wifi_pos_6g_disabled);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"oem 6g support is - %s\0".as_ptr()) as *const u8), (if (((set_wifi_pos_6g_disabled) as i32)) != 0 { ((b"Disabled\0".as_ptr()) as *mut u8) } else { ((b"Enabled\0".as_ptr()) as *mut u8) }));
}

// source line 621
unsafe extern "C" fn hdd_convert_string_to_array(mut str: *mut u8, mut array: *mut u8, mut len: *mut u8, mut array_max_len: u16, mut to_hex: bool) -> u32 {
    let mut format: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut s: *mut u8 = str;
    if (((((!(!(str).is_null()))) || ((!(!(array).is_null()))))) || ((!(!(len).is_null())))) {
        return (((4 as i32)) as u32);
    }
    format = (if (((to_hex) as i32)) != 0 { ((b"%02x\0".as_ptr()) as *mut u8) } else { ((b"%d\0".as_ptr()) as *mut u8) });
    (*(len)) = (0 as u8);
    '__kf_loop_1: while ((!(s).is_null()) && ((((((*(len))) as i32)) < (((array_max_len) as i32))))) {
        let mut val: i32 = 0 as i32;
        if ((sscanf(((s) as *const u8), ((format) as *const u8), (((&raw mut (val))) as *mut i32))) == ((1 as i32))) {
            (*(array).wrapping_offset(((*(len))) as isize)) = ((val) as u8);
            { let __lp = (len) as *mut u8; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u8)); *__lp = __nv; __nv };
        }
        s = strpbrk(((s) as *const u8), ((b",\0".as_ptr()) as *const u8));
        if !(s).is_null() {
            { let __old = s; let __nv = (__old).wrapping_offset(1); s = __nv; __old };
        }
    }
    return (0 as u32);
}

// source line 651
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_string_to_u8_array(mut str: *mut u8, mut array: *mut u8, mut len: *mut u8, mut array_max_len: u16) -> u32 {
    return hdd_convert_string_to_array(str, array, len, array_max_len, ((0 as i32)) != 0);
}

// source line 673
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_hex_string_to_u16_array(mut str: *mut u8, mut int_array: *mut u16, mut len: *mut u8, mut int_array_max_len: u8) -> u32 {
    let mut s: *mut u8 = str;
    let mut val: u32 = (0 as u32);
    if (((((!(!(str).is_null()))) || ((!(!(int_array).is_null()))))) || ((!(!(len).is_null())))) {
        return (((4 as i32)) as u32);
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"str %pK intArray %pK intArrayMaxLen %d\0".as_ptr()) as *const u8), s, int_array, ((int_array_max_len) as i32));
    (*(len)) = (0 as u8);
    '__kf_loop_1: while ((!(s).is_null()) && ((((((*(len))) as i32)) < (((int_array_max_len) as i32))))) {
        if ((sscanf(((s) as *const u8), ((b"%x\0".as_ptr()) as *const u8), (((&raw mut (val))) as *mut u32))) == ((1 as i32))) {
            (*(int_array).wrapping_offset(((*(len))) as isize)) = ((val) as u16);
            __qdf_trace_noop((((51 as i32)) as u32), ((b"s %pK val %x intArray[%d]=0x%x\0".as_ptr()) as *const u8), s, val, (((*(len))) as i32), (((*(int_array).wrapping_offset(((*(len))) as isize))) as i32));
            { let __lp = (len) as *mut u8; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u8)); *__lp = __nv; __nv };
        }
        s = strpbrk(((s) as *const u8), ((b" \0".as_ptr()) as *const u8));
        if !(s).is_null() {
            { let __old = s; let __nv = (__old).wrapping_offset(1); s = __nv; __old };
        }
    }
    return (0 as u32);
}

// source line 717
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_update_config_cfg(mut hdd_ctx: *mut hdd_context) -> bool {
    let mut status: bool = ((1 as i32)) != 0;
    if (((0 as i32)) != (hdd_update_he_cap_in_cfg(hdd_ctx))) {
        status = ((0 as i32)) != 0;
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Couldn't set HE CAP in cfg\0".as_ptr()) as *const u8), ((b"hdd_update_config_cfg\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 743
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_set_policy_mgr_user_cfg(mut hdd_ctx: *mut hdd_context) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut user_cfg: *mut policy_mgr_user_cfg = ((__qdf_mem_malloc((2u64), ((b"hdd_set_policy_mgr_user_cfg\0".as_ptr()) as *const u8), (((748 as i32)) as u32))) as *mut policy_mgr_user_cfg);
    if (!(!(user_cfg).is_null())) {
        return (((2 as i32)) as u32);
    }
    status = ucfg_mlme_get_vht_enable2x2((*(hdd_ctx)).psoc, (((&raw mut (*(user_cfg)).enable2x2)) as *mut bool));
    if (!((((0 as u32)) == (status)))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to get vht_enable2x2\0".as_ptr()) as *const u8), ((b"hdd_set_policy_mgr_user_cfg\0".as_ptr()) as *const u8));
    }
    (*(user_cfg)).sub_20_mhz_enabled = cds_is_sub_20_mhz_enabled();
    status = policy_mgr_set_user_cfg((*(hdd_ctx)).psoc, user_cfg);
    __qdf_mem_free(((user_cfg) as *mut core::ffi::c_void));
    return status;
}

// source line 764
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_to_csr_wmm_mode(mut mode: u8) -> u32 {
    match ((((mode) as i32)) as i128) {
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

// source line 778
unsafe extern "C" fn hdd_set_sme_cfgs_related_to_plcy_mgr(mut hdd_ctx: *mut hdd_context, mut sme_cfg: *mut sme_config_params) -> u32 {
    let mut mcc_to_scc_switch: u8 = (0 as u8);
    let mut is_force_1x1: u8 = (0 as u8);
    let mut allow_diff_bi: u8 = (0 as u8);
    let mut conc_rule1: u8 = (0 as u8);
    let mut conc_rule2: u8 = (0 as u8);
    let mut sta_cxn_5g: u8 = (0 as u8);
    if (((0 as u32)) != (ucfg_policy_mgr_get_mcc_scc_switch((*(hdd_ctx)).psoc, (((&raw mut (mcc_to_scc_switch))) as *mut u8)))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: can't get mcc to scc switch\0".as_ptr()) as *const u8), ((b"hdd_set_sme_cfgs_related_to_plcy_mgr\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    ((*(sme_cfg)).csr_config).cc_switch_mode = mcc_to_scc_switch;
    if (((0 as u32)) != (ucfg_policy_mgr_get_conc_rule1((*(hdd_ctx)).psoc, (((&raw mut (conc_rule1))) as *mut u8)))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: can't get conc rule1\0".as_ptr()) as *const u8), ((b"hdd_set_sme_cfgs_related_to_plcy_mgr\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    ((*(sme_cfg)).csr_config).conc_custom_rule1 = conc_rule1;
    if (((0 as u32)) != (ucfg_policy_mgr_get_conc_rule2((*(hdd_ctx)).psoc, (((&raw mut (conc_rule2))) as *mut u8)))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: can't get conc rule2\0".as_ptr()) as *const u8), ((b"hdd_set_sme_cfgs_related_to_plcy_mgr\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    ((*(sme_cfg)).csr_config).conc_custom_rule2 = conc_rule2;
    if (((0 as u32)) != (ucfg_policy_mgr_get_sta_cxn_5g_band((*(hdd_ctx)).psoc, (((&raw mut (sta_cxn_5g))) as *mut u8)))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: can't get conc rule2\0".as_ptr()) as *const u8), ((b"hdd_set_sme_cfgs_related_to_plcy_mgr\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    ((*(sme_cfg)).csr_config).is_sta_connection_in_5gz_enabled = sta_cxn_5g;
    if (((0 as u32)) != (ucfg_policy_mgr_get_force_1x1((*(hdd_ctx)).psoc, (((&raw mut (is_force_1x1))) as *mut u8)))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: can't get force 1x1 flag\0".as_ptr()) as *const u8), ((b"hdd_set_sme_cfgs_related_to_plcy_mgr\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    ((*(sme_cfg)).csr_config).is_force_1x1 = ((is_force_1x1) as u32);
    if (((0 as u32)) != (ucfg_policy_mgr_get_allow_mcc_go_diff_bi((*(hdd_ctx)).psoc, (((&raw mut (allow_diff_bi))) as *mut u8)))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: can't get allow mcc go diff BI flag\0".as_ptr()) as *const u8), ((b"hdd_set_sme_cfgs_related_to_plcy_mgr\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    ((*(sme_cfg)).csr_config).fAllowMCCGODiffBI = allow_diff_bi;
    return (0 as u32);
}

// source line 843
unsafe extern "C" fn hdd_set_sap_mcc_chnl_avoid(mut sme_cfg: *mut sme_config_params, mut val: u8) -> u32 {
    return (0 as u32);
}

// source line 851
unsafe extern "C" fn hdd_set_sme_cfgs_related_to_mlme(mut hdd_ctx: *mut hdd_context, mut sme_cfg: *mut sme_config_params) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut wmm_mode: u8 = (0 as u8);
    let mut enable_mcc: u8 = (0 as u8);
    let mut sap_mcc_avoid: u8 = (0 as u8);
    let mut mcc_rts_cts: u8 = (0 as u8);
    let mut mcc_bcast_prob_rsp: u8 = (0 as u8);
    let mut mcast_mcc_rest_time: u32 = (0 as u32);
    let mut b80211e_enabled: bool = ((0 as i32)) != 0;
    status = ucfg_mlme_get_80211e_is_enabled((*(hdd_ctx)).psoc, (((&raw mut (b80211e_enabled))) as *mut bool));
    if (!((((0 as u32)) == (status)))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Get b80211e_enabled failed\0".as_ptr()) as *const u8), ((b"hdd_set_sme_cfgs_related_to_mlme\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    ((*(sme_cfg)).csr_config).Is11eSupportEnabled = b80211e_enabled;
    status = ucfg_mlme_get_wmm_mode((*(hdd_ctx)).psoc, (((&raw mut (wmm_mode))) as *mut u8));
    if (!((((0 as u32)) == (status)))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Get wmm_mode failed\0".as_ptr()) as *const u8), ((b"hdd_set_sme_cfgs_related_to_mlme\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    ((*(sme_cfg)).csr_config).WMMSupportMode = hdd_to_csr_wmm_mode(wmm_mode);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"wmm_mode=%d 802_11e_enabled=%d\0".as_ptr()) as *const u8), ((wmm_mode) as i32), ((b80211e_enabled) as i32));
    status = ucfg_mlme_get_mcc_feature((*(hdd_ctx)).psoc, (((&raw mut (enable_mcc))) as *mut u8));
    if (!((((0 as u32)) == (status)))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ucfg_mlme_get_mcc_feature fail, use def\0".as_ptr()) as *const u8), ((b"hdd_set_sme_cfgs_related_to_mlme\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    ((*(sme_cfg)).csr_config).fEnableMCCMode = enable_mcc;
    status = ucfg_mlme_get_mcc_rts_cts_prot((*(hdd_ctx)).psoc, (((&raw mut (mcc_rts_cts))) as *mut u8));
    if (!((((0 as u32)) == (status)))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ucfg_mlme_get_mcc_rts_cts_prot fail, use def\0".as_ptr()) as *const u8), ((b"hdd_set_sme_cfgs_related_to_mlme\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    ((*(sme_cfg)).csr_config).mcc_rts_cts_prot_enable = (mcc_rts_cts) != 0;
    status = ucfg_mlme_get_mcc_bcast_prob_resp((*(hdd_ctx)).psoc, (((&raw mut (mcc_bcast_prob_rsp))) as *mut u8));
    if (!((((0 as u32)) == (status)))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ucfg_mlme_get_mcc_bcast_prob_resp fail, use def\0".as_ptr()) as *const u8), ((b"hdd_set_sme_cfgs_related_to_mlme\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    ((*(sme_cfg)).csr_config).mcc_bcast_prob_resp_enable = (mcc_bcast_prob_rsp) != 0;
    status = ucfg_mlme_get_sta_miracast_mcc_rest_time((*(hdd_ctx)).psoc, (((&raw mut (mcast_mcc_rest_time))) as *mut u32));
    if (!((((0 as u32)) == (status)))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ucfg_mlme_get_sta_miracast_mcc_rest_time, use def\0".as_ptr()) as *const u8), ((b"hdd_set_sme_cfgs_related_to_mlme\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    ((*(sme_cfg)).csr_config).f_sta_miracast_mcc_rest_time_val = mcast_mcc_rest_time;
    status = ucfg_mlme_get_sap_mcc_chnl_avoid((*(hdd_ctx)).psoc, (((&raw mut (sap_mcc_avoid))) as *mut u8));
    if (!((((0 as u32)) == (status)))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ucfg_mlme_get_sap_mcc_chnl_avoid, use def\0".as_ptr()) as *const u8), ((b"hdd_set_sme_cfgs_related_to_mlme\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    status = hdd_set_sap_mcc_chnl_avoid(sme_cfg, sap_mcc_avoid);
    return status;
}

// source line 925
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_set_sme_config(mut hdd_ctx: *mut hdd_context) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut sme_config: *mut sme_config_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sme_config_params);
    let mut mac_handle: *mut opaque_mac_handle = (*(hdd_ctx)).mac_handle;
    let mut roam_scan_enabled: bool = false;
    let mut enable_dfs_scan: bool = ((1 as i32)) != 0;
    let mut disconnect_nud: bool = false;
    let mut channel_bonding_mode: u32 = 0 as u32;
    let mut ese_enabled: bool = false;
    let mut config: *mut hdd_config = (*(hdd_ctx)).config;
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl((*(hdd_ctx)).psoc, ((b"hdd_set_sme_config\0".as_ptr()) as *const u8), (((941 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((4 as i32)) as u32);
    }
    sme_config = ((__qdf_mem_malloc((1252u64), ((b"hdd_set_sme_config\0".as_ptr()) as *const u8), (((945 as i32)) as u32))) as *mut sme_config_params);
    if (!(!(sme_config).is_null())) {
        return (((2 as i32)) as u32);
    }
    ((*(sme_config)).csr_config).phyMode = hdd_cfg_xlate_to_csr_phy_mode((*(config)).dot11Mode);
    if (((((((((((*(config)).dot11Mode) == ((((1 as i32)) as u32)))) || ((((*(config)).dot11Mode) == ((((2 as i32)) as u32)))))) || ((((*(config)).dot11Mode) == ((((3 as i32)) as u32)))))) || ((((*(config)).dot11Mode) == ((((7 as i32)) as u32)))))) || ((((*(config)).dot11Mode) == ((((5 as i32)) as u32))))) {
        ((*(sme_config)).csr_config).channelBondingMode24GHz = (0 as u32);
        ((*(sme_config)).csr_config).channelBondingMode5GHz = (0 as u32);
    } else {
        ucfg_mlme_get_channel_bonding_24ghz((*(hdd_ctx)).psoc, (((&raw mut (channel_bonding_mode))) as *mut u32));
        ((*(sme_config)).csr_config).channelBondingMode24GHz = channel_bonding_mode;
        ucfg_mlme_get_channel_bonding_5ghz((*(hdd_ctx)).psoc, (((&raw mut (channel_bonding_mode))) as *mut u32));
        ((*(sme_config)).csr_config).channelBondingMode5GHz = channel_bonding_mode;
    }
    ((*(sme_config)).csr_config).send_smps_action = ((1 as i32)) != 0;
    ((*(sme_config)).csr_config).ProprietaryRatesEnabled = ((0 as i32)) != 0;
    ((*(sme_config)).csr_config).HeartbeatThresh50 = (((40 as i32)) as u32);
    ucfg_scan_cfg_get_dfs_chan_scan_allowed((*(hdd_ctx)).psoc, (((&raw mut (enable_dfs_scan))) as *mut bool));
    ((*(sme_config)).csr_config).fEnableDFSChnlScan = ((enable_dfs_scan) as u8);
    ((((*(sme_config)).csr_config).Csr11dinfo).Channels).numChannels = (0 as u8);
    hdd_set_power_save_offload_config(hdd_ctx);
    ucfg_mlme_is_ese_enabled((*(hdd_ctx)).psoc, (((&raw mut (ese_enabled))) as *mut bool));
    if ese_enabled {
        ucfg_mlme_set_fast_transition_enabled((*(hdd_ctx)).psoc, ((1 as i32)) != 0);
    }
    ucfg_mlme_is_roam_scan_offload_enabled((*(hdd_ctx)).psoc, (((&raw mut (roam_scan_enabled))) as *mut bool));
    if (!(roam_scan_enabled)) {
        ucfg_mlme_set_fast_roam_in_concurrency_enabled((*(hdd_ctx)).psoc, ((0 as i32)) != 0);
    }
    ((*(sme_config)).csr_config).max_intf_count = (*(hdd_ctx)).max_intf_count;
    hdd_set_fine_time_meas_cap(hdd_ctx);
    hdd_set_oem_6g_supported(hdd_ctx);
    cds_set_multicast_logging((*((*(hdd_ctx)).config)).multicast_host_fw_msgs);
    (((((*(mlme_obj)).cfg).lfr).rso_user_config).policy_params).dfs_mode = (((1 as i32)) as u32);
    (((((*(mlme_obj)).cfg).lfr).rso_user_config).policy_params).skip_unsafe_channels = ((0 as i32)) != 0;
    disconnect_nud = ucfg_dp_is_disconect_after_roam_fail((*(hdd_ctx)).psoc);
    (((*(mlme_obj)).cfg).lfr).disconnect_on_nud_roam_invoke_fail = disconnect_nud;
    status = hdd_set_sme_cfgs_related_to_mlme(hdd_ctx, sme_config);
    if (!((((0 as u32)) == (status)))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hdd_set_sme_cfgs_related_to_mlme() fail: %d\0".as_ptr()) as *const u8), ((b"hdd_set_sme_config\0".as_ptr()) as *const u8), status);
    }
    status = hdd_set_sme_cfgs_related_to_plcy_mgr(hdd_ctx, sme_config);
    if (!((((0 as u32)) == (status)))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hdd_set_sme_cfgs_related_to_plcy_mgr fail: %d\0".as_ptr()) as *const u8), ((b"hdd_set_sme_config\0".as_ptr()) as *const u8), status);
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"dot11Mode=%d\0".as_ptr()) as *const u8), (*(config)).dot11Mode);
    status = sme_update_config(mac_handle, sme_config);
    if (!((((0 as u32)) == (status)))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sme_update_config() failure: %d\0".as_ptr()) as *const u8), ((b"hdd_set_sme_config\0".as_ptr()) as *const u8), status);
    }
    __qdf_mem_free(((sme_config) as *mut core::ffi::c_void));
    return status;
}

// source line 1041
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_cfg_get_global_config(mut hdd_ctx: *mut hdd_context, mut buf: *mut u8, mut buflen: i32) {
    ucfg_cfg_store_print((*(hdd_ctx)).psoc);
    snprintf(buf, ((buflen) as u64), ((b"WLAN configuration written to debug log\0".as_ptr()) as *const u8));
}

// source line 1056
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_cfg_print_global_config(mut hdd_ctx: *mut hdd_context) {
    let mut status: u32 = ucfg_cfg_store_print((*(hdd_ctx)).psoc);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to log cfg ini\0".as_ptr()) as *const u8), ((b"hdd_cfg_print_global_config\0".as_ptr()) as *const u8));
    }
}

// source line 1072
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_get_pmkid_modes(mut hdd_ctx: *mut hdd_context, mut pmkid_modes: *mut pmkid_mode_bits) {
    let mut cur_pmkid_modes: u32 = 0 as u32;
    let mut status: u32 = ucfg_mlme_get_pmkid_modes((*(hdd_ctx)).psoc, (((&raw mut (cur_pmkid_modes))) as *mut u32));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: get pmkid modes fail\0".as_ptr()) as *const u8), ((b"hdd_get_pmkid_modes\0".as_ptr()) as *const u8));
    }
    pmkid_mode_bits::__bf_set_fw_okc(((pmkid_modes) as *mut pmkid_mode_bits), (((if (((cur_pmkid_modes) & ((((1 as i32)) as u32)))) != 0 { (1 as i32) } else { (0 as i32) })) as u32));
    pmkid_mode_bits::__bf_set_fw_pmksa_cache(((pmkid_modes) as *mut pmkid_mode_bits), (((if (((cur_pmkid_modes) & ((((2 as i32)) as u32)))) != 0 { (1 as i32) } else { (0 as i32) })) as u32));
}

// source line 1089
unsafe extern "C" fn hdd_populate_vdev_nss(mut user_cfg: *mut wlan_mlme_nss_chains, mut tx_nss: u8, mut rx_nss: u8, mut band: u32) {
    (*((((&raw mut (*(user_cfg)).rx_nss)) as *mut u32)).wrapping_offset((band) as isize)) = ((rx_nss) as u32);
    (*((((&raw mut (*(user_cfg)).tx_nss)) as *mut u32)).wrapping_offset((band) as isize)) = ((tx_nss) as u32);
}

// source line 1098
unsafe extern "C" fn hdd_set_nss_params(mut link_info: *mut wlan_hdd_link_info, mut tx_nss: u8, mut rx_nss: u8) -> u32 {
    let mut band: u32 = 0 as u32;
    let mut user_cfg: wlan_mlme_nss_chains = core::mem::zeroed::<wlan_mlme_nss_chains>();
    let mut mac_handle: *mut opaque_mac_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut opaque_mac_handle);
    let mut adapter: *mut hdd_adapter = (*(link_info)).adapter;
    let mut hdd_ctx: *mut hdd_context = (*(adapter)).hdd_ctx;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    qdf_mem_zero((((((&raw mut (user_cfg))) as *mut wlan_mlme_nss_chains)) as *mut core::ffi::c_void), (((56u64)) as u32));
    mac_handle = (*(hdd_ctx)).mac_handle;
    if (!(!(mac_handle).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL MAC handle\0".as_ptr()) as *const u8), ((b"hdd_set_nss_params\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_pdev((*(hdd_ctx)).pdev, (*(link_info)).vdev_id, (((5 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL %d\0".as_ptr()) as *const u8), ((b"hdd_set_nss_params\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32));
        return (((4 as i32)) as u32);
    }
    if (((((((*(adapter)).device_mode) != ((((1 as i32)) as u32)))) && ((((*(adapter)).device_mode) != ((((3 as i32)) as u32)))))) && (((((((tx_nss) as i32)) > (((wlan_vdev_mlme_get_nss(vdev)) as i32)))) || (((((rx_nss) as i32)) > (((wlan_vdev_mlme_get_nss(vdev)) as i32))))))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Given tx nss/rx nss is greater than intersected nss = %d\0".as_ptr()) as *const u8), ((b"hdd_set_nss_params\0".as_ptr()) as *const u8), ((wlan_vdev_mlme_get_nss(vdev)) as i32));
        wlan_objmgr_vdev_release_ref(vdev, (((5 as i32)) as u32));
        return (((16 as i32)) as u32);
    }
    wlan_objmgr_vdev_release_ref(vdev, (((5 as i32)) as u32));
    {
        band = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = band; let __nv = (__old).wrapping_add(1); band = __nv; __old }; }
            if !(((band) < ((((2 as i32)) as u32)))) { break '__kf_loop_1; }
            hdd_populate_vdev_nss((((&raw mut (user_cfg))) as *mut wlan_mlme_nss_chains), tx_nss, rx_nss, band);
        }
    }
    if (((0 as u32)) != (sme_nss_chains_update(mac_handle, (((&raw mut (user_cfg))) as *mut wlan_mlme_nss_chains), (*(link_info)).vdev_id))) {
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 1149
unsafe extern "C" fn hdd_update_nss_in_vdev(mut link_info: *mut wlan_hdd_link_info, mut mac_handle: *mut opaque_mac_handle, mut tx_nss: u8, mut rx_nss: u8) {
    let mut band: u8 = 0 as u8;
    let mut max_supp_nss: u8 = (((2 as i32)) as u8);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut adapter: *mut hdd_adapter = (*(link_info)).adapter;
    {
        band = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = band; let __nv = (__old).wrapping_add(1); band = __nv; __old }; }
            if !(((((band) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            sme_update_nss_in_mlme_cfg(mac_handle, rx_nss, tx_nss, (*(adapter)).device_mode, ((band) as u32));
            sme_update_vdev_type_nss(mac_handle, max_supp_nss, ((band) as u32));
        }
    }
    vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((6 as i32)) as u32), ((b"hdd_update_nss_in_vdev\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        return;
    }
    hdd_store_nss_chains_cfg_in_vdev((*(adapter)).hdd_ctx, vdev);
    __hdd_objmgr_put_vdev_by_user(vdev, (((6 as i32)) as u32), ((b"hdd_update_nss_in_vdev\0".as_ptr()) as *const u8));
}

// source line 1180
unsafe extern "C" fn hdd_set_sap_nss_params(mut link_info: *mut wlan_hdd_link_info, mut mac_handle: *mut opaque_mac_handle, mut tx_nss: u8, mut rx_nss: u8) {
    hdd_update_nss_in_vdev(link_info, mac_handle, tx_nss, rx_nss);
    hdd_restart_sap(link_info);
}

// source line 1198
unsafe extern "C" fn hdd_get_sap_rx_nss(mut link_info: *mut wlan_hdd_link_info, mut rx_nss: *mut u8) -> u32 {
    let mut hdd_ctx: *mut hdd_context = (*((*(link_info)).adapter)).hdd_ctx;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut dynamic_cfg: *mut wlan_mlme_nss_chains = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_nss_chains);
    let mut operating_band: u32 = 0 as u32;
    let mut mac_handle: *mut opaque_mac_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut opaque_mac_handle);
    let mut vdev_nss: u8 = 0 as u8;
    mac_handle = (*(hdd_ctx)).mac_handle;
    if (!(!(mac_handle).is_null())) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"NULL MAC handle\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    operating_band = ((hdd_get_sap_operating_band_by_link_info(link_info)) as u32);
    if ((operating_band) == ((((3 as i32)) as u32))) {
        return (((4 as i32)) as u32);
    }
    vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((6 as i32)) as u32), ((b"hdd_get_sap_rx_nss\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        return (((4 as i32)) as u32);
    }
    sme_get_sap_vdev_type_nss(mac_handle, (((&raw mut (vdev_nss))) as *mut u8), operating_band);
    if (*(hdd_ctx)).dynamic_nss_chains_support {
        dynamic_cfg = mlme_get_dynamic_vdev_config(vdev);
        if (!(!(dynamic_cfg).is_null())) {
            __hdd_objmgr_put_vdev_by_user(vdev, (((6 as i32)) as u32), ((b"hdd_get_sap_rx_nss\0".as_ptr()) as *const u8));
            __qdf_trace_noop((((51 as i32)) as u32), ((b"nss chain dynamic config NULL\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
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
                __qdf_trace_noop((((51 as i32)) as u32), ((b"Band %d Not 2G or 5G\0".as_ptr()) as *const u8), operating_band);
                break '__kf_sw_1;
            },
        }
    } else {
        (*(rx_nss)) = vdev_nss;
    }
    __hdd_objmgr_put_vdev_by_user(vdev, (((6 as i32)) as u32), ((b"hdd_get_sap_rx_nss\0".as_ptr()) as *const u8));
    return (0 as u32);
}

// source line 1258
unsafe extern "C" fn hdd_get_sap_tx_nss(mut link_info: *mut wlan_hdd_link_info, mut tx_nss: *mut u8) -> u32 {
    let mut hdd_ctx: *mut hdd_context = (*((*(link_info)).adapter)).hdd_ctx;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut dynamic_cfg: *mut wlan_mlme_nss_chains = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_nss_chains);
    let mut operating_band: u32 = 0 as u32;
    let mut mac_handle: *mut opaque_mac_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut opaque_mac_handle);
    let mut vdev_nss: u8 = 0 as u8;
    mac_handle = (*(hdd_ctx)).mac_handle;
    if (!(!(mac_handle).is_null())) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"NULL MAC handle\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    operating_band = ((hdd_get_sap_operating_band_by_link_info(link_info)) as u32);
    if ((operating_band) == ((((3 as i32)) as u32))) {
        return (((4 as i32)) as u32);
    }
    vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((6 as i32)) as u32), ((b"hdd_get_sap_tx_nss\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        return (((4 as i32)) as u32);
    }
    sme_get_sap_vdev_type_nss(mac_handle, (((&raw mut (vdev_nss))) as *mut u8), operating_band);
    if (*(hdd_ctx)).dynamic_nss_chains_support {
        dynamic_cfg = mlme_get_dynamic_vdev_config(vdev);
        if (!(!(dynamic_cfg).is_null())) {
            __hdd_objmgr_put_vdev_by_user(vdev, (((6 as i32)) as u32), ((b"hdd_get_sap_tx_nss\0".as_ptr()) as *const u8));
            __qdf_trace_noop((((51 as i32)) as u32), ((b"nss chain dynamic config NULL\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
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
                __qdf_trace_noop((((51 as i32)) as u32), ((b"Band %d Not 2G or 5G\0".as_ptr()) as *const u8), operating_band);
                break '__kf_sw_1;
            },
        }
    } else {
        (*(tx_nss)) = vdev_nss;
    }
    __hdd_objmgr_put_vdev_by_user(vdev, (((6 as i32)) as u32), ((b"hdd_get_sap_tx_nss\0".as_ptr()) as *const u8));
    return (0 as u32);
}

// source line 1309
unsafe extern "C" fn hdd_get_sap_restart_required_for_nss(mut link_info: *mut wlan_hdd_link_info, mut tx_nss: u8, mut rx_nss: u8) -> bool {
    let mut hdd_ctx: *mut hdd_context = (*((*(link_info)).adapter)).hdd_ctx;
    let mut rx_prev: u8 = 0 as u8;
    let mut tx_prev: u8 = 0 as u8;
    let mut restart_sap: bool = ((0 as i32)) != 0;
    ucfg_mlme_get_restart_sap_on_dynamic_nss_chains_cfg((*(hdd_ctx)).psoc, (((&raw mut (restart_sap))) as *mut bool));
    if (!(restart_sap)) {
        return ((0 as i32)) != 0;
    }
    hdd_get_sap_rx_nss(link_info, (((&raw mut (rx_prev))) as *mut u8));
    hdd_get_sap_tx_nss(link_info, (((&raw mut (tx_prev))) as *mut u8));
    if ((((((rx_prev) as i32)) != (((rx_nss) as i32)))) && (((((tx_prev) as i32)) != (((tx_nss) as i32))))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 1330
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_update_nss(mut link_info: *mut wlan_hdd_link_info, mut tx_nss: u8, mut rx_nss: u8) -> u32 {
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut rx_supp_data_rate: u32 = 0 as u32;
    let mut tx_supp_data_rate: u32 = 0 as u32;
    let mut status: bool = false;
    let mut qdf_status: u32 = 0 as u32;
    let mut val_len: u64 = 0 as u64;
    let mut ht_cap_info: mlme_ht_capabilities_info = core::mem::zeroed::<mlme_ht_capabilities_info>();
    let mut mcs_set: [u8; 16] = core::mem::zeroed::<[u8; 16]>();
    let mut mcs_set_temp: [u8; 16] = core::mem::zeroed::<[u8; 16]>();
    let mut enable2x2: u8 = 0 as u8;
    let mut mac_handle: *mut opaque_mac_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut opaque_mac_handle);
    let mut bval: bool = false;
    let mut restart_sap: bool = false;
    '__lbl_skip_ht_cap_update: {
        adapter = (*(link_info)).adapter;
        hdd_ctx = (*(adapter)).hdd_ctx;
        status = ((1 as i32)) != 0;
        mcs_set = { let mut __init: [u8; 16] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
        bval = ((0 as i32)) != 0;
        restart_sap = ((0 as i32)) != 0;
        if ((((((((tx_nss) as i32)) == ((2 as i32)))) || (((((rx_nss) as i32)) == ((2 as i32)))))) && ((((*(hdd_ctx)).num_rf_chains) != ((((2 as i32)) as u32))))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No support for 2 spatial streams\0".as_ptr()) as *const u8), ((b"hdd_update_nss\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        if ((((((tx_nss) as i32)) > ((2 as i32)))) || (((((rx_nss) as i32)) > ((2 as i32))))) {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Cannot support tx_nss: %d rx_nss: %d\0".as_ptr()) as *const u8), ((tx_nss) as i32), ((rx_nss) as i32));
            return (((4 as i32)) as u32);
        }
        qdf_status = ucfg_mlme_get_vht_enable2x2((*(hdd_ctx)).psoc, (((&raw mut (bval))) as *mut bool));
        if (!((((0 as u32)) == (qdf_status)))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to get vht_enable2x2\0".as_ptr()) as *const u8), ((b"hdd_update_nss\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        mac_handle = (*(hdd_ctx)).mac_handle;
        if (!(!(mac_handle).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL MAC handle\0".as_ptr()) as *const u8), ((b"hdd_update_nss\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        if (*(hdd_ctx)).dynamic_nss_chains_support {
            restart_sap = hdd_get_sap_restart_required_for_nss(link_info, tx_nss, rx_nss);
            if (((((((*(adapter)).device_mode) == ((((1 as i32)) as u32)))) || ((((*(adapter)).device_mode) == ((((3 as i32)) as u32)))))) && ((((restart_sap) as i32)) != 0)) {
                if ((((((((tx_nss) as i32)) == ((2 as i32)))) && (((((rx_nss) as i32)) == ((2 as i32)))))) || (((((((tx_nss) as i32)) == ((1 as i32)))) && (((((rx_nss) as i32)) == ((1 as i32))))))) {
                    hdd_set_sap_nss_params(link_info, mac_handle, tx_nss, rx_nss);
                    return (0 as u32);
                }
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_nss %d rx_nss %d not supported \0".as_ptr()) as *const u8), ((b"hdd_update_nss\0".as_ptr()) as *const u8), ((tx_nss) as i32), ((rx_nss) as i32));
                return (((16 as i32)) as u32);
            }
            if hdd_is_vdev_in_conn_state(link_info) {
                return hdd_set_nss_params(link_info, tx_nss, rx_nss);
            }
            if ((((tx_nss) as i32)) != (((rx_nss) as i32))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TX NSS = %d, RX NSS  = %d value mismatch, doesn't support asymmetric config in disconnected state\0".as_ptr()) as *const u8), ((b"hdd_update_nss\0".as_ptr()) as *const u8), ((tx_nss) as i32), ((rx_nss) as i32));
                return (((16 as i32)) as u32);
            }
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Vdev %d in disconnect state, changing ini nss params\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32));
            if (!(bval)) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Nss in 1x1, no change required, 2x2 mode disabled\0".as_ptr()) as *const u8), ((b"hdd_update_nss\0".as_ptr()) as *const u8));
                return (0 as u32);
            }
            hdd_update_nss_in_vdev(link_info, mac_handle, tx_nss, rx_nss);
            sme_set_nss_capability(mac_handle, (*(link_info)).vdev_id, rx_nss, (*(adapter)).device_mode);
            return (0 as u32);
        }
        enable2x2 = (((if ((((rx_nss) as i32)) == ((2 as i32))) { (1 as i32) } else { (0 as i32) })) as u8);
        if ((((bval) as i32)) == (((enable2x2) as i32))) {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"NSS same as requested\0".as_ptr()) as *const u8));
            return (0 as u32);
        }
        if sme_is_any_session_in_connected_state(mac_handle) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Connected sessions present, Do not change NSS\0".as_ptr()) as *const u8), ((b"hdd_update_nss\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        qdf_status = ucfg_mlme_set_vht_enable2x2((*(hdd_ctx)).psoc, (enable2x2) != 0);
        if (!((((0 as u32)) == (qdf_status)))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set vht_enable2x2\0".as_ptr()) as *const u8), ((b"hdd_update_nss\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        if ((((((tx_nss) as i32)) == ((1 as i32)))) && (((((rx_nss) as i32)) == ((2 as i32))))) {
            rx_supp_data_rate = (((780 as i32)) as u32);
            tx_supp_data_rate = (((390 as i32)) as u32);
        } else {
            if (enable2x2) != 0 {
                rx_supp_data_rate = (((780 as i32)) as u32);
                tx_supp_data_rate = (((780 as i32)) as u32);
            } else {
                rx_supp_data_rate = (((390 as i32)) as u32);
                tx_supp_data_rate = (((390 as i32)) as u32);
            }
        }
        qdf_status = ucfg_mlme_cfg_set_vht_rx_supp_data_rate((*(hdd_ctx)).psoc, rx_supp_data_rate);
        if (!((((0 as u32)) == (qdf_status)))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set rx_supp_data_rate\0".as_ptr()) as *const u8), ((b"hdd_update_nss\0".as_ptr()) as *const u8));
            status = ((0 as i32)) != 0;
        }
        qdf_status = ucfg_mlme_cfg_set_vht_tx_supp_data_rate((*(hdd_ctx)).psoc, tx_supp_data_rate);
        if (!((((0 as u32)) == (qdf_status)))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set tx_supp_data_rate\0".as_ptr()) as *const u8), ((b"hdd_update_nss\0".as_ptr()) as *const u8));
            status = ((0 as i32)) != 0;
        }
        qdf_status = ucfg_mlme_get_ht_cap_info((*(hdd_ctx)).psoc, (((&raw mut (ht_cap_info))) as *mut mlme_ht_capabilities_info));
        if (!((((0 as u32)) == (qdf_status)))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get HT Cap info\0".as_ptr()) as *const u8), ((b"hdd_update_nss\0".as_ptr()) as *const u8));
            break '__lbl_skip_ht_cap_update;
        }
        if (!(((((((*(hdd_ctx)).ht_tx_stbc_supported) as i32)) != 0) && ((((enable2x2) as i32)) != 0)))) {
            mlme_ht_capabilities_info::__bf_set_tx_stbc((((&raw mut (ht_cap_info))) as *mut mlme_ht_capabilities_info), (0 as u16));
        } else {
            qdf_status = ucfg_mlme_cfg_get_vht_tx_stbc((*(hdd_ctx)).psoc, (((&raw mut (bval))) as *mut bool));
            if (!((((0 as u32)) == (qdf_status)))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get vht_tx_stbc\0".as_ptr()) as *const u8), ((b"hdd_update_nss\0".as_ptr()) as *const u8));
                mlme_ht_capabilities_info::__bf_set_tx_stbc((((&raw mut (ht_cap_info))) as *mut mlme_ht_capabilities_info), ((bval) as u16));
            }
        }
        qdf_status = ucfg_mlme_set_ht_cap_info((*(hdd_ctx)).psoc, ht_cap_info);
        if (!((((0 as u32)) == (qdf_status)))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Could not set the HT_CAP_INFO\0".as_ptr()) as *const u8), ((b"hdd_update_nss\0".as_ptr()) as *const u8));
        }
    } // label: skip_ht_cap_update
    qdf_status = ucfg_mlme_update_nss_vht_cap((*(hdd_ctx)).psoc);
    if (!((((0 as u32)) == (qdf_status)))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set update_nss_vht_cap\0".as_ptr()) as *const u8), ((b"hdd_update_nss\0".as_ptr()) as *const u8));
        status = ((0 as i32)) != 0;
    }
    val_len = (((16 as i32)) as u64);
    qdf_status = ucfg_mlme_get_supported_mcs_set((*(hdd_ctx)).psoc, (((&raw mut (mcs_set_temp))) as *mut u8), (((&raw mut (val_len))) as *mut u64));
    if (((0 as u32)) == (qdf_status)) {
        (*((((&raw mut (mcs_set))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw mut (mcs_set_temp))) as *mut u8)).wrapping_offset(((0 as i32)) as isize));
        if (enable2x2) != 0 {
            {
                val_len = (0 as u64);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = val_len; let __nv = (__old).wrapping_add(1); val_len = __nv; __old }; }
                    if !(((val_len) < (((rx_nss) as u64)))) { break '__kf_loop_1; }
                    (*((((&raw mut (mcs_set))) as *mut u8)).wrapping_offset((val_len) as isize)) = (((255 as i32)) as u8);
                }
            }
        }
        if ((ucfg_mlme_set_supported_mcs_set((*(hdd_ctx)).psoc, (((&raw mut (mcs_set))) as *mut u8), (((16 as i32)) as u64))) == ((((16 as i32)) as u32))) {
            status = ((0 as i32)) != 0;
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Could not pass on MCS SET to CFG\0".as_ptr()) as *const u8), ((b"hdd_update_nss\0".as_ptr()) as *const u8));
        }
    } else {
        status = ((0 as i32)) != 0;
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Could not get MCS SET from CFG\0".as_ptr()) as *const u8), ((b"hdd_update_nss\0".as_ptr()) as *const u8));
    }
    sme_set_nss_capability(mac_handle, (*(link_info)).vdev_id, rx_nss, (*(adapter)).device_mode);
    if (((0 as u32)) != (sme_update_nss(mac_handle, rx_nss))) {
        status = ((0 as i32)) != 0;
    }
    hdd_set_policy_mgr_user_cfg(hdd_ctx);
    return (((if ((((status) as i32)) == ((0 as i32))) { (16 as i32) } else { (0 as i32) })) as u32);
    0 as u32
}

// source line 1529
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_get_nss(mut adapter: *mut hdd_adapter, mut nss: *mut u8) -> u32 {
    let mut hdd_ctx: *mut hdd_context = (*(adapter)).hdd_ctx;
    let mut bval: bool = false;
    let mut status: u32 = (0 as u32);
    if (*(hdd_ctx)).dynamic_nss_chains_support {
        let mut nss_2g: u8 = 0 as u8;
        let mut nss_5g: u8 = 0 as u8;
        sme_get_vdev_type_nss((*(adapter)).device_mode, (((&raw mut (nss_2g))) as *mut u8), (((&raw mut (nss_5g))) as *mut u8));
        (*(nss)) = nss_2g;
    } else {
        status = ucfg_mlme_get_vht_enable2x2((*(hdd_ctx)).psoc, (((&raw mut (bval))) as *mut bool));
        if (!((((0 as u32)) == (status)))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to get vht_enable2x2\0".as_ptr()) as *const u8), ((b"hdd_get_nss\0".as_ptr()) as *const u8));
            return status;
        }
        (*(nss)) = (((if (((bval) as i32)) != 0 { (2 as i32) } else { (1 as i32) })) as u8);
        if (((!(policy_mgr_is_hw_dbs_2x2_capable((*(hdd_ctx)).psoc)))) && ((((policy_mgr_is_current_hwmode_dbs((*(hdd_ctx)).psoc)) as i32)) != 0)) {
            (*(nss)) = (((((((*(nss))) as i32)).wrapping_sub((1 as i32)))) as u8);
        }
    }
    return status;
}

// source line 1572
unsafe extern "C" fn hdd_get_sap_num_tx_chains(mut link_info: *mut wlan_hdd_link_info, mut tx_chains: *mut u8) -> u32 {
    let mut hdd_ctx: *mut hdd_context = (*((*(link_info)).adapter)).hdd_ctx;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut dynamic_cfg: *mut wlan_mlme_nss_chains = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_nss_chains);
    let mut operating_band: u32 = 0 as u32;
    let mut mac_handle: *mut opaque_mac_handle = (*(hdd_ctx)).mac_handle;
    if (!(!(mac_handle).is_null())) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"NULL MAC handle\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    operating_band = ((hdd_get_sap_operating_band_by_link_info(link_info)) as u32);
    if ((operating_band) == ((((3 as i32)) as u32))) {
        return (((4 as i32)) as u32);
    }
    vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((6 as i32)) as u32), ((b"hdd_get_sap_num_tx_chains\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        return (((4 as i32)) as u32);
    }
    if (*(hdd_ctx)).dynamic_nss_chains_support {
        dynamic_cfg = mlme_get_dynamic_vdev_config(vdev);
        if (!(!(dynamic_cfg).is_null())) {
            __hdd_objmgr_put_vdev_by_user(vdev, (((6 as i32)) as u32), ((b"hdd_get_sap_num_tx_chains\0".as_ptr()) as *const u8));
            __qdf_trace_noop((((51 as i32)) as u32), ((b"nss chain dynamic config NULL\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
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
                __qdf_trace_noop((((51 as i32)) as u32), ((b"Band %d Not 2G or 5G\0".as_ptr()) as *const u8), operating_band);
                break '__kf_sw_1;
            },
        }
    }
    __hdd_objmgr_put_vdev_by_user(vdev, (((6 as i32)) as u32), ((b"hdd_get_sap_num_tx_chains\0".as_ptr()) as *const u8));
    return (0 as u32);
}

// source line 1631
unsafe extern "C" fn hdd_get_sta_num_tx_chains(mut link_info: *mut wlan_hdd_link_info, mut tx_chains: *mut u8) -> u32 {
    let mut hdd_ctx: *mut hdd_context = (*((*(link_info)).adapter)).hdd_ctx;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut status: u32 = 0 as u32;
    vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((6 as i32)) as u32), ((b"hdd_get_sta_num_tx_chains\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        return (((4 as i32)) as u32);
    }
    status = ucfg_mlme_get_sta_num_tx_chains((*(hdd_ctx)).psoc, vdev, tx_chains);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get sta_tx_nss\0".as_ptr()) as *const u8), ((b"hdd_get_sta_num_tx_chains\0".as_ptr()) as *const u8));
    }
    __hdd_objmgr_put_vdev_by_user(vdev, (((6 as i32)) as u32), ((b"hdd_get_sta_num_tx_chains\0".as_ptr()) as *const u8));
    return status;
}

// source line 1662
unsafe extern "C" fn hdd_get_sta_tx_nss(mut link_info: *mut wlan_hdd_link_info, mut tx_nss: *mut u8) -> u32 {
    let mut hdd_ctx: *mut hdd_context = (*((*(link_info)).adapter)).hdd_ctx;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut status: u32 = 0 as u32;
    vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((6 as i32)) as u32), ((b"hdd_get_sta_tx_nss\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        return (((4 as i32)) as u32);
    }
    status = ucfg_mlme_get_sta_tx_nss((*(hdd_ctx)).psoc, vdev, tx_nss);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get sta_tx_nss\0".as_ptr()) as *const u8), ((b"hdd_get_sta_tx_nss\0".as_ptr()) as *const u8));
    }
    __hdd_objmgr_put_vdev_by_user(vdev, (((6 as i32)) as u32), ((b"hdd_get_sta_tx_nss\0".as_ptr()) as *const u8));
    return status;
}

// source line 1681
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_get_num_tx_chains(mut link_info: *mut wlan_hdd_link_info, mut tx_chains: *mut u8) -> u32 {
    let mut adapter: *mut hdd_adapter = (*(link_info)).adapter;
    let mut status: u32 = (0 as u32);
    if (((((*(adapter)).device_mode) == ((((1 as i32)) as u32)))) || ((((*(adapter)).device_mode) == ((((3 as i32)) as u32))))) {
        status = hdd_get_sap_num_tx_chains(link_info, tx_chains);
    } else {
        status = hdd_get_sta_num_tx_chains(link_info, tx_chains);
    }
    return status;
}

// source line 1696
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_get_tx_nss(mut link_info: *mut wlan_hdd_link_info, mut tx_nss: *mut u8) -> u32 {
    let mut adapter: *mut hdd_adapter = (*(link_info)).adapter;
    let mut status: u32 = (0 as u32);
    if (((((*(adapter)).device_mode) == ((((1 as i32)) as u32)))) || ((((*(adapter)).device_mode) == ((((3 as i32)) as u32))))) {
        status = hdd_get_sap_tx_nss(link_info, tx_nss);
    } else {
        status = hdd_get_sta_tx_nss(link_info, tx_nss);
    }
    return status;
}

// source line 1720
unsafe extern "C" fn hdd_get_sap_num_rx_chains(mut link_info: *mut wlan_hdd_link_info, mut rx_chains: *mut u8) -> u32 {
    let mut hdd_ctx: *mut hdd_context = (*((*(link_info)).adapter)).hdd_ctx;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut dynamic_cfg: *mut wlan_mlme_nss_chains = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_nss_chains);
    let mut operating_band: u32 = 0 as u32;
    let mut mac_handle: *mut opaque_mac_handle = (*(hdd_ctx)).mac_handle;
    if (!(!(mac_handle).is_null())) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"NULL MAC handle\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    operating_band = ((hdd_get_sap_operating_band_by_link_info(link_info)) as u32);
    if ((operating_band) == ((((3 as i32)) as u32))) {
        return (((4 as i32)) as u32);
    }
    vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((6 as i32)) as u32), ((b"hdd_get_sap_num_rx_chains\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        return (((4 as i32)) as u32);
    }
    if (*(hdd_ctx)).dynamic_nss_chains_support {
        dynamic_cfg = mlme_get_dynamic_vdev_config(vdev);
        if (!(!(dynamic_cfg).is_null())) {
            __hdd_objmgr_put_vdev_by_user(vdev, (((6 as i32)) as u32), ((b"hdd_get_sap_num_rx_chains\0".as_ptr()) as *const u8));
            __qdf_trace_noop((((51 as i32)) as u32), ((b"nss chain dynamic config NULL\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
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
                __qdf_trace_noop((((51 as i32)) as u32), ((b"Band %d Not 2G or 5G\0".as_ptr()) as *const u8), operating_band);
                break '__kf_sw_1;
            },
        }
    }
    __hdd_objmgr_put_vdev_by_user(vdev, (((6 as i32)) as u32), ((b"hdd_get_sap_num_rx_chains\0".as_ptr()) as *const u8));
    return (0 as u32);
}

// source line 1780
unsafe extern "C" fn hdd_get_sta_num_rx_chains(mut link_info: *mut wlan_hdd_link_info, mut rx_chains: *mut u8) -> u32 {
    let mut hdd_ctx: *mut hdd_context = (*((*(link_info)).adapter)).hdd_ctx;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut status: u32 = 0 as u32;
    vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((6 as i32)) as u32), ((b"hdd_get_sta_num_rx_chains\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        return (((4 as i32)) as u32);
    }
    status = ucfg_mlme_get_sta_num_rx_chains((*(hdd_ctx)).psoc, vdev, rx_chains);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get sta_rx_nss\0".as_ptr()) as *const u8), ((b"hdd_get_sta_num_rx_chains\0".as_ptr()) as *const u8));
    }
    __hdd_objmgr_put_vdev_by_user(vdev, (((6 as i32)) as u32), ((b"hdd_get_sta_num_rx_chains\0".as_ptr()) as *const u8));
    return status;
}

// source line 1812
unsafe extern "C" fn hdd_get_sta_rx_nss(mut link_info: *mut wlan_hdd_link_info, mut rx_nss: *mut u8) -> u32 {
    let mut hdd_ctx: *mut hdd_context = (*((*(link_info)).adapter)).hdd_ctx;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut status: u32 = 0 as u32;
    vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((6 as i32)) as u32), ((b"hdd_get_sta_rx_nss\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        return (((4 as i32)) as u32);
    }
    status = wlan_mlme_get_sta_rx_nss((*(hdd_ctx)).psoc, vdev, rx_nss);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get sta_rx_nss\0".as_ptr()) as *const u8), ((b"hdd_get_sta_rx_nss\0".as_ptr()) as *const u8));
    }
    __hdd_objmgr_put_vdev_by_user(vdev, (((6 as i32)) as u32), ((b"hdd_get_sta_rx_nss\0".as_ptr()) as *const u8));
    return status;
}

// source line 1831
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_get_num_rx_chains(mut link_info: *mut wlan_hdd_link_info, mut rx_chains: *mut u8) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut adapter: *mut hdd_adapter = (*(link_info)).adapter;
    if (((((*(adapter)).device_mode) == ((((1 as i32)) as u32)))) || ((((*(adapter)).device_mode) == ((((3 as i32)) as u32))))) {
        status = hdd_get_sap_num_rx_chains(link_info, rx_chains);
    } else {
        status = hdd_get_sta_num_rx_chains(link_info, rx_chains);
    }
    return status;
}

// source line 1846
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_get_rx_nss(mut link_info: *mut wlan_hdd_link_info, mut rx_nss: *mut u8) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut adapter: *mut hdd_adapter = (*(link_info)).adapter;
    if (((((*(adapter)).device_mode) == ((((1 as i32)) as u32)))) || ((((*(adapter)).device_mode) == ((((3 as i32)) as u32))))) {
        status = hdd_get_sap_rx_nss(link_info, rx_nss);
    } else {
        status = hdd_get_sta_rx_nss(link_info, rx_nss);
    }
    return status;
}

// source line 1860
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_phymode_to_vendor_mode(mut csr_phy_mode: u32, mut vendor_phy_mode: *mut u32) -> i32 {
    match ((csr_phy_mode) as i128) {
        1024 | 8192 | 16384 => '__kf_sw_1: {
            (*(vendor_phy_mode)) = (0 as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            (*(vendor_phy_mode)) = (((3 as i32)) as u32);
            break '__kf_sw_1;
        },
        4 | 128 => '__kf_sw_1: {
            (*(vendor_phy_mode)) = (((4 as i32)) as u32);
            break '__kf_sw_1;
        },
        8 | 32 => '__kf_sw_1: {
            (*(vendor_phy_mode)) = (((5 as i32)) as u32);
            break '__kf_sw_1;
        },
        16 | 64 => '__kf_sw_1: {
            (*(vendor_phy_mode)) = (((6 as i32)) as u32);
            break '__kf_sw_1;
        },
        256 | 512 => '__kf_sw_1: {
            (*(vendor_phy_mode)) = (((21 as i32)) as u32);
            break '__kf_sw_1;
        },
        2048 | 4096 => '__kf_sw_1: {
            (*(vendor_phy_mode)) = (((28 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Not supported mode %d\0".as_ptr()) as *const u8), ((b"hdd_phymode_to_vendor_mode\0".as_ptr()) as *const u8), csr_phy_mode);
            return ((22 as i32)).wrapping_neg();
        },
    }
    return (0 as i32);
}

// source line 1901
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_vendor_mode_to_phymode(mut vendor_phy_mode: u32, mut csr_phy_mode: *mut u32) -> i32 {
    match ((vendor_phy_mode) as i128) {
        0 | 1 | 2 => '__kf_sw_1: {
            (*(csr_phy_mode)) = (((1024 as i32)) as u32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            (*(csr_phy_mode)) = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            (*(csr_phy_mode)) = (((4 as i32)) as u32);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            (*(csr_phy_mode)) = (((8 as i32)) as u32);
            break '__kf_sw_1;
        },
        11 | 14 | 12 | 13 | 7 | 10 | 8 | 9 | 6 => '__kf_sw_1: {
            (*(csr_phy_mode)) = (((16 as i32)) as u32);
            break '__kf_sw_1;
        },
        15 | 18 | 16 | 17 | 19 | 20 | 21 => '__kf_sw_1: {
            (*(csr_phy_mode)) = (((256 as i32)) as u32);
            break '__kf_sw_1;
        },
        22 | 23 | 24 | 25 | 26 | 27 | 28 => '__kf_sw_1: {
            (*(csr_phy_mode)) = (((2048 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Not supported mode %d\0".as_ptr()) as *const u8), ((b"hdd_vendor_mode_to_phymode\0".as_ptr()) as *const u8), vendor_phy_mode);
            return ((22 as i32)).wrapping_neg();
        },
    }
    return (0 as i32);
}

// source line 1956
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_vendor_mode_to_band(mut vendor_phy_mode: u32, mut supported_band: *mut u8, mut is_6ghz_supported: bool) -> i32 {
    match ((vendor_phy_mode) as i128) {
        0 => '__kf_sw_1: {
            if is_6ghz_supported {
                (*(supported_band)) = (((7 as u64)) as u8);
            } else {
                (*(supported_band)) = (((3 as u64)) as u8);
            }
            break '__kf_sw_1;
        },
        15 | 18 | 16 | 17 | 19 | 20 | 21 => '__kf_sw_1: {
            (*(supported_band)) = (((3 as u64)) as u8);
            break '__kf_sw_1;
        },
        22 | 23 | 24 | 25 | 26 | 27 | 28 | 6 => '__kf_sw_1: {
            if is_6ghz_supported {
                (*(supported_band)) = (((7 as u64)) as u8);
            } else {
                (*(supported_band)) = (((3 as u64)) as u8);
            }
            break '__kf_sw_1;
        },
        3 | 11 | 14 | 12 | 13 | 2 => '__kf_sw_1: {
            (*(supported_band)) = (((2 as u64)) as u8);
            break '__kf_sw_1;
        },
        4 | 5 | 7 | 10 | 8 | 9 | 1 => '__kf_sw_1: {
            (*(supported_band)) = (((1 as u64)) as u8);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Not supported mode %d\0".as_ptr()) as *const u8), ((b"hdd_vendor_mode_to_band\0".as_ptr()) as *const u8), vendor_phy_mode);
            return ((22 as i32)).wrapping_neg();
        },
    }
    return (0 as i32);
}

// source line 2015
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_vendor_mode_to_bonding_mode(mut vendor_phy_mode: u32, mut bonding_mode: *mut u32) -> i32 {
    match ((vendor_phy_mode) as i128) {
        0 | 14 | 12 | 13 | 10 | 8 | 9 | 18 | 16 | 17 | 19 | 20 | 21 | 23 | 24 | 25 | 26 | 27 | 28 | 1 | 2 | 6 => '__kf_sw_1: {
            (*(bonding_mode)) = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        3 | 4 | 5 | 11 | 7 | 15 | 22 => '__kf_sw_1: {
            (*(bonding_mode)) = (0 as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Not supported mode %d\0".as_ptr()) as *const u8), ((b"hdd_vendor_mode_to_bonding_mode\0".as_ptr()) as *const u8), vendor_phy_mode);
            return ((22 as i32)).wrapping_neg();
        },
    }
    return (0 as i32);
}

// source line 2060
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_phymode_to_dot11_mode(mut phymode: u32, mut dot11_mode: *mut u32) -> i32 {
    match ((phymode) as i128) {
        1024 | 8192 => '__kf_sw_1: {
            (*(dot11_mode)) = (0 as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            (*(dot11_mode)) = (((10 as i32)) as u32);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            (*(dot11_mode)) = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            (*(dot11_mode)) = (((3 as i32)) as u32);
            break '__kf_sw_1;
        },
        16 => '__kf_sw_1: {
            (*(dot11_mode)) = (((4 as i32)) as u32);
            break '__kf_sw_1;
        },
        256 => '__kf_sw_1: {
            (*(dot11_mode)) = (((9 as i32)) as u32);
            break '__kf_sw_1;
        },
        2048 => '__kf_sw_1: {
            (*(dot11_mode)) = (((12 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Not supported mode %d\0".as_ptr()) as *const u8), ((b"hdd_phymode_to_dot11_mode\0".as_ptr()) as *const u8), phymode);
            return ((22 as i32)).wrapping_neg();
        },
    }
    return (0 as i32);
}

// source line 2096
unsafe extern "C" fn hdd_set_ht2040_mode(mut adapter: *mut hdd_adapter, mut csr_config: *mut csr_config_params, mut bonding_mode: u32) -> u32 {
    let mut hdd_ctx: *mut hdd_context = (*(adapter)).hdd_ctx;
    let mut status: u32 = (0 as u32);
    if (((*(csr_config)).phyMode) == ((((16 as i32)) as u32))) {
        if ((bonding_mode) == ((((1 as i32)) as u32))) {
            (*(csr_config)).obssEnabled = ((1 as i32)) != 0;
        } else {
            (*(csr_config)).obssEnabled = ((0 as i32)) != 0;
        }
        status = sme_set_ht2040_mode((*(hdd_ctx)).mac_handle, (*((*(adapter)).deflink)).vdev_id, (((1 as i32)) as u8), (*(csr_config)).obssEnabled);
    }
    return status;
}

// source line 2126
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_update_phymode(mut adapter: *mut hdd_adapter, mut phymode: u32, mut supported_band: u8, mut bonding_mode: u32) -> i32 {
    let mut net: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut sme_config: *mut sme_config_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sme_config_params);
    let mut csr_config: *mut csr_config_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut csr_config_params);
    let mut old_phymode: u32 = 0 as u32;
    let mut hdd_dot11mode: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    let mut ieee_band: *mut ieee80211_supported_band = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ieee80211_supported_band);
    let mut channel_bonding_mode: u32 = 0 as u32;
    '__lbl_free: {
        net = (*(adapter)).dev;
        hdd_ctx = (*(adapter)).hdd_ctx;
        sme_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sme_config_params);
        ret = (0 as i32);
        ret = __wlan_hdd_validate_context(hdd_ctx, ((b"hdd_update_phymode\0".as_ptr()) as *const u8));
        if ((ret) < ((0 as i32))) {
            return ret;
        }
        ret = hdd_phymode_to_dot11_mode(phymode, (((&raw mut (hdd_dot11mode))) as *mut u32));
        if ((ret) < ((0 as i32))) {
            return ret;
        }
        __qdf_trace_noop((((51 as i32)) as u32), ((b"phymode=%d bonding_mode=%d supported_band=%d\0".as_ptr()) as *const u8), phymode, bonding_mode, ((supported_band) as i32));
        old_phymode = sme_get_phy_mode((*(hdd_ctx)).mac_handle);
        sme_set_phy_mode((*(hdd_ctx)).mac_handle, phymode);
        if (hdd_reg_set_band(net, ((supported_band) as u32))) != 0 {
            sme_set_phy_mode((*(hdd_ctx)).mac_handle, old_phymode);
            return ((5 as i32)).wrapping_neg();
        }
        sme_config = ((__qdf_mem_malloc((1252u64), ((b"hdd_update_phymode\0".as_ptr()) as *const u8), (((2158 as i32)) as u32))) as *mut sme_config_params);
        if (!(!(sme_config).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        sme_get_config_param((*(hdd_ctx)).mac_handle, sme_config);
        csr_config = (((&raw mut (*(sme_config)).csr_config)) as *mut csr_config_params);
        (*(csr_config)).phyMode = phymode;
        status = hdd_set_ht2040_mode(adapter, csr_config, bonding_mode);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set ht2040 mode\0".as_ptr()) as *const u8), ((b"hdd_update_phymode\0".as_ptr()) as *const u8));
            ret = ((5 as i32)).wrapping_neg();
            break '__lbl_free;
        }
        status = ucfg_mlme_set_band_capability((*(hdd_ctx)).psoc, ((supported_band) as u32));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to set MLME band capability\0".as_ptr()) as *const u8), ((b"hdd_update_phymode\0".as_ptr()) as *const u8));
            ret = ((5 as i32)).wrapping_neg();
            break '__lbl_free;
        }
        if ((((supported_band) as u64)) == ((1 as u64))) {
            status = ucfg_mlme_set_11h_enabled((*(hdd_ctx)).psoc, ((0 as i32)) != 0);
            if (!((((0 as u32)) == (status)))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set 11h_enable flag\0".as_ptr()) as *const u8), ((b"hdd_update_phymode\0".as_ptr()) as *const u8));
                ret = ((5 as i32)).wrapping_neg();
                break '__lbl_free;
            }
        }
        if (((((supported_band) as u64)) & ((1 as u64)))) != 0 {
            (*(csr_config)).channelBondingMode24GHz = bonding_mode;
        }
        if (((((supported_band) as u64)) & ((2 as u64)))) != 0 {
            (*(csr_config)).channelBondingMode5GHz = bonding_mode;
        }
        sme_update_config((*(hdd_ctx)).mac_handle, sme_config);
        (*((*(hdd_ctx)).config)).dot11Mode = hdd_dot11mode;
        ucfg_mlme_set_channel_bonding_24ghz((*(hdd_ctx)).psoc, (*(csr_config)).channelBondingMode24GHz);
        ucfg_mlme_set_channel_bonding_5ghz((*(hdd_ctx)).psoc, (*(csr_config)).channelBondingMode5GHz);
        if ((((hdd_update_config_cfg(hdd_ctx)) as i32)) == ((0 as i32))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not update config_dat\0".as_ptr()) as *const u8), ((b"hdd_update_phymode\0".as_ptr()) as *const u8));
            ret = ((5 as i32)).wrapping_neg();
            break '__lbl_free;
        }
        if (((((supported_band) as u64)) & ((2 as u64)))) != 0 {
            ucfg_mlme_get_channel_bonding_5ghz((*(hdd_ctx)).psoc, (((&raw mut (channel_bonding_mode))) as *mut u32));
            ieee_band = (*((((&raw mut (*((*(hdd_ctx)).wiphy)).bands)) as *mut *mut ieee80211_supported_band)).wrapping_offset(((1 as i32)) as isize));
            if (channel_bonding_mode) != 0 {
                { let __lp = ((&raw mut ((*(ieee_band)).ht_cap).cap)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u16))); *__lp = __nv; __nv };
            } else {
                { let __lp = ((&raw mut ((*(ieee_band)).ht_cap).cap)) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((2 as i32)))) as u16))); *__lp = __nv; __nv };
            }
        }
    } // label: free
    if !(sme_config).is_null() {
        __qdf_mem_free(((sme_config) as *mut core::ffi::c_void));
    }
    return ret;
    0 as i32
}

// source line 2228
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_get_ldpc(mut adapter: *mut hdd_adapter, mut value: *mut i32) -> i32 {
    let mut mac_handle: *mut opaque_mac_handle = (*((*(adapter)).hdd_ctx)).mac_handle;
    let mut ret: i32 = 0 as i32;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    ret = ((sme_get_ht_config(mac_handle, (*((*(adapter)).deflink)).vdev_id, (0 as u16))) as i32);
    if ((ret) < ((0 as i32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get LDPC value\0".as_ptr()) as *const u8), ((b"hdd_get_ldpc\0".as_ptr()) as *const u8));
    } else {
        (*(value)) = ret;
        ret = (0 as i32);
    }
    return ret;
}

// source line 2245
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_set_ldpc(mut link_info: *mut wlan_hdd_link_info, mut value: i32) -> i32 {
    let mut hdd_ctx: *mut hdd_context = (*((*(link_info)).adapter)).hdd_ctx;
    let mut mac_handle: *mut opaque_mac_handle = (*(hdd_ctx)).mac_handle;
    let mut ret: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    let mut ht_cap_info: mlme_ht_capabilities_info = core::mem::zeroed::<mlme_ht_capabilities_info>();
    __qdf_trace_noop((((51 as i32)) as u32), ((b"%d\0".as_ptr()) as *const u8), value);
    if (!(!(mac_handle).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL Mac handle\0".as_ptr()) as *const u8), ((b"hdd_set_ldpc\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    status = ucfg_mlme_get_ht_cap_info((*(hdd_ctx)).psoc, (((&raw mut (ht_cap_info))) as *mut mlme_ht_capabilities_info));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get HT capability info\0".as_ptr()) as *const u8), ((b"hdd_set_ldpc\0".as_ptr()) as *const u8));
        return ((5 as i32)).wrapping_neg();
    }
    mlme_ht_capabilities_info::__bf_set_adv_coding_cap((((&raw mut (ht_cap_info))) as *mut mlme_ht_capabilities_info), ((value) as u16));
    status = ucfg_mlme_set_ht_cap_info((*(hdd_ctx)).psoc, ht_cap_info);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set HT capability info\0".as_ptr()) as *const u8), ((b"hdd_set_ldpc\0".as_ptr()) as *const u8));
        return ((5 as i32)).wrapping_neg();
    }
    status = ucfg_mlme_cfg_set_vht_ldpc_coding_cap((*(hdd_ctx)).psoc, (value) != 0);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set VHT LDPC capability info\0".as_ptr()) as *const u8), ((b"hdd_set_ldpc\0".as_ptr()) as *const u8));
        return ((5 as i32)).wrapping_neg();
    }
    ret = sme_update_ht_config(mac_handle, (*(link_info)).vdev_id, (0 as u16), value);
    if (ret) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set LDPC value\0".as_ptr()) as *const u8), ((b"hdd_set_ldpc\0".as_ptr()) as *const u8));
    }
    ret = sme_update_he_ldpc_supp(mac_handle, (*(link_info)).vdev_id, ((value) as u16));
    if (ret) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set HE LDPC value\0".as_ptr()) as *const u8), ((b"hdd_set_ldpc\0".as_ptr()) as *const u8));
    }
    ret = sme_set_auto_rate_ldpc(mac_handle, (*(link_info)).vdev_id, (((if (value) != 0 { (0 as i32) } else { (1 as i32) })) as u8));
    return ret;
}

// source line 2291
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_get_tx_stbc(mut adapter: *mut hdd_adapter, mut value: *mut i32) -> i32 {
    let mut mac_handle: *mut opaque_mac_handle = (*((*(adapter)).hdd_ctx)).mac_handle;
    let mut ret: i32 = 0 as i32;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    ret = ((sme_get_ht_config(mac_handle, (*((*(adapter)).deflink)).vdev_id, (((7 as i32)) as u16))) as i32);
    if ((ret) < ((0 as i32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get TX STBC value\0".as_ptr()) as *const u8), ((b"hdd_get_tx_stbc\0".as_ptr()) as *const u8));
    } else {
        (*(value)) = ret;
        ret = (0 as i32);
    }
    return ret;
}

// source line 2309
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_set_tx_stbc(mut link_info: *mut wlan_hdd_link_info, mut value: i32) -> i32 {
    let mut hdd_ctx: *mut hdd_context = (*((*(link_info)).adapter)).hdd_ctx;
    let mut mac_handle: *mut opaque_mac_handle = (*(hdd_ctx)).mac_handle;
    let mut ret: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    let mut ht_cap_info: mlme_ht_capabilities_info = core::mem::zeroed::<mlme_ht_capabilities_info>();
    __qdf_trace_noop((((51 as i32)) as u32), ((b"%d\0".as_ptr()) as *const u8), value);
    if (!(!(mac_handle).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL Mac handle\0".as_ptr()) as *const u8), ((b"hdd_set_tx_stbc\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (value) != 0 {
        status = ucfg_mlme_get_ht_cap_info((*(hdd_ctx)).psoc, (((&raw mut (ht_cap_info))) as *mut mlme_ht_capabilities_info));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get HT capability info\0".as_ptr()) as *const u8), ((b"hdd_set_tx_stbc\0".as_ptr()) as *const u8));
            return ((5 as i32)).wrapping_neg();
        }
        if (!((mlme_ht_capabilities_info::__bf_get_tx_stbc((((&raw mut (ht_cap_info))) as *const mlme_ht_capabilities_info))) != 0)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TX STBC not supported\0".as_ptr()) as *const u8), ((b"hdd_set_tx_stbc\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
    }
    ret = sme_update_ht_config(mac_handle, (*(link_info)).vdev_id, (((7 as i32)) as u16), value);
    if (ret) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set TX STBC value\0".as_ptr()) as *const u8), ((b"hdd_set_tx_stbc\0".as_ptr()) as *const u8));
    }
    ret = sme_update_he_tx_stbc_cap(mac_handle, (*(link_info)).vdev_id, value);
    if (ret) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set HE TX STBC value\0".as_ptr()) as *const u8), ((b"hdd_set_tx_stbc\0".as_ptr()) as *const u8));
    }
    ret = sme_set_auto_rate_stbc(mac_handle, (*(link_info)).vdev_id, (((if (value) != 0 { (0 as i32) } else { (1 as i32) })) as u8));
    return ret;
}

// source line 2353
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_get_rx_stbc(mut adapter: *mut hdd_adapter, mut value: *mut i32) -> i32 {
    let mut mac_handle: *mut opaque_mac_handle = (*((*(adapter)).hdd_ctx)).mac_handle;
    let mut ret: i32 = 0 as i32;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    ret = ((sme_get_ht_config(mac_handle, (*((*(adapter)).deflink)).vdev_id, (((8 as i32)) as u16))) as i32);
    if ((ret) < ((0 as i32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get RX STBC value\0".as_ptr()) as *const u8), ((b"hdd_get_rx_stbc\0".as_ptr()) as *const u8));
    } else {
        (*(value)) = ret;
        ret = (0 as i32);
    }
    return ret;
}

// source line 2371
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_set_rx_stbc(mut link_info: *mut wlan_hdd_link_info, mut value: i32) -> i32 {
    let mut hdd_ctx: *mut hdd_context = (*((*(link_info)).adapter)).hdd_ctx;
    let mut mac_handle: *mut opaque_mac_handle = (*(hdd_ctx)).mac_handle;
    let mut ret: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    let mut ht_cap_info: mlme_ht_capabilities_info = core::mem::zeroed::<mlme_ht_capabilities_info>();
    __qdf_trace_noop((((51 as i32)) as u32), ((b"%d\0".as_ptr()) as *const u8), value);
    if (!(!(mac_handle).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL Mac handle\0".as_ptr()) as *const u8), ((b"hdd_set_rx_stbc\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (value) != 0 {
        status = ucfg_mlme_get_ht_cap_info((*(hdd_ctx)).psoc, (((&raw mut (ht_cap_info))) as *mut mlme_ht_capabilities_info));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get HT capability info\0".as_ptr()) as *const u8), ((b"hdd_set_rx_stbc\0".as_ptr()) as *const u8));
            return ((5 as i32)).wrapping_neg();
        }
        if (!((mlme_ht_capabilities_info::__bf_get_rx_stbc((((&raw mut (ht_cap_info))) as *const mlme_ht_capabilities_info))) != 0)) {
            qdf_trace_msg((((51 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: RX STBC not supported\0".as_ptr()) as *const u8), ((b"hdd_set_rx_stbc\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
    }
    ret = sme_update_ht_config(mac_handle, (*(link_info)).vdev_id, (((8 as i32)) as u16), value);
    if (ret) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set RX STBC value\0".as_ptr()) as *const u8), ((b"hdd_set_rx_stbc\0".as_ptr()) as *const u8));
    }
    ret = sme_update_he_rx_stbc_cap(mac_handle, (*(link_info)).vdev_id, value);
    if (ret) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set HE RX STBC value\0".as_ptr()) as *const u8), ((b"hdd_set_rx_stbc\0".as_ptr()) as *const u8));
    }
    return ret;
}

// source line 2421
unsafe extern "C" fn hdd_convert_chwidth_to_phy_chwidth(mut chwidth: u32) -> u32 {
    let mut ch_width: u32 = (((8 as i32)) as u32);
    match ((chwidth) as i128) {
        0 => '__kf_sw_1: {
            ch_width = (0 as u32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            ch_width = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            ch_width = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            ch_width = (((3 as i32)) as u32);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            ch_width = (((4 as i32)) as u32);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            ch_width = (((7 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Invalid channel width %d\0".as_ptr()) as *const u8), chwidth);
            break '__kf_sw_1;
        },
    }
    return ch_width;
}

// source line 2461
unsafe extern "C" fn hdd_update_bss_rate_flags(mut link_info: *mut wlan_hdd_link_info, mut psoc: *mut wlan_objmgr_psoc, mut cw: u32) -> u32 {
    let mut hdd_sta_ctx: *mut hdd_station_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_ctx);
    let mut eht_present: u8 = 0 as u8;
    let mut he_present: u8 = 0 as u8;
    let mut vht_present: u8 = 0 as u8;
    let mut ht_present: u8 = 0 as u8;
    hdd_sta_ctx = (((&raw mut ((*(link_info)).session).station)) as *mut hdd_station_ctx);
    eht_present = hdd_conn_flag::__bf_get_eht_present((((&raw mut ((*(hdd_sta_ctx)).conn_info).conn_flag)) as *const hdd_conn_flag));
    he_present = hdd_conn_flag::__bf_get_he_present((((&raw mut ((*(hdd_sta_ctx)).conn_info).conn_flag)) as *const hdd_conn_flag));
    vht_present = hdd_conn_flag::__bf_get_vht_present((((&raw mut ((*(hdd_sta_ctx)).conn_info).conn_flag)) as *const hdd_conn_flag));
    ht_present = hdd_conn_flag::__bf_get_ht_present((((&raw mut ((*(hdd_sta_ctx)).conn_info).conn_flag)) as *const hdd_conn_flag));
    return ucfg_mlme_update_bss_rate_flags(psoc, (*(link_info)).vdev_id, cw, eht_present, he_present, vht_present, ht_present);
}

// source line 2499
unsafe extern "C" fn hdd_restore_sme_config_cb(mut msg: *mut scheduler_msg) -> u32 {
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut mac_handle: *mut opaque_mac_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut opaque_mac_handle);
    let mut sme_config: *mut sme_config_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sme_config_params);
    let mut sme_config_msg_ctx: *mut sme_config_msg_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sme_config_msg_ctx);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut vdev_id: u8 = 0 as u8;
    let mut status: u32 = 0 as u32;
    '__lbl_end: {
        sme_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sme_config_params);
        sme_config_msg_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sme_config_msg_ctx);
        vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
        status = (((16 as i32)) as u32);
        if (!(!(msg).is_null())) {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"msg is null\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        sme_config_msg_ctx = (((*(msg)).bodyptr) as *mut sme_config_msg_ctx);
        if (!(!(sme_config_msg_ctx).is_null())) {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"bodyptr is null\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        vdev = (*(sme_config_msg_ctx)).vdev;
        if (!(!(vdev).is_null())) {
            break '__lbl_end;
        }
        hdd_ctx = ((__cds_get_context((((51 as i32)) as u32), ((b"hdd_restore_sme_config_cb\0".as_ptr()) as *const u8))) as *mut hdd_context);
        if (__wlan_hdd_validate_context(hdd_ctx, ((b"hdd_restore_sme_config_cb\0".as_ptr()) as *const u8))) != 0 {
            break '__lbl_end;
        }
        mac_handle = ((__cds_get_context((((52 as i32)) as u32), ((b"hdd_restore_sme_config_cb\0".as_ptr()) as *const u8))) as *mut opaque_mac_handle);
        if (!(!(mac_handle).is_null())) {
            break '__lbl_end;
        }
        if (!(!((*(hdd_ctx)).psoc).is_null())) {
            break '__lbl_end;
        }
        sme_config = ((__qdf_mem_malloc((1252u64), ((b"hdd_restore_sme_config_cb\0".as_ptr()) as *const u8), (((2535 as i32)) as u32))) as *mut sme_config_params);
        if (!(!(sme_config).is_null())) {
            break '__lbl_end;
        }
        vdev_id = wlan_vdev_get_id(vdev);
        __qdf_trace_noop((((51 as i32)) as u32), ((b"vdev id %d is_restore %d bonding_mode %d chwdith %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), (((*(sme_config_msg_ctx)).is_restore) as i32), (*(sme_config_msg_ctx)).bonding_mode, (*(sme_config_msg_ctx)).chwidth);
        sme_get_config_param(mac_handle, sme_config);
        if (*(sme_config_msg_ctx)).is_restore {
            ((*(sme_config)).csr_config).channelBondingMode5GHz = (*(cfg_psoc_get_values((*(hdd_ctx)).psoc))).__CFG_CHANNEL_BONDING_MODE_5GHZ_internal;
            ((*(sme_config)).csr_config).channelBondingMode24GHz = (*(cfg_psoc_get_values((*(hdd_ctx)).psoc))).__CFG_CHANNEL_BONDING_MODE_24GHZ_internal;
        } else {
            ((*(sme_config)).csr_config).channelBondingMode5GHz = (*(sme_config_msg_ctx)).bonding_mode;
            ((*(sme_config)).csr_config).channelBondingMode24GHz = (*(sme_config_msg_ctx)).bonding_mode;
        }
        sme_update_config(mac_handle, sme_config);
        sme_set_he_bw_cap((*(hdd_ctx)).mac_handle, vdev_id, (*(sme_config_msg_ctx)).chwidth);
        sme_set_eht_bw_cap((*(hdd_ctx)).mac_handle, vdev_id, (*(sme_config_msg_ctx)).chwidth);
        status = (0 as u32);
    } // label: end
    __qdf_mem_free(((sme_config) as *mut core::ffi::c_void));
    if !(vdev).is_null() {
        __hdd_objmgr_put_vdev_by_user(vdev, (((5 as i32)) as u32), ((b"hdd_restore_sme_config_cb\0".as_ptr()) as *const u8));
    }
    __qdf_mem_free(((sme_config_msg_ctx) as *mut core::ffi::c_void));
    return status;
    0 as u32
}

// source line 2579
unsafe extern "C" fn hdd_restore_sme_config_flush_cb(mut msg: *mut scheduler_msg) -> u32 {
    let mut sme_config_msg_ctx: *mut sme_config_msg_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sme_config_msg_ctx);
    if (!(!(msg).is_null())) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"msg is null\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    sme_config_msg_ctx = (((*(msg)).bodyptr) as *mut sme_config_msg_ctx);
    if (!(!(sme_config_msg_ctx).is_null())) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"bodyptr is null\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if !((*(sme_config_msg_ctx)).vdev).is_null() {
        __hdd_objmgr_put_vdev_by_user((*(sme_config_msg_ctx)).vdev, (((5 as i32)) as u32), ((b"hdd_restore_sme_config_flush_cb\0".as_ptr()) as *const u8));
    } else {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"vdev is null\0".as_ptr()) as *const u8));
    }
    __qdf_mem_free(((sme_config_msg_ctx) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 2614
unsafe extern "C" fn hdd_restore_sme_config(mut link_info: *mut wlan_hdd_link_info, mut chwidth: u32, mut is_restore: bool, mut bonding_mode: u32) {
    let mut msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut status: u32 = 0 as u32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut sme_config_msg_ctx: *mut sme_config_msg_ctx = ((__qdf_mem_malloc((24u64), ((b"hdd_restore_sme_config\0".as_ptr()) as *const u8), (((2623 as i32)) as u32))) as *mut sme_config_msg_ctx);
    if (!(!(sme_config_msg_ctx).is_null())) {
        return;
    }
    vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((5 as i32)) as u32), ((b"hdd_restore_sme_config\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        __qdf_mem_free(((sme_config_msg_ctx) as *mut core::ffi::c_void));
        __qdf_trace_noop((((51 as i32)) as u32), ((b"no vdev from link info\0".as_ptr()) as *const u8));
        return;
    }
    (*(sme_config_msg_ctx)).vdev = vdev;
    (*(sme_config_msg_ctx)).chwidth = chwidth;
    (*(sme_config_msg_ctx)).is_restore = is_restore;
    (*(sme_config_msg_ctx)).bonding_mode = bonding_mode;
    (msg).bodyptr = ((sme_config_msg_ctx) as *mut core::ffi::c_void);
    (msg).callback = Some(hdd_restore_sme_config_cb);
    (msg).flush_callback = Some(hdd_restore_sme_config_flush_cb);
    status = scheduler_post_message_debug((((51 as i32)) as u32), (((72 as i32)) as u32), (((72 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (2644 as i32), ((b"hdd_restore_sme_config\0".as_ptr()) as *const u8));
    if (((0 as u32)) != (status)) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"status %d\0".as_ptr()) as *const u8), status);
        __hdd_objmgr_put_vdev_by_user(vdev, (((5 as i32)) as u32), ((b"hdd_restore_sme_config\0".as_ptr()) as *const u8));
        __qdf_mem_free(((sme_config_msg_ctx) as *mut core::ffi::c_void));
    }
}

// source line 2667
unsafe extern "C" fn wlan_update_mlo_link_chn_width(mut adapter: *mut hdd_adapter, mut ch_width: u32, mut link_id: u8) -> *mut wlan_hdd_link_info {
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut sta_ctx: *mut hdd_station_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_ctx);
    link_info = hdd_get_link_info_by_ieee_link_id(adapter, ((link_id) as i32), ((0 as i32)) != 0);
    if (!(!(link_info).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    }
    sta_ctx = (((&raw mut ((*(link_info)).session).station)) as *mut hdd_station_ctx);
    (*(sta_ctx)).user_cfg_chn_width = ((ch_width) as u8);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"save ch_width:%u to link_id:%u vdev_id:%u\0".as_ptr()) as *const u8), ch_width, ((link_id) as i32), (((*(link_info)).vdev_id) as i32));
    return link_info;
}

// source line 2696
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_update_channel_width(mut link_info: *mut wlan_hdd_link_info, mut chwidth: u32, mut bonding_mode: u32, mut link_id: u8, mut is_restore: bool) -> i32 {
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut ret: i32 = 0 as i32;
    let mut ch_width: u32 = 0 as u32;
    let mut link_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut link_info_t: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut link_vdev_id: u8 = 0 as u8;
    let mut op_mode: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut vdev_id: u8 = (*(link_info)).vdev_id;
    let mut new_ch_width: u32 = 0 as u32;
    hdd_ctx = (*((*(link_info)).adapter)).hdd_ctx;
    if (!(!(hdd_ctx).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hdd_ctx failure\0".as_ptr()) as *const u8), ((b"hdd_update_channel_width\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    op_mode = (*((*(link_info)).adapter)).device_mode;
    if ((op_mode) != ((0 as u32))) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"vdev %d: op mode %d, CW update not supported\0".as_ptr()) as *const u8), ((vdev_id) as i32), op_mode);
        return ((22 as i32)).wrapping_neg();
    }
    vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((6 as i32)) as u32), ((b"hdd_update_channel_width\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d: vdev not found\0".as_ptr()) as *const u8), ((b"hdd_update_channel_width\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return ((22 as i32)).wrapping_neg();
    }
    ch_width = hdd_convert_chwidth_to_phy_chwidth(chwidth);
    if (((((wlan_vdev_mlme_is_mlo_vdev(vdev)) as i32)) != 0) && (((((link_id) as i32)) != ((255 as i32))))) {
        link_info_t = wlan_update_mlo_link_chn_width((*(link_info)).adapter, ch_width, link_id);
        if (!(!(link_info_t).is_null())) {
            __hdd_objmgr_put_vdev_by_user(vdev, (((6 as i32)) as u32), ((b"hdd_update_channel_width\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        __hdd_objmgr_put_vdev_by_user(vdev, (((6 as i32)) as u32), ((b"hdd_update_channel_width\0".as_ptr()) as *const u8));
        link_vdev = __hdd_objmgr_get_vdev_by_user(link_info_t, (((6 as i32)) as u32), ((b"hdd_update_channel_width\0".as_ptr()) as *const u8));
        if (!(!(link_vdev).is_null())) {
            return (0 as i32);
        }
        link_vdev_id = (*(link_info_t)).vdev_id;
        status = wlan_mlme_get_bw_no_punct((*(hdd_ctx)).psoc, link_vdev, wlan_vdev_mlme_get_des_chan(link_vdev), (((&raw mut (new_ch_width))) as *mut u32));
        if (((((0 as u32)) == (status))) && (((ch_width) > (new_ch_width)))) {
            ch_width = new_ch_width;
        }
    } else {
        link_vdev = vdev;
        link_vdev_id = vdev_id;
        link_info_t = link_info;
    }
    if (((((ucfg_mlme_is_chwidth_with_notify_supported((*(hdd_ctx)).psoc)) as i32)) != 0) && ((((hdd_cm_is_vdev_connected(link_info_t)) as i32)) != 0)) {
        ch_width = hdd_convert_chwidth_to_phy_chwidth(chwidth);
        __qdf_trace_noop((((51 as i32)) as u32), ((b"vdev %d : process update ch width request to %d\0".as_ptr()) as *const u8), ((link_vdev_id) as i32), ch_width);
        status = ucfg_mlme_send_ch_width_update_with_notify((*(hdd_ctx)).psoc, link_vdev, ch_width, link_vdev_id);
        if (((0 as u32)) != (status)) {
            __hdd_objmgr_put_vdev_by_user(link_vdev, (((6 as i32)) as u32), ((b"hdd_update_channel_width\0".as_ptr()) as *const u8));
            return ((5 as i32)).wrapping_neg();
        }
        status = hdd_update_bss_rate_flags(link_info_t, (*(hdd_ctx)).psoc, ch_width);
        if (((0 as u32)) != (status)) {
            __hdd_objmgr_put_vdev_by_user(link_vdev, (((6 as i32)) as u32), ((b"hdd_update_channel_width\0".as_ptr()) as *const u8));
            return ((5 as i32)).wrapping_neg();
        }
        __hdd_objmgr_put_vdev_by_user(link_vdev, (((6 as i32)) as u32), ((b"hdd_update_channel_width\0".as_ptr()) as *const u8));
        return (0 as i32);
    }
    __hdd_objmgr_put_vdev_by_user(link_vdev, (((6 as i32)) as u32), ((b"hdd_update_channel_width\0".as_ptr()) as *const u8));
    ret = wma_cli_set_command(((link_vdev_id) as i32), (21 as i32), chwidth, (1 as i32));
    if (ret) != 0 {
        return ret;
    }
    hdd_restore_sme_config(link_info_t, chwidth, is_restore, bonding_mode);
    return (0 as i32);
}

