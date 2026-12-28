// ===========================================================================
// LAYER 1: Module Core Logic — cds_reg_service
// Source: qcom/opensource/wlan/qcacld-3.0/core/cds/src/cds_reg_service.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 36
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_get_vendor_reg_flags(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32, mut bandwidth: u16, mut is_ht_enabled: bool, mut is_vht_enabled: bool) -> u32 {
    let mut flags: u32 = (0 as u32);
    let mut state: u32 = 0 as u32;
    let mut ch_params: ch_params = core::mem::zeroed::<ch_params>();
    let mut sec_freq: u32 = 0 as u32;
    state = wlan_reg_get_channel_state_for_pwrmode(pdev, freq, (0 as i32));
    if ((state) == ((((4 as i32)) as u32))) {
        return flags;
    }
    if ((state) == ((((2 as i32)) as u32))) {
        { let __old = flags; let __nv = (__old | ((((512 as i32)) as u32))); flags = __nv; __nv };
    }
    if ((state) == ((0 as u32))) {
        { let __old = flags; let __nv = (__old | ((((33554432 as i32)) as u32))); flags = __nv; __nv };
    }
    if wlan_reg_is_24ghz_ch_freq(freq) {
        if ((((((((bandwidth) as i32)) == ((4 as i32)))) || (((((bandwidth) as i32)) == ((3 as i32)))))) || (((((bandwidth) as i32)) == ((2 as i32))))) {
            bandwidth = (((1 as i32)) as u16);
        }
        { let __old = flags; let __nv = (__old | ((((128 as i32)) as u32))); flags = __nv; __nv };
    } else {
        { let __old = flags; let __nv = (__old | ((((256 as i32)) as u32))); flags = __nv; __nv };
    }
    qdf_mem_zero((((((&raw mut (ch_params))) as *mut ch_params)) as *mut core::ffi::c_void), (((24u64)) as u32));
    let __kf_sw_s_1: usize = match ((((bandwidth) as i32)) as i128) {
        4 => 0,
        3 => 1,
        2 => 2,
        1 => 3,
        0 => 4,
        6 => 5,
        5 => 6,
        _ => 7,
    };
    '__kf_sw_1: {
        if __kf_sw_s_1 <= 0 {
            (ch_params).ch_width = ((bandwidth) as u32);
            if ((wlan_reg_get_5g_bonded_channel_state_for_pwrmode(pdev, freq, (((&raw mut (ch_params))) as *mut ch_params), (0 as i32))) != ((((4 as i32)) as u32))) {
                if is_vht_enabled {
                    { let __old = flags; let __nv = (__old | ((((134217728 as i32)) as u32))); flags = __nv; __nv };
                }
            }
            bandwidth = (((3 as i32)) as u16);
        }
        if __kf_sw_s_1 <= 1 {
            (ch_params).ch_width = ((bandwidth) as u32);
            if ((wlan_reg_get_5g_bonded_channel_state_for_pwrmode(pdev, freq, (((&raw mut (ch_params))) as *mut ch_params), (0 as i32))) != ((((4 as i32)) as u32))) {
                if is_vht_enabled {
                    { let __old = flags; let __nv = (__old | ((((67108864 as i32)) as u32))); flags = __nv; __nv };
                }
            }
            bandwidth = (((2 as i32)) as u16);
        }
        if __kf_sw_s_1 <= 2 {
            (ch_params).ch_width = ((bandwidth) as u32);
            if ((wlan_reg_get_5g_bonded_channel_state_for_pwrmode(pdev, freq, (((&raw mut (ch_params))) as *mut ch_params), (0 as i32))) != ((((4 as i32)) as u32))) {
                if is_vht_enabled {
                    { let __old = flags; let __nv = (__old | ((((8388608 as i32)) as u32))); flags = __nv; __nv };
                }
            }
            bandwidth = (((1 as i32)) as u16);
        }
        if __kf_sw_s_1 <= 3 {
            qdf_mem_zero((((((&raw mut (ch_params))) as *mut ch_params)) as *mut core::ffi::c_void), (((24u64)) as u32));
            (ch_params).ch_width = ((bandwidth) as u32);
            wlan_reg_set_channel_params_for_pwrmode(pdev, freq, (0 as u32), (((&raw mut (ch_params))) as *mut ch_params), (0 as i32));
            if (((((ch_params).sec_ch_offset) as i32)) == ((1 as i32))) {
                sec_freq = ((freq).wrapping_add((((20 as i32)) as u32)));
            } else {
                if (((((ch_params).sec_ch_offset) as i32)) == ((3 as i32))) {
                    sec_freq = ((freq).wrapping_sub((((20 as i32)) as u32)));
                } else {
                    sec_freq = (0 as u32);
                }
            }
            if ((wlan_reg_get_bonded_channel_state_for_pwrmode(pdev, freq, ((bandwidth) as u32), sec_freq, (0 as i32))) != ((((4 as i32)) as u32))) {
                if (((((ch_params).sec_ch_offset) as i32)) == ((1 as i32))) {
                    { let __old = flags; let __nv = (__old | ((((131072 as i32)) as u32))); flags = __nv; __nv };
                    if is_vht_enabled {
                        { let __old = flags; let __nv = (__old | ((((2097152 as i32)) as u32))); flags = __nv; __nv };
                    }
                } else {
                    if (((((ch_params).sec_ch_offset) as i32)) == ((3 as i32))) {
                        { let __old = flags; let __nv = (__old | ((((262144 as i32)) as u32))); flags = __nv; __nv };
                        if is_vht_enabled {
                            { let __old = flags; let __nv = (__old | ((((4194304 as i32)) as u32))); flags = __nv; __nv };
                        }
                    }
                }
            }
            bandwidth = (0 as u16);
        }
        if __kf_sw_s_1 <= 4 {
            if is_vht_enabled {
                { let __old = flags; let __nv = (__old | ((((1048576 as i32)) as u32))); flags = __nv; __nv };
            }
            if is_ht_enabled {
                { let __old = flags; let __nv = (__old | ((((65536 as i32)) as u32))); flags = __nv; __nv };
            }
            bandwidth = (((6 as i32)) as u16);
        }
        if __kf_sw_s_1 <= 5 {
            if ((((wlan_reg_get_bonded_channel_state_for_pwrmode(pdev, freq, ((bandwidth) as u32), (0 as u32), (0 as i32))) != ((((4 as i32)) as u32)))) && ((((cds_is_10_mhz_enabled()) as i32)) != 0)) {
                { let __old = flags; let __nv = (__old | ((((16384 as i32)) as u32))); flags = __nv; __nv };
            }
            bandwidth = (((5 as i32)) as u16);
        }
        if __kf_sw_s_1 <= 6 {
            if ((((wlan_reg_get_bonded_channel_state_for_pwrmode(pdev, freq, ((bandwidth) as u32), (0 as u32), (0 as i32))) != ((((4 as i32)) as u32)))) && ((((cds_is_5_mhz_enabled()) as i32)) != 0)) {
                { let __old = flags; let __nv = (__old | ((((32768 as i32)) as u32))); flags = __nv; __nv };
            }
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 7 {
            qdf_trace_msg((((56 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: invalid channel width value %d\0".as_ptr()) as *const u8), ((b"cds_get_vendor_reg_flags\0".as_ptr()) as *const u8), ((bandwidth) as i32));
        }
    }
    return flags;
}

