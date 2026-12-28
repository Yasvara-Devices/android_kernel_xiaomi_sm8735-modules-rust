// ===========================================================================
// LAYER 1: Module Core Logic — dfs
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/dfs/core/src/misc/dfs.c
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
    pub static mut global_dfs: wlan_dfs = unsafe { core::mem::zeroed() };
    pub static mut global_dfs_curchan: dfs_channel = unsafe { core::mem::zeroed() };
    pub static mut global_dfs_prevchan: dfs_channel = unsafe { core::mem::zeroed() };
}
use __globals::global_dfs;
use __globals::global_dfs_curchan;
use __globals::global_dfs_prevchan;

// source line 98
#[inline(always)]
unsafe extern "C" fn dfs_alloc_wlan_dfs() -> *mut wlan_dfs {
    return (((&raw mut (global_dfs))) as *mut wlan_dfs);
}

// source line 103
#[inline(always)]
unsafe extern "C" fn dfs_free_wlan_dfs(mut dfs: *mut wlan_dfs) {
}

// source line 107
#[inline(always)]
unsafe extern "C" fn dfs_alloc_dfs_curchan() -> *mut dfs_channel {
    return (((&raw mut (global_dfs_curchan))) as *mut dfs_channel);
}

// source line 112
#[inline(always)]
unsafe extern "C" fn dfs_alloc_dfs_prevchan() -> *mut dfs_channel {
    return (((&raw mut (global_dfs_prevchan))) as *mut dfs_channel);
}

// source line 133
unsafe extern "C" fn dfs_testtimer_task(mut timer_arg: *mut core::ffi::c_void) {
    let mut dfs: *mut wlan_dfs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs);
    dfs = ((timer_arg) as *mut wlan_dfs);
    wlan_dfs::__bf_set_wlan_dfstest(((dfs) as *mut wlan_dfs), (0 as u32));
    {
        if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
            qdf_trace_msg((((39 as i32)) as u32), (((8 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: go back to channel %d\0".as_ptr()) as *const u8), ((b"dfs_testtimer_task\0".as_ptr()) as *const u8), (((*(dfs)).wlan_dfstest_ieeechan) as i32));
        }
    }
    dfs_mlme_start_csa_for_freq((*(dfs)).dfs_pdev_obj, (*(dfs)).wlan_dfstest_ieeechan, (*((*(dfs)).dfs_curchan)).dfs_ch_freq, (*((*(dfs)).dfs_curchan)).dfs_ch_mhz_freq_seg2, (*((*(dfs)).dfs_curchan)).dfs_ch_flags);
}

// source line 154
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfs_get_debug_info(mut dfs: *mut wlan_dfs, mut data: *mut core::ffi::c_void) -> i32 {
    if !(data).is_null() {
        (*(((data) as *mut u32))) = (*(dfs)).dfs_proc_phyerr;
    }
    return (((*(dfs)).dfs_proc_phyerr) as i32);
}

// source line 162
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfs_main_task_testtimer_init(mut dfs: *mut wlan_dfs) {
    qdf_timer_init((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((&raw mut (*(dfs)).wlan_dfstesttimer)) as *mut __qdf_timer_t), Some(dfs_testtimer_task), ((dfs) as *mut core::ffi::c_void), (((1 as i32)) as u32));
}

// source line 170
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfs_create_object(mut dfs: *mut *mut wlan_dfs) -> i32 {
    (*(dfs)) = dfs_alloc_wlan_dfs();
    if (!(!((*(dfs))).is_null())) {
        return (1 as i32);
    }
    qdf_mem_zero((((*(dfs))) as *mut core::ffi::c_void), (((15048u64)) as u32));
    (*((*(dfs)))).dfs_curchan = dfs_alloc_dfs_curchan();
    if (!(!((*((*(dfs)))).dfs_curchan).is_null())) {
        dfs_free_wlan_dfs((*(dfs)));
        return (1 as i32);
    }
    (*((*(dfs)))).dfs_prevchan = dfs_alloc_dfs_prevchan();
    if (!(!((*((*(dfs)))).dfs_prevchan).is_null())) {
        dfs_free_wlan_dfs((*(dfs)));
        return (1 as i32);
    }
    qdf_mem_zero((((*((*(dfs)))).dfs_prevchan) as *mut core::ffi::c_void), (((32u64)) as u32));
    return (0 as i32);
}

// source line 195
unsafe extern "C" fn dfs_puncture_init(mut dfs: *mut wlan_dfs) {
    let mut psoc: *mut wlan_objmgr_psoc = (*((*(dfs)).dfs_soc_obj)).psoc;
    let mut is_sap_dfs_punct_enabled: bool = wlan_mlme_get_sap_dfs_puncture(psoc);
    dfs_set_nol_subchannel_marking(dfs, is_sap_dfs_punct_enabled);
    (*(dfs)).dfs_use_puncture = is_sap_dfs_punct_enabled;
}

// source line 228
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfs_attach(mut dfs: *mut wlan_dfs) -> i32 {
    let mut ret: i32 = 0 as i32;
    if (!((*(dfs)).dfs_is_offload_enabled)) {
        ret = dfs_main_attach(dfs);
        if (ret) != 0 {
            {
                if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                    qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: dfs_main_attach failed\0".as_ptr()) as *const u8), ((b"dfs_attach\0".as_ptr()) as *const u8));
                }
            }
            return ret;
        }
    }
    dfs_cac_timer_attach(dfs);
    dfs_zero_cac_attach(dfs);
    dfs_nol_attach(dfs);
    dfs_postnol_attach(dfs);
    dfs_main_task_testtimer_init(dfs);
    dfs_puncture_init(dfs);
    return (0 as i32);
}

// source line 264
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfs_stop(mut dfs: *mut wlan_dfs) {
    dfs_nol_timer_cleanup(dfs);
    dfs_nol_workqueue_cleanup(dfs);
    dfs_clear_nolhistory(dfs);
}

// source line 271
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfs_task_testtimer_reset(mut dfs: *mut wlan_dfs) {
    if (wlan_dfs::__bf_get_wlan_dfstest(((dfs) as *const wlan_dfs))) != 0 {
        qdf_timer_sync_cancel((((&raw mut (*(dfs)).wlan_dfstesttimer)) as *mut __qdf_timer_t));
        wlan_dfs::__bf_set_wlan_dfstest(((dfs) as *mut wlan_dfs), (0 as u32));
    }
}

// source line 279
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfs_task_testtimer_detach(mut dfs: *mut wlan_dfs) {
    qdf_timer_free((((&raw mut (*(dfs)).wlan_dfstesttimer)) as *mut __qdf_timer_t));
    wlan_dfs::__bf_set_wlan_dfstest(((dfs) as *mut wlan_dfs), (0 as u32));
}

// source line 285
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfs_reset(mut dfs: *mut wlan_dfs) {
    if (!(!(dfs).is_null())) {
        {
            if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: dfs is NULL\0".as_ptr()) as *const u8), ((b"dfs_reset\0".as_ptr()) as *const u8));
            }
        }
        return;
    }
    dfs_cac_timer_reset(dfs);
    dfs_zero_cac_reset(dfs);
    if (!((*(dfs)).dfs_is_offload_enabled)) {
        dfs_main_timer_reset(dfs);
        dfs_host_wait_timer_reset(dfs);
        dfs_false_radarfound_reset_vars(dfs);
    }
    dfs_task_testtimer_reset(dfs);
}

// source line 302
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfs_timer_detach(mut dfs: *mut wlan_dfs) {
    dfs_cac_timer_detach(dfs);
    dfs_puncture_cac_timer_detach(dfs);
    dfs_zero_cac_timer_detach((*(dfs)).dfs_soc_obj);
    if (!((*(dfs)).dfs_is_offload_enabled)) {
        dfs_main_timer_detach(dfs);
        dfs_host_wait_timer_detach(dfs);
    }
    dfs_task_testtimer_detach(dfs);
}

// source line 316
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfs_detach(mut dfs: *mut wlan_dfs) {
    dfs_timer_detach(dfs);
    if (!((*(dfs)).dfs_is_offload_enabled)) {
        dfs_main_detach(dfs);
    }
    dfs_zero_cac_detach(dfs);
    dfs_nol_detach(dfs);
}

// source line 333
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfs_destroy_object(mut dfs: *mut wlan_dfs) {
}

// source line 350
#[inline(always)]
unsafe extern "C" fn dfs_set_disable_radar_marking(mut dfs: *mut wlan_dfs, mut disable_radar_marking: bool) {
}

// source line 363
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfs_control(mut dfs: *mut wlan_dfs, mut id: u32, mut indata: *mut core::ffi::c_void, mut insize: u32, mut outdata: *mut core::ffi::c_void, mut outsize: *mut u32) -> i32 {
    let mut peout: wlan_dfs_phyerr_param = core::mem::zeroed::<wlan_dfs_phyerr_param>();
    let mut dfsparams: *mut dfs_ioctl_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dfs_ioctl_params);
    let mut error: i32 = 0 as i32;
    let mut val: u32 = 0 as u32;
    let mut nol: *mut dfsreq_nolinfo = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dfsreq_nolinfo);
    let mut data: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut i: i32 = 0 as i32;
    let mut usenol_pdev_param: i32 = 0 as i32;
    let mut __x: i32 = 0 as i32;
    '__lbl_bad: {
        error = (0 as i32);
        val = (0 as u32);
        data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        if (!(!(dfs).is_null())) {
            {
                {
                    qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: dfs is NULL\0".as_ptr()) as *const u8), ((b"dfs_control\0".as_ptr()) as *const u8));
                }
            }
            break '__lbl_bad;
        }
        match ((id) as i128) {
            2 => '__kf_sw_1: {
                if ((((((insize) as u64)) < ((32u64)))) || ((!(!(indata).is_null())))) {
                    {
                        if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (false))) || (((((512 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                            qdf_trace_msg((((39 as i32)) as u32), (((8 as i32)) as u32), ((b"WLAN_DEBUG_DFS1 : %s: insize = %d, expected = %zu bytes, indata = %pK\0".as_ptr()) as *const u8), ((b"dfs_control\0".as_ptr()) as *const u8), insize, (32u64), indata);
                        }
                    }
                    error = ((22 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                }
                dfsparams = ((indata) as *mut dfs_ioctl_params);
                if (!((dfs_set_thresholds(dfs, (((1 as i32)) as u32), (((*(dfsparams)).dfs_firpwr) as u32))) != 0)) {
                    error = ((22 as i32)).wrapping_neg();
                }
                if (!((dfs_set_thresholds(dfs, (((2 as i32)) as u32), (((*(dfsparams)).dfs_rrssi) as u32))) != 0)) {
                    error = ((22 as i32)).wrapping_neg();
                }
                if (!((dfs_set_thresholds(dfs, (((3 as i32)) as u32), (((*(dfsparams)).dfs_height) as u32))) != 0)) {
                    error = ((22 as i32)).wrapping_neg();
                }
                if (!((dfs_set_thresholds(dfs, (((4 as i32)) as u32), (((*(dfsparams)).dfs_prssi) as u32))) != 0)) {
                    error = ((22 as i32)).wrapping_neg();
                }
                if (!((dfs_set_thresholds(dfs, (((5 as i32)) as u32), (((*(dfsparams)).dfs_inband) as u32))) != 0)) {
                    error = ((22 as i32)).wrapping_neg();
                }
                if (!((dfs_set_thresholds(dfs, (((7 as i32)) as u32), (((*(dfsparams)).dfs_relpwr) as u32))) != 0)) {
                    error = ((22 as i32)).wrapping_neg();
                }
                if (!((dfs_set_thresholds(dfs, (((8 as i32)) as u32), (((*(dfsparams)).dfs_relstep) as u32))) != 0)) {
                    error = ((22 as i32)).wrapping_neg();
                }
                if (!((dfs_set_thresholds(dfs, (((9 as i32)) as u32), (((*(dfsparams)).dfs_maxlen) as u32))) != 0)) {
                    error = ((22 as i32)).wrapping_neg();
                }
                break '__kf_sw_1;
            },
            7 => '__kf_sw_1: {
                error = dfs_bang_radar(dfs, indata, insize);
                break '__kf_sw_1;
            },
            3 => '__kf_sw_1: {
                if (((((!(!(outdata).is_null()))) || ((!(!(outsize).is_null()))))) || ((((((*(outsize))) as u64)) < ((32u64))))) {
                    error = ((22 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                }
                (*(outsize)) = (((32u64)) as u32);
                dfsparams = ((outdata) as *mut dfs_ioctl_params);
                qdf_mem_zero((((((&raw mut (peout))) as *mut wlan_dfs_phyerr_param)) as *mut core::ffi::c_void), (((36u64)) as u32));
                dfs_get_thresholds(dfs, (((&raw mut (peout))) as *mut wlan_dfs_phyerr_param));
                wlan_dfs_dfsparam_to_ioctlparam((((&raw mut (peout))) as *mut wlan_dfs_phyerr_param), dfsparams);
                break '__kf_sw_1;
            },
            6 => '__kf_sw_1: {
                if (((((!(!(outdata).is_null()))) || ((!(!(outsize).is_null()))))) || ((((((*(outsize))) as u64)) < ((4u64))))) {
                    error = ((22 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                }
                (*(outsize)) = (((4u64)) as u32);
                (*(((outdata) as *mut u32))) = ((*(dfs)).wlan_dfs_stats).num_radar_detects;
                break '__kf_sw_1;
            },
            9 => '__kf_sw_1: {
                { let __lp = ((&raw mut (*(dfs)).dfs_proc_phyerr)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((2147483648 as u32))))); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (*(dfs)).dfs_proc_phyerr)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((536870912 as i32)))) as u32))); *__lp = __nv; __nv };
                wlan_dfs::__bf_set_dfs_ignore_dfs(((dfs) as *mut wlan_dfs), (((1 as i32)) as u8));
                {
                    if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                        qdf_trace_msg((((39 as i32)) as u32), (((8 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: enable detects, ignore_dfs %d\0".as_ptr()) as *const u8), ((b"dfs_control\0".as_ptr()) as *const u8), (if (((wlan_dfs::__bf_get_dfs_ignore_dfs(((dfs) as *const wlan_dfs))) as i32)) != 0 { (1 as i32) } else { (0 as i32) }));
                    }
                }
                break '__kf_sw_1;
            },
            10 => '__kf_sw_1: {
                { let __lp = ((&raw mut (*(dfs)).dfs_proc_phyerr)) as *mut u32; let __old = *__lp; let __nv = (__old | ((2147483648 as u32))); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (*(dfs)).dfs_proc_phyerr)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((536870912 as i32)) as u32))); *__lp = __nv; __nv };
                wlan_dfs::__bf_set_dfs_ignore_dfs(((dfs) as *mut wlan_dfs), (0 as u8));
                {
                    if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                        qdf_trace_msg((((39 as i32)) as u32), (((8 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: enable detects, ignore_dfs %d\0".as_ptr()) as *const u8), ((b"dfs_control\0".as_ptr()) as *const u8), (if (((wlan_dfs::__bf_get_dfs_ignore_dfs(((dfs) as *const wlan_dfs))) as i32)) != 0 { (1 as i32) } else { (0 as i32) }));
                    }
                }
                break '__kf_sw_1;
            },
            11 => '__kf_sw_1: {
                {
                    if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                        qdf_trace_msg((((39 as i32)) as u32), (((8 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: TODO disable FFT val=0x%x\0".as_ptr()) as *const u8), ((b"dfs_control\0".as_ptr()) as *const u8), val);
                    }
                }
                break '__kf_sw_1;
            },
            12 => '__kf_sw_1: {
                {
                    if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                        qdf_trace_msg((((39 as i32)) as u32), (((8 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: TODO enable FFT val=0x%x\0".as_ptr()) as *const u8), ((b"dfs_control\0".as_ptr()) as *const u8), val);
                    }
                }
                break '__kf_sw_1;
            },
            13 => '__kf_sw_1: {
                if ((((((insize) as u64)) < ((4u64)))) || ((!(!(indata).is_null())))) {
                    error = ((22 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                }
                (*(dfs)).dfs_debug_mask = (*(((indata) as *mut u32)));
                { let __lp = ((&raw mut (*(dfs)).dfs_debug_mask)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((2147483648 as u32))))); *__lp = __nv; __nv };
                {
                    if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                        qdf_trace_msg((((39 as i32)) as u32), (((8 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: debug level now = 0x%x\0".as_ptr()) as *const u8), ((b"dfs_control\0".as_ptr()) as *const u8), (*(dfs)).dfs_debug_mask);
                    }
                }
                if ((((*(dfs)).dfs_debug_mask) & ((2048 as u32)))) != 0 {
                    (*(dfs)).dfs_event_log_on = (1 as i32);
                } else {
                    if ((((utils_get_dfsdomain((*(dfs)).dfs_pdev_obj)) == ((1 as i32)))) && ((((lmac_is_host_dfs_check_support_enabled((*(dfs)).dfs_pdev_obj)) as i32)) != 0)) {
                        (*(dfs)).dfs_event_log_on = (1 as i32);
                    } else {
                        (*(dfs)).dfs_event_log_on = (0 as i32);
                    }
                }
                break '__kf_sw_1;
            },
            16 => '__kf_sw_1: {
                if ((((((insize) as u64)) < ((4u64)))) || ((!(!(indata).is_null())))) {
                    error = ((22 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                }
                (*(dfs)).wlan_dfs_false_rssi_thres = (((*(((indata) as *mut u32)))) as i32);
                {
                    if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                        qdf_trace_msg((((39 as i32)) as u32), (((8 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: false RSSI threshold now = 0x%x\0".as_ptr()) as *const u8), ((b"dfs_control\0".as_ptr()) as *const u8), (*(dfs)).wlan_dfs_false_rssi_thres);
                    }
                }
                break '__kf_sw_1;
            },
            17 => '__kf_sw_1: {
                if ((((((insize) as u64)) < ((4u64)))) || ((!(!(indata).is_null())))) {
                    error = ((22 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                }
                (*(dfs)).wlan_dfs_peak_mag = (((*(((indata) as *mut u32)))) as i32);
                {
                    if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                        qdf_trace_msg((((39 as i32)) as u32), (((8 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: peak_mag now = 0x%x\0".as_ptr()) as *const u8), ((b"dfs_control\0".as_ptr()) as *const u8), (*(dfs)).wlan_dfs_peak_mag);
                    }
                }
                break '__kf_sw_1;
            },
            20 => '__kf_sw_1: {
                if (((((!(!(outdata).is_null()))) || ((!(!(outsize).is_null()))))) || ((((((*(outsize))) as u64)) < ((4u64))))) {
                    error = ((22 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                }
                (*(outsize)) = (((4u64)) as u32);
                (*(((outdata) as *mut u32))) = (*(dfs)).dfs_cac_valid_time;
                break '__kf_sw_1;
            },
            21 => '__kf_sw_1: {
                if ((((((insize) as u64)) < ((4u64)))) || ((!(!(indata).is_null())))) {
                    error = ((22 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                }
                (*(dfs)).dfs_cac_valid_time = (*(((indata) as *mut u32)));
                {
                    if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                        qdf_trace_msg((((39 as i32)) as u32), (((8 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: dfs timeout = %d\0".as_ptr()) as *const u8), ((b"dfs_control\0".as_ptr()) as *const u8), (*(dfs)).dfs_cac_valid_time);
                    }
                }
                break '__kf_sw_1;
            },
            18 => '__kf_sw_1: {
                if ((((((insize) as u64)) < ((4u64)))) || ((!(!(indata).is_null())))) {
                    error = ((22 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                }
                if ((*(((indata) as *mut u32)))) != 0 {
                    wlan_dfs::__bf_set_dfs_ignore_cac(((dfs) as *mut wlan_dfs), (((1 as i32)) as u8));
                } else {
                    wlan_dfs::__bf_set_dfs_ignore_cac(((dfs) as *mut wlan_dfs), (0 as u8));
                }
                {
                    if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                        qdf_trace_msg((((39 as i32)) as u32), (((8 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: ignore cac = 0x%x\0".as_ptr()) as *const u8), ((b"dfs_control\0".as_ptr()) as *const u8), ((wlan_dfs::__bf_get_dfs_ignore_cac(((dfs) as *const wlan_dfs))) as i32));
                    }
                }
                break '__kf_sw_1;
            },
            19 => '__kf_sw_1: {
                if ((((((insize) as u64)) < ((4u64)))) || ((!(!(indata).is_null())))) {
                    error = ((22 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                }
                if ((*(((indata) as *mut i32)))) != 0 {
                    (*(dfs)).wlan_dfs_nol_timeout = (*(((indata) as *mut i32)));
                } else {
                    (*(dfs)).wlan_dfs_nol_timeout = (1800 as i32);
                }
                {
                    if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                        qdf_trace_msg((((39 as i32)) as u32), (((8 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: nol timeout = %d sec\0".as_ptr()) as *const u8), ((b"dfs_control\0".as_ptr()) as *const u8), (*(dfs)).wlan_dfs_nol_timeout);
                    }
                }
                break '__kf_sw_1;
            },
            1 => '__kf_sw_1: {
                if ((((((insize) as u64)) < ((4u64)))) || ((!(!(indata).is_null())))) {
                    error = ((22 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                }
                data = ((indata) as *mut u32);
                (*(dfs)).wlan_dfstesttime = (*(data));
                { let __lp = ((&raw mut (*(dfs)).wlan_dfstesttime)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_mul((((1000 as i32)) as u32)); *__lp = __nv; __nv };
                break '__kf_sw_1;
            },
            4 => '__kf_sw_1: {
                if (((((!(!(outdata).is_null()))) || ((!(!(outsize).is_null()))))) || ((((((*(outsize))) as u64)) < ((4u64))))) {
                    error = ((22 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                }
                (*(outsize)) = (((4u64)) as u32);
                (*(((outdata) as *mut u32))) = (((*(dfs)).dfs_use_nol) as u32);
                {
                    if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                        qdf_trace_msg((((39 as i32)) as u32), (((8 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: #Phyerr=%d, #false detect=%d, #queued=%d\0".as_ptr()) as *const u8), ((b"dfs_control\0".as_ptr()) as *const u8), (*(dfs)).dfs_phyerr_count, (*(dfs)).dfs_phyerr_reject_count, (*(dfs)).dfs_phyerr_queued_count);
                    }
                }
                {
                    if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                        qdf_trace_msg((((39 as i32)) as u32), (((4 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: dfs_phyerr_freq_min=%d, dfs_phyerr_freq_max=%d\0".as_ptr()) as *const u8), ((b"dfs_control\0".as_ptr()) as *const u8), (*(dfs)).dfs_phyerr_freq_min, (*(dfs)).dfs_phyerr_freq_max);
                    }
                }
                {
                    if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                        qdf_trace_msg((((39 as i32)) as u32), (((4 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: Total radar events detected=%d, entries in the radar queue follows:\0".as_ptr()) as *const u8), ((b"dfs_control\0".as_ptr()) as *const u8), (*(dfs)).dfs_event_log_count);
                    }
                }
                {
                    i = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) < ((256 as i32)))) && (((i) < ((*(dfs)).dfs_event_log_count))))) { break '__kf_loop_2; }
                        {
                            if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (false))) || (((((256 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                                qdf_trace_msg((((39 as i32)) as u32), (((8 as i32)) as u32), ((b"WLAN_DEBUG_DFS : %s: ts=%llu diff_ts=%u rssi=%u dur=%u, is_chirp=%d, seg_id=%d, sidx=%d, freq_offset=%d.%dMHz, peak_mag=%d, total_gain=%d, mb_gain=%d, relpwr_db=%d, delta_diff=%d, delta_peak=%d, psidx_diff=%d\n\0".as_ptr()) as *const u8), ((b"dfs_control\0".as_ptr()) as *const u8), ((*((((&raw mut (*(dfs)).radar_log)) as *mut dfs_event_log)).wrapping_offset((i) as isize))).ts, ((*((((&raw mut (*(dfs)).radar_log)) as *mut dfs_event_log)).wrapping_offset((i) as isize))).diff_ts, ((((*((((&raw mut (*(dfs)).radar_log)) as *mut dfs_event_log)).wrapping_offset((i) as isize))).rssi) as i32), ((((*((((&raw mut (*(dfs)).radar_log)) as *mut dfs_event_log)).wrapping_offset((i) as isize))).dur) as i32), ((*((((&raw mut (*(dfs)).radar_log)) as *mut dfs_event_log)).wrapping_offset((i) as isize))).is_chirp, ((((*((((&raw mut (*(dfs)).radar_log)) as *mut dfs_event_log)).wrapping_offset((i) as isize))).seg_id) as i32), ((*((((&raw mut (*(dfs)).radar_log)) as *mut dfs_event_log)).wrapping_offset((i) as isize))).sidx, { let __a: i32 = ((((*((((&raw mut (*(dfs)).radar_log)) as *mut dfs_event_log)).wrapping_offset((i) as isize))).freq_offset_khz) as i32); let __b: i32 = (1000 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, { let __a: i32 = { let mut __x: i32 = ((((*((((&raw mut (*(dfs)).radar_log)) as *mut dfs_event_log)).wrapping_offset((i) as isize))).freq_offset_khz) as i32);
(if ((__x) < ((0 as i32))) { (__x).wrapping_neg() } else { __x }) }; let __b: i32 = (1000 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }, ((*((((&raw mut (*(dfs)).radar_log)) as *mut dfs_event_log)).wrapping_offset((i) as isize))).peak_mag, ((*((((&raw mut (*(dfs)).radar_log)) as *mut dfs_event_log)).wrapping_offset((i) as isize))).total_gain, ((*((((&raw mut (*(dfs)).radar_log)) as *mut dfs_event_log)).wrapping_offset((i) as isize))).mb_gain, ((*((((&raw mut (*(dfs)).radar_log)) as *mut dfs_event_log)).wrapping_offset((i) as isize))).relpwr_db, ((((*((((&raw mut (*(dfs)).radar_log)) as *mut dfs_event_log)).wrapping_offset((i) as isize))).delta_diff) as i32), ((((*((((&raw mut (*(dfs)).radar_log)) as *mut dfs_event_log)).wrapping_offset((i) as isize))).delta_peak) as i32), ((((*((((&raw mut (*(dfs)).radar_log)) as *mut dfs_event_log)).wrapping_offset((i) as isize))).psidx_diff) as i32));
                            }
                        }
                    }
                }
                (*(dfs)).dfs_event_log_count = (0 as i32);
                (*(dfs)).dfs_phyerr_count = (0 as i32);
                (*(dfs)).dfs_phyerr_reject_count = (0 as i32);
                (*(dfs)).dfs_phyerr_queued_count = (0 as i32);
                (*(dfs)).dfs_phyerr_freq_min = (2147483647 as i32);
                (*(dfs)).dfs_phyerr_freq_max = (0 as i32);
                break '__kf_sw_1;
            },
            5 => '__kf_sw_1: {
                if ((((((insize) as u64)) < ((4u64)))) || ((!(!(indata).is_null())))) {
                    error = ((22 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                }
                (*(dfs)).dfs_use_nol = (((*(((indata) as *mut u32)))) as i32);
                usenol_pdev_param = (*(dfs)).dfs_use_nol;
                if (*(dfs)).dfs_is_offload_enabled {
                    if (((*(dfs)).dfs_use_nol) == ((2 as i32))) {
                        usenol_pdev_param = (0 as i32);
                    }
                    tgt_dfs_send_usenol_pdev_param((*(dfs)).dfs_pdev_obj, (usenol_pdev_param) != 0);
                }
                break '__kf_sw_1;
            },
            25 => '__kf_sw_1: {
                if ((((((*(dfs)).dfs_is_offload_enabled) as i32)) != 0) && (((utils_get_dfsdomain((*(dfs)).dfs_pdev_obj)) == ((1 as i32))))) {
                    if ((((((insize) as u64)) < ((4u64)))) || ((!(!(indata).is_null())))) {
                        error = ((22 as i32)).wrapping_neg();
                        break '__kf_sw_1;
                    }
                    dfs_set_disable_radar_marking(dfs, ((*(((indata) as *mut u8)))) != 0);
                }
                break '__kf_sw_1;
            },
            26 => '__kf_sw_1: {
                if (((((!(!(outdata).is_null()))) || ((!(!(outsize).is_null()))))) || ((((((*(outsize))) as u64)) < ((1u64))))) {
                    error = ((22 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                }
                if (*(dfs)).dfs_is_offload_enabled {
                    (*(outsize)) = (((1u64)) as u32);
                    (*(((outdata) as *mut u8))) = ((dfs_get_disable_radar_marking(dfs)) as u8);
                }
                break '__kf_sw_1;
            },
            14 => '__kf_sw_1: {
                if (((((!(!(outdata).is_null()))) || ((!(!(outsize).is_null()))))) || ((((((*(outsize))) as u64)) < ((616u64))))) {
                    error = ((22 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                }
                (*(outsize)) = (((616u64)) as u32);
                nol = ((outdata) as *mut dfsreq_nolinfo);
                {
                    qdf_spin_lock_bh((((&raw mut (*(dfs)).dfs_nol_lock)) as *mut qdf_spinlock), ((b"dfs_control\0".as_ptr()) as *const u8));
                    dfs_get_nol(dfs, (((&raw mut (*(nol)).dfs_nol)) as *mut dfsreq_nolelem), (((((&raw mut (*(nol)).dfs_ch_nchans)) as *mut u32)) as *mut i32));
                    qdf_spin_unlock_bh((((&raw mut (*(dfs)).dfs_nol_lock)) as *mut qdf_spinlock));
                }
                {
                    qdf_spin_lock_bh((((&raw mut (*(dfs)).dfs_nol_lock)) as *mut qdf_spinlock), ((b"dfs_control\0".as_ptr()) as *const u8));
                    dfs_print_nol(dfs);
                    qdf_spin_unlock_bh((((&raw mut (*(dfs)).dfs_nol_lock)) as *mut qdf_spinlock));
                }
                break '__kf_sw_1;
            },
            15 => '__kf_sw_1: {
                if ((((((insize) as u64)) < ((616u64)))) || ((!(!(indata).is_null())))) {
                    error = ((22 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                }
                nol = ((indata) as *mut dfsreq_nolinfo);
                dfs_set_nol(dfs, (((&raw mut (*(nol)).dfs_nol)) as *mut dfsreq_nolelem), (((*(nol)).dfs_ch_nchans) as i32));
                break '__kf_sw_1;
            },
            8 => '__kf_sw_1: {
                {
                    qdf_spin_lock_bh((((&raw mut (*(dfs)).dfs_nol_lock)) as *mut qdf_spinlock), ((b"dfs_control\0".as_ptr()) as *const u8));
                    dfs_print_nol(dfs);
                    qdf_spin_unlock_bh((((&raw mut (*(dfs)).dfs_nol_lock)) as *mut qdf_spinlock));
                }
                break '__kf_sw_1;
            },
            22 => '__kf_sw_1: {
                dfs_print_nolhistory(dfs);
                break '__kf_sw_1;
            },
            23 => '__kf_sw_1: {
                dfs_print_precaclists(dfs);
                break '__kf_sw_1;
            },
            24 => '__kf_sw_1: {
                dfs_reset_precac_lists(dfs);
                break '__kf_sw_1;
            },
            27 => '__kf_sw_1: {
                error = ((dfs_inject_synthetic_pulse_sequence(dfs, ((indata) as *mut u8))) as i32);
                if (error) != 0 {
                    if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                        qdf_trace_msg((((39 as i32)) as u32), (((8 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: Not injected Synthetic pulse\0".as_ptr()) as *const u8), ((b"dfs_control\0".as_ptr()) as *const u8));
                    }
                }
                break '__kf_sw_1;
            },
            28 => '__kf_sw_1: {
                if ((((((insize) as u64)) < ((1u64)))) || ((!(!(indata).is_null())))) {
                    error = ((22 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                }
                dfs_allow_hw_pulses(dfs, (!((!(((*(((indata) as *mut u8)))) != 0)))));
                break '__kf_sw_1;
            },
            29 => '__kf_sw_1: {
                (*(dfs)).dfs_pri_multiplier = (*(((indata) as *mut i32)));
                {
                    if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                        qdf_trace_msg((((39 as i32)) as u32), (((8 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: Set dfs pri multiplier to %d, dfsdomain %d\0".as_ptr()) as *const u8), ((b"dfs_control\0".as_ptr()) as *const u8), (*(dfs)).dfs_pri_multiplier, (*(dfs)).dfsdomain);
                    }
                }
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                error = ((22 as i32)).wrapping_neg();
            },
        }
    } // label: bad
    return error;
    0 as i32
}

// source line 729
#[inline(always)]
unsafe extern "C" fn dfs_is_chan_punc_same_as_given_punc(mut dfs_curchan: *mut dfs_channel, mut dfs_chan_punc_pattern: u16) -> bool {
    return (((((*(dfs_curchan)).dfs_ch_punc_pattern) as i32)) == (((dfs_chan_punc_pattern) as i32)));
}

// source line 757
unsafe extern "C" fn dfs_is_curchan_same_as_given_chan(mut dfs_curchan: *mut dfs_channel, mut dfs_ch_freq: u16, mut dfs_ch_flags: u64, mut dfs_ch_flagext: u16, mut dfs_ch_vhtop_ch_freq_seg1: u8, mut dfs_ch_vhtop_ch_freq_seg2: u8, mut dfs_chan_punc_pattern: u16) -> bool {
    if (((((((((((((((*(dfs_curchan)).dfs_ch_freq) as i32)) == (((dfs_ch_freq) as i32)))) && ((((*(dfs_curchan)).dfs_ch_flags) == (dfs_ch_flags))))) && ((((((*(dfs_curchan)).dfs_ch_flagext) as i32)) == (((dfs_ch_flagext) as i32)))))) && ((((((*(dfs_curchan)).dfs_ch_vhtop_ch_freq_seg1) as i32)) == (((dfs_ch_vhtop_ch_freq_seg1) as i32)))))) && ((((((*(dfs_curchan)).dfs_ch_vhtop_ch_freq_seg2) as i32)) == (((dfs_ch_vhtop_ch_freq_seg2) as i32)))))) && ((((dfs_is_chan_punc_same_as_given_punc(dfs_curchan, dfs_chan_punc_pattern)) as i32)) != 0)) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 781
#[inline(always)]
unsafe extern "C" fn dfs_set_cur_chan_punc_pattern(mut dfs: *mut wlan_dfs, mut dfs_ch_punc_pattern: u16) {
    (*((*(dfs)).dfs_curchan)).dfs_ch_punc_pattern = dfs_ch_punc_pattern;
}

// source line 795
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfs_set_current_channel_for_freq(mut dfs: *mut wlan_dfs, mut dfs_chan_freq: u16, mut dfs_chan_flags: u64, mut dfs_chan_flagext: u16, mut dfs_chan_ieee: u8, mut dfs_chan_vhtop_freq_seg1: u8, mut dfs_chan_vhtop_freq_seg2: u8, mut dfs_chan_mhz_freq_seg1: u16, mut dfs_chan_mhz_freq_seg2: u16, mut dfs_ch_punc_pattern: u16, mut is_channel_updated: *mut bool) {
    if !(is_channel_updated).is_null() {
        (*(is_channel_updated)) = ((0 as i32)) != 0;
    }
    if (!(!(dfs).is_null())) {
        {
            if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: dfs is NULL\0".as_ptr()) as *const u8), ((b"dfs_set_current_channel_for_freq\0".as_ptr()) as *const u8));
            }
        }
        return;
    }
    if dfs_is_curchan_same_as_given_chan((*(dfs)).dfs_curchan, dfs_chan_freq, dfs_chan_flags, dfs_chan_flagext, dfs_chan_vhtop_freq_seg1, dfs_chan_vhtop_freq_seg2, dfs_ch_punc_pattern) {
        {
            if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                qdf_trace_msg((((39 as i32)) as u32), (((4 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: dfs_curchan already updated\0".as_ptr()) as *const u8), ((b"dfs_set_current_channel_for_freq\0".as_ptr()) as *const u8));
            }
        }
        return;
    }
    if ((*((*(dfs)).dfs_curchan)).dfs_ch_freq) != 0 {
        qdf_mem_copy((((*(dfs)).dfs_prevchan) as *mut core::ffi::c_void), (((*(dfs)).dfs_curchan) as *const core::ffi::c_void), (((32u64)) as u32));
    }
    (*((*(dfs)).dfs_curchan)).dfs_ch_freq = dfs_chan_freq;
    (*((*(dfs)).dfs_curchan)).dfs_ch_flags = dfs_chan_flags;
    (*((*(dfs)).dfs_curchan)).dfs_ch_flagext = dfs_chan_flagext;
    (*((*(dfs)).dfs_curchan)).dfs_ch_ieee = dfs_chan_ieee;
    (*((*(dfs)).dfs_curchan)).dfs_ch_vhtop_ch_freq_seg1 = dfs_chan_vhtop_freq_seg1;
    (*((*(dfs)).dfs_curchan)).dfs_ch_vhtop_ch_freq_seg2 = dfs_chan_vhtop_freq_seg2;
    (*((*(dfs)).dfs_curchan)).dfs_ch_mhz_freq_seg1 = dfs_chan_mhz_freq_seg1;
    (*((*(dfs)).dfs_curchan)).dfs_ch_mhz_freq_seg2 = dfs_chan_mhz_freq_seg2;
    dfs_set_cur_chan_punc_pattern(dfs, dfs_ch_punc_pattern);
    if !(is_channel_updated).is_null() {
        (*(is_channel_updated)) = ((1 as i32)) != 0;
    }
    if (*(dfs)).dfs_use_puncture {
        dfs_handle_dfs_puncture_unpuncture(dfs);
    }
}

// source line 851
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfs_update_cur_chan_flags(mut dfs: *mut wlan_dfs, mut flags: u64, mut flagext: u16) {
    (*((*(dfs)).dfs_curchan)).dfs_ch_flags = flags;
    (*((*(dfs)).dfs_curchan)).dfs_ch_flagext = flagext;
}

// source line 859
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfs_reinit_timers(mut dfs: *mut wlan_dfs) -> i32 {
    dfs_cac_timer_attach(dfs);
    dfs_zero_cac_timer_init((*(dfs)).dfs_soc_obj);
    dfs_main_task_testtimer_init(dfs);
    return (0 as i32);
}

// source line 867
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfs_reset_dfs_prevchan(mut dfs: *mut wlan_dfs) {
    qdf_mem_zero((((*(dfs)).dfs_prevchan) as *mut core::ffi::c_void), (((32u64)) as u32));
}

// source line 927
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfs_chan_to_ch_width(mut chan: *mut dfs_channel) -> u16 {
    let mut ch_width: u16 = 0 as u16;
    if (!(!(chan).is_null())) {
        return (0 as u16);
    }
    if (((((((*(chan)).dfs_ch_flags) & ((((2199023255808 as i64)) as u64)))) == ((((2199023255808 as i64)) as u64)))) || ((((((*(chan)).dfs_ch_flags) & ((((2267742732288 as i64)) as u64)))) == ((((2267742732288 as i64)) as u64))))) {
        ch_width = (((320 as i32)) as u16);
    } else {
        if (((((((((*(chan)).dfs_ch_flags) & ((((67109120 as i32)) as u64)))) == ((((67109120 as i32)) as u64)))) || ((((((((*(chan)).dfs_ch_flags) & ((((17179869440 as i64)) as u64)))) == ((((17179869440 as i64)) as u64)))) || ((((((*(chan)).dfs_ch_flags) & ((((85899345920 as i64)) as u64)))) == ((((85899345920 as i64)) as u64)))))))) || ((((((((*(chan)).dfs_ch_flags) & ((((1099511628032 as i64)) as u64)))) == ((((1099511628032 as i64)) as u64)))) || ((((((*(chan)).dfs_ch_flags) & ((((1168231104512 as i64)) as u64)))) == ((((1168231104512 as i64)) as u64))))))) {
            ch_width = (((160 as i32)) as u16);
        } else {
            if (((((((((*(chan)).dfs_ch_flags) & ((((8388864 as i32)) as u64)))) == ((((8388864 as i32)) as u64)))) || ((((((((*(chan)).dfs_ch_flags) & ((((8589934848 as i64)) as u64)))) == ((((8589934848 as i64)) as u64)))) || ((((((*(chan)).dfs_ch_flags) & ((((77309411328 as i64)) as u64)))) == ((((77309411328 as i64)) as u64)))))))) || ((((((((*(chan)).dfs_ch_flags) & ((((549755814144 as i64)) as u64)))) == ((((549755814144 as i64)) as u64)))) || ((((((*(chan)).dfs_ch_flags) & ((((618475290624 as i64)) as u64)))) == ((((618475290624 as i64)) as u64))))))) {
                ch_width = (((80 as i32)) as u16);
            } else {
                if (((((((((((((((((((*(chan)).dfs_ch_flags) & ((((2097408 as i32)) as u64)))) == ((((2097408 as i32)) as u64)))) || ((((((*(chan)).dfs_ch_flags) & ((((4194560 as i32)) as u64)))) == ((((4194560 as i32)) as u64)))))) || ((((((*(chan)).dfs_ch_flags) & ((((131328 as i32)) as u64)))) == ((((131328 as i32)) as u64)))))) || ((((((*(chan)).dfs_ch_flags) & ((((262400 as i32)) as u64)))) == ((((262400 as i32)) as u64)))))) || ((((((((*(chan)).dfs_ch_flags) & ((((536871168 as i32)) as u64)))) == ((((536871168 as i32)) as u64)))) || ((((((*(chan)).dfs_ch_flags) & ((((69256347648 as i64)) as u64)))) == ((((69256347648 as i64)) as u64)))))))) || ((((((((*(chan)).dfs_ch_flags) & ((((1073742080 as i32)) as u64)))) == ((((1073742080 as i32)) as u64)))) || ((((((*(chan)).dfs_ch_flags) & ((((69793218560 as i64)) as u64)))) == ((((69793218560 as i64)) as u64)))))))) || ((((((((*(chan)).dfs_ch_flags) & ((((137438953728 as i64)) as u64)))) == ((((137438953728 as i64)) as u64)))) || ((((((*(chan)).dfs_ch_flags) & ((((206158430208 as i64)) as u64)))) == ((((206158430208 as i64)) as u64)))))))) || ((((((((*(chan)).dfs_ch_flags) & ((((274877907200 as i64)) as u64)))) == ((((274877907200 as i64)) as u64)))) || ((((((*(chan)).dfs_ch_flags) & ((((343597383680 as i64)) as u64)))) == ((((343597383680 as i64)) as u64))))))) {
                    ch_width = (((40 as i32)) as u16);
                } else {
                    if (((((((((((((*(chan)).dfs_ch_flags) & ((((320 as i32)) as u64)))) == ((((320 as i32)) as u64)))) || ((((((*(chan)).dfs_ch_flags) & ((((65792 as i32)) as u64)))) == ((((65792 as i32)) as u64)))))) || ((((((*(chan)).dfs_ch_flags) & ((((1048832 as i32)) as u64)))) == ((((1048832 as i32)) as u64)))))) || ((((((((*(chan)).dfs_ch_flags) & ((((268435712 as i32)) as u64)))) == ((((268435712 as i32)) as u64)))) || ((((((*(chan)).dfs_ch_flags) & ((((68987912192 as i64)) as u64)))) == ((((68987912192 as i64)) as u64)))))))) || ((((((((*(chan)).dfs_ch_flags) & ((((68719476992 as i64)) as u64)))) == ((((68719476992 as i64)) as u64)))) || ((((((*(chan)).dfs_ch_flags) & ((((68719476736 as i64)) as u64)))) == ((((68719476736 as i64)) as u64))))))) {
                        ch_width = (((20 as i32)) as u16);
                    } else {
                        ch_width = (0 as u16);
                    }
                }
            }
        }
    }
    return ch_width;
}

