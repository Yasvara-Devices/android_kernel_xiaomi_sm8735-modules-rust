// ===========================================================================
// LAYER 1: Module Core Logic — cds_utils
// Source: qcom/opensource/wlan/qcacld-3.0/core/cds/src/cds_utils.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 73
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_get_mmie_size() -> u8 {
    return (((18u64)) as u8);
}

// source line 79
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_get_gmac_mmie_size() -> u8 {
    return (((26u64)) as u8);
}

// source line 90
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_chan_to_freq(mut chan: u8) -> u32 {
    if ((((chan) as i32)) < ((14 as i32))) {
        return (((((2407 as i32)).wrapping_add(((((chan) as i32)).wrapping_mul((5 as i32)))))) as u32);
    } else {
        if ((((chan) as i32)) == ((14 as i32))) {
            return (((2484 as i32)) as u32);
        } else {
            if ((((chan) as i32)) < ((27 as i32))) {
                return (((((2512 as i32)).wrapping_add(((((((chan) as i32)).wrapping_sub((15 as i32)))).wrapping_mul((20 as i32)))))) as u32);
            } else {
                if ((((chan) as i32)) == ((170 as i32))) {
                    return (((5852 as i32)) as u32);
                } else {
                    return (((((5000 as i32)).wrapping_add(((((chan) as i32)).wrapping_mul((5 as i32)))))) as u32);
                }
            }
        }
    }
    0 as u32
}

// source line 105
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_freq_to_chan(mut freq: u32) -> u8 {
    let mut chan: u8 = 0 as u8;
    if ((((freq) > ((((2407 as i32)) as u32)))) && (((freq) < ((((2484 as i32)) as u32))))) {
        chan = (({ let __a: u32 = ((freq).wrapping_sub((((2407 as i32)) as u32))); let __b: u32 = (((5 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u8);
    } else {
        if ((freq) == ((((2484 as i32)) as u32))) {
            chan = (((14 as i32)) as u8);
        } else {
            if ((((freq) > ((((2407 as i32)) as u32)))) && (((freq) < ((((5000 as i32)) as u32))))) {
                chan = (((({ let __a: u32 = ((freq).wrapping_sub((((2512 as i32)) as u32))); let __b: u32 = (((20 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((15 as i32)) as u32)))) as u8);
            } else {
                chan = (({ let __a: u32 = ((freq).wrapping_sub((((5000 as i32)) as u32))); let __b: u32 = (((5 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u8);
            }
        }
    }
    return chan;
}

// source line 121
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_chan_to_band(mut chan: u32) -> u32 {
    if ((chan) <= ((((14 as i32)) as u32))) {
        return (((1 as i32)) as u32);
    }
    return (((2 as i32)) as u32);
}

// source line 129
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_copy_hlp_info(mut input_dst_mac: *mut qdf_mac_addr, mut input_src_mac: *mut qdf_mac_addr, mut input_hlp_data_len: u16, mut input_hlp_data: *mut u8, mut output_dst_mac: *mut qdf_mac_addr, mut output_src_mac: *mut qdf_mac_addr, mut output_hlp_data_len: *mut u16, mut output_hlp_data: *mut u8) {
    if (!((input_hlp_data_len) != 0)) {
        __qdf_trace_noop((((56 as i32)) as u32), ((b"Input HLP data len zero\n\0".as_ptr()) as *const u8));
        return;
    }
    if (!(!(input_dst_mac).is_null())) {
        __qdf_trace_noop((((56 as i32)) as u32), ((b"HLP destination mac NULL\0".as_ptr()) as *const u8));
        return;
    }
    if (!(!(input_src_mac).is_null())) {
        __qdf_trace_noop((((56 as i32)) as u32), ((b"HLP source mac NULL\0".as_ptr()) as *const u8));
        return;
    }
    qdf_copy_macaddr(output_dst_mac, ((input_dst_mac) as *const qdf_mac_addr));
    qdf_copy_macaddr(output_src_mac, ((input_src_mac) as *const qdf_mac_addr));
    (*(output_hlp_data_len)) = input_hlp_data_len;
    qdf_mem_copy(((output_hlp_data) as *mut core::ffi::c_void), ((input_hlp_data) as *const core::ffi::c_void), ((input_hlp_data_len) as u32));
}

