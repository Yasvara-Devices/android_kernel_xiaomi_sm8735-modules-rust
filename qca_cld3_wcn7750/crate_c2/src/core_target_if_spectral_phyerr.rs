// ===========================================================================
// LAYER 1: Module Core Logic — target_if_spectral_phyerr
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/target_if/spectral/target_if_spectral_phyerr.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_t11_clamp_fft_bin_value"]
    fn clamp_fft_bin_value(fft_bin_value: u16, pwr_format: u16) -> u8;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c2_t11_reset_160mhz_delivery_state_machine"]
    fn reset_160mhz_delivery_state_machine(spectral: *mut target_if_spectral, smode: u32);
}

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_target_if_spectral_process_report_gen3: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad target_if_spectral_process_report_gen3 ; .previous");

// source line 68
#[inline(always)]
unsafe extern "C" fn target_if_spectral_hexdump(mut _buf: *mut u8, mut _len: i32) {
    let mut i: i32 = 0 as i32;
    let mut r#mod: i32 = 0 as i32;
    let mut ascii: [u8; 17] = core::mem::zeroed::<[u8; 17]>();
    let mut pc: *mut u8 = _buf;
    let mut hexdump_line: [u8; 81] = core::mem::zeroed::<[u8; 81]>();
    let mut loc: i32 = (0 as i32);
    qdf_mem_zero((((((&raw mut (hexdump_line))) as *mut u8)) as *mut core::ffi::c_void), (((81u64)) as u32));
    if ((_len) <= ((0 as i32))) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: buffer len is %d, too short\0".as_ptr()) as *const u8), ((b"target_if_spectral_hexdump\0".as_ptr()) as *const u8), _len);
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (_len))) { break '__kf_loop_1; }
            r#mod = { let __a: i32 = i; let __b: i32 = (16 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b };
            if (!((r#mod) != 0)) {
                if (i) != 0 {
                    if ((((loc) as u64)) >= ((81u64))) {
                        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: loc index is %u, greater than hexdump_line array size\0".as_ptr()) as *const u8), ((b"target_if_spectral_hexdump\0".as_ptr()) as *const u8), loc);
                        return;
                    }
                    { let __old = loc; let __nv = __old.wrapping_add(snprintf((((((((&raw mut (hexdump_line))) as *mut u8)).wrapping_offset((loc) as isize))) as *mut u8), (((81u64)).wrapping_sub(((loc) as u64))), ((b"  %s\0".as_ptr()) as *const u8), (((&raw mut (ascii))) as *mut u8))); loc = __nv; __nv };
                    __qdf_trace_noop((((86 as i32)) as u32), ((b"%s\0".as_ptr()) as *const u8), (((&raw mut (hexdump_line))) as *mut u8));
                    qdf_mem_zero((((((&raw mut (hexdump_line))) as *mut u8)) as *mut core::ffi::c_void), (((81u64)) as u32));
                    loc = (0 as i32);
                }
            }
            if ((((loc) as u64)) >= ((81u64))) {
                qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: loc index is %u, greater than hexdump_line array size\0".as_ptr()) as *const u8), ((b"target_if_spectral_hexdump\0".as_ptr()) as *const u8), loc);
                return;
            }
            { let __old = loc; let __nv = __old.wrapping_add(snprintf((((((((&raw mut (hexdump_line))) as *mut u8)).wrapping_offset((loc) as isize))) as *mut u8), (((81u64)).wrapping_sub(((loc) as u64))), ((b" %02x\0".as_ptr()) as *const u8), (((*(pc).wrapping_offset((i) as isize))) as i32))); loc = __nv; __nv };
            if (((((((*(pc).wrapping_offset((i) as isize))) as i32)) < ((32 as i32)))) || ((((((*(pc).wrapping_offset((i) as isize))) as i32)) > ((126 as i32))))) {
                (*((((&raw mut (ascii))) as *mut u8)).wrapping_offset((r#mod) as isize)) = (((46 as i32)) as u8);
            } else {
                (*((((&raw mut (ascii))) as *mut u8)).wrapping_offset((r#mod) as isize)) = (*(pc).wrapping_offset((i) as isize));
            }
            (*((((&raw mut (ascii))) as *mut u8)).wrapping_offset((((r#mod).wrapping_add((1 as i32)))) as isize)) = (0 as u8);
        }
    }
    '__kf_loop_2: while (({ let __a: i32 = i; let __b: i32 = (16 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) != ((0 as i32))) {
        if ((((loc) as u64)) >= ((81u64))) {
            qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: loc index is %u, greater than hexdump_line array size\0".as_ptr()) as *const u8), ((b"target_if_spectral_hexdump\0".as_ptr()) as *const u8), loc);
            return;
        }
        { let __old = loc; let __nv = __old.wrapping_add(snprintf((((((((&raw mut (hexdump_line))) as *mut u8)).wrapping_offset((loc) as isize))) as *mut u8), (((81u64)).wrapping_sub(((loc) as u64))), ((b"   \0".as_ptr()) as *const u8))); loc = __nv; __nv };
        { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
    }
    if ((((loc) as u64)) >= ((81u64))) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: loc index is %u, greater than hexdump_line array size\0".as_ptr()) as *const u8), ((b"target_if_spectral_hexdump\0".as_ptr()) as *const u8), loc);
        return;
    }
    snprintf((((((((&raw mut (hexdump_line))) as *mut u8)).wrapping_offset((loc) as isize))) as *mut u8), (((81u64)).wrapping_sub(((loc) as u64))), ((b"  %s\0".as_ptr()) as *const u8), (((&raw mut (ascii))) as *mut u8));
    __qdf_trace_noop((((86 as i32)) as u32), ((b"%s\0".as_ptr()) as *const u8), (((&raw mut (hexdump_line))) as *mut u8));
}

// source line 148
unsafe extern "C" fn target_if_print_buf(mut pbuf: *mut u8, mut len: i32) {
    let mut i: i32 = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (len))) { break '__kf_loop_1; }
            __qdf_trace_noop((((86 as i32)) as u32), ((b"%02X \0".as_ptr()) as *const u8), (((*(pbuf).wrapping_offset((i) as isize))) as i32));
            if (({ let __a: i32 = i; let __b: i32 = (32 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) == ((31 as i32))) {
                __qdf_trace_noop((((86 as i32)) as u32), ((b"\n\0".as_ptr()) as *const u8));
            }
        }
    }
}

// source line 160
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_spectral_dump_fft(mut pfft: *mut u8, mut fftlen: i32) -> i32 {
    let mut i: i32 = (0 as i32);
    __qdf_trace_noop((((86 as i32)) as u32), ((b"SPECTRAL : FFT Length is 0x%x (%d)\0".as_ptr()) as *const u8), fftlen, fftlen);
    __qdf_trace_noop((((86 as i32)) as u32), ((b"fft_data # \0".as_ptr()) as *const u8));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (fftlen))) { break '__kf_loop_1; }
            __qdf_trace_noop((((86 as i32)) as u32), ((b"%d \0".as_ptr()) as *const u8), (((*(pfft).wrapping_offset((i) as isize))) as i32));
        }
    }
    __qdf_trace_noop((((86 as i32)) as u32), ((b"\n\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 177
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_spectral_fw_hang(mut spectral: *mut target_if_spectral) -> u32 {
    let mut param: crash_inject = core::mem::zeroed::<crash_inject>();
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut psoc_spectral: *mut target_if_psoc_spectral = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_if_psoc_spectral);
    if (!(!(spectral).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Spectral LMAC object is null\0".as_ptr()) as *const u8), ((b"target_if_spectral_fw_hang\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    pdev = (*(spectral)).pdev_obj;
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is null\0".as_ptr()) as *const u8), ((b"target_if_spectral_fw_hang\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_if_spectral_fw_hang\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    psoc_spectral = get_target_if_spectral_handle_from_psoc(psoc);
    if (!(!(psoc_spectral).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: spectral psoc object is null\0".as_ptr()) as *const u8), ((b"target_if_spectral_fw_hang\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    qdf_mem_set((((((&raw mut (param))) as *mut crash_inject)) as *mut core::ffi::c_void), (((8u64)) as u32), (0 as u32));
    (param).r#type = (((1 as i32)) as u32);
    return ((((*(psoc_spectral)).wmi_ops).wmi_spectral_crash_inject).unwrap_unchecked())(GET_WMI_HDL_FROM_PDEV((*(spectral)).pdev_obj), (((&raw mut (param))) as *mut crash_inject));
}

// source line 260
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_dbg_print_samp_param(mut p: *mut target_if_samp_msg_params) {
    __qdf_trace_noop((((86 as i32)) as u32), ((b"\nSAMP Packet : -------------------- START --------------------\0".as_ptr()) as *const u8));
    __qdf_trace_noop((((86 as i32)) as u32), ((b"Freq        = %d\0".as_ptr()) as *const u8), (((*(p)).freq) as i32));
    __qdf_trace_noop((((86 as i32)) as u32), ((b"RSSI        = %d\0".as_ptr()) as *const u8), (((*(p)).rssi) as i32));
    __qdf_trace_noop((((86 as i32)) as u32), ((b"Bin Count   = %d\0".as_ptr()) as *const u8), (*(p)).pwr_count);
    __qdf_trace_noop((((86 as i32)) as u32), ((b"Timestamp   = %d\0".as_ptr()) as *const u8), (*(p)).tstamp);
    __qdf_trace_noop((((86 as i32)) as u32), ((b"SAMP Packet : -------------------- END -----------------------\0".as_ptr()) as *const u8));
}

// source line 271
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_dbg_print_samp_msg(mut ss_msg: *mut spectral_samp_msg) {
    let mut i: i32 = (0 as i32);
    let mut p: *mut spectral_samp_data = (((&raw mut (*(ss_msg)).samp_data)) as *mut spectral_samp_data);
    let mut pc: *mut spectral_classifier_params = (((&raw mut (*(p)).classifier_params)) as *mut spectral_classifier_params);
    let mut pi: *mut interf_src_rsp = (((&raw mut (*(p)).interf_list)) as *mut interf_src_rsp);
    __qdf_trace_noop((((86 as i32)) as u32), ((b"----------------------------------------------------\0".as_ptr()) as *const u8));
    __qdf_trace_noop((((86 as i32)) as u32), ((b"Spectral Message\0".as_ptr()) as *const u8));
    __qdf_trace_noop((((86 as i32)) as u32), ((b"----------------------------------------------------\0".as_ptr()) as *const u8));
    __qdf_trace_noop((((86 as i32)) as u32), ((b"Signature   :   0x%x\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(ss_msg)).signature)) as *const u32));
    __qdf_trace_noop((((86 as i32)) as u32), ((b"Freq        :   %d\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (*(ss_msg)).freq)) as *const u16)) as i32));
    __qdf_trace_noop((((86 as i32)) as u32), ((b"Freq load   :   %d\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (*(ss_msg)).freq_loading)) as *const u16)) as i32));
    __qdf_trace_noop((((86 as i32)) as u32), ((b"Intfnc type :   %d\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(ss_msg)).int_type)) as *const u32));
    __qdf_trace_noop((((86 as i32)) as u32), ((b"----------------------------------------------------\0".as_ptr()) as *const u8));
    __qdf_trace_noop((((86 as i32)) as u32), ((b"Spectral Data info\0".as_ptr()) as *const u8));
    __qdf_trace_noop((((86 as i32)) as u32), ((b"----------------------------------------------------\0".as_ptr()) as *const u8));
    __qdf_trace_noop((((86 as i32)) as u32), ((b"data length     :   %d\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (*(p)).spectral_data_len)) as *const i16)) as i32));
    __qdf_trace_noop((((86 as i32)) as u32), ((b"rssi            :   %d\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (*(p)).spectral_rssi)) as *const i16)) as i32));
    __qdf_trace_noop((((86 as i32)) as u32), ((b"combined rssi   :   %d\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (*(p)).spectral_combined_rssi)) as *const i8)) as i32));
    __qdf_trace_noop((((86 as i32)) as u32), ((b"upper rssi      :   %d\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (*(p)).spectral_upper_rssi)) as *const i8)) as i32));
    __qdf_trace_noop((((86 as i32)) as u32), ((b"lower rssi      :   %d\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (*(p)).spectral_lower_rssi)) as *const i8)) as i32));
    __qdf_trace_noop((((86 as i32)) as u32), ((b"bw info         :   %d\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (*(p)).spectral_bwinfo)) as *const i16)) as i32));
    __qdf_trace_noop((((86 as i32)) as u32), ((b"timestamp       :   %d\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(p)).spectral_tstamp)) as *const i32));
    __qdf_trace_noop((((86 as i32)) as u32), ((b"max index       :   %d\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (*(p)).spectral_max_index)) as *const i16)) as i32));
    __qdf_trace_noop((((86 as i32)) as u32), ((b"max exp         :   %d\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (*(p)).spectral_max_exp)) as *const u8)) as i32));
    __qdf_trace_noop((((86 as i32)) as u32), ((b"max mag         :   %d\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (*(p)).spectral_max_mag)) as *const i16)) as i32));
    __qdf_trace_noop((((86 as i32)) as u32), ((b"last timstamp   :   %d\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(p)).spectral_last_tstamp)) as *const i32));
    __qdf_trace_noop((((86 as i32)) as u32), ((b"upper max idx   :   %d\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (*(p)).spectral_upper_max_index)) as *const i16)) as i32));
    __qdf_trace_noop((((86 as i32)) as u32), ((b"lower max idx   :   %d\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (*(p)).spectral_lower_max_index)) as *const i16)) as i32));
    __qdf_trace_noop((((86 as i32)) as u32), ((b"bin power count :   %d\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (*(p)).bin_pwr_count)) as *const u16)) as i32));
    __qdf_trace_noop((((86 as i32)) as u32), ((b"----------------------------------------------------\0".as_ptr()) as *const u8));
    __qdf_trace_noop((((86 as i32)) as u32), ((b"Classifier info\0".as_ptr()) as *const u8));
    __qdf_trace_noop((((86 as i32)) as u32), ((b"----------------------------------------------------\0".as_ptr()) as *const u8));
    __qdf_trace_noop((((86 as i32)) as u32), ((b"20/40 Mode      :   %d\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(pc)).spectral_20_40_mode)) as *const i32));
    __qdf_trace_noop((((86 as i32)) as u32), ((b"dc index        :   %d\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(pc)).spectral_dc_index)) as *const i32));
    __qdf_trace_noop((((86 as i32)) as u32), ((b"dc in MHz       :   %d\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(pc)).spectral_dc_in_mhz)) as *const i32));
    __qdf_trace_noop((((86 as i32)) as u32), ((b"upper channel   :   %d\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(pc)).upper_chan_in_mhz)) as *const i32));
    __qdf_trace_noop((((86 as i32)) as u32), ((b"lower channel   :   %d\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(pc)).lower_chan_in_mhz)) as *const i32));
    __qdf_trace_noop((((86 as i32)) as u32), ((b"----------------------------------------------------\0".as_ptr()) as *const u8));
    __qdf_trace_noop((((86 as i32)) as u32), ((b"Interference info\0".as_ptr()) as *const u8));
    __qdf_trace_noop((((86 as i32)) as u32), ((b"----------------------------------------------------\0".as_ptr()) as *const u8));
    __qdf_trace_noop((((86 as i32)) as u32), ((b"inter count     :   %d\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (*(pi)).count)) as *const u16)) as i32));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((core::ptr::read_unaligned(((&raw mut (*(pi)).count)) as *const u16)) as i32)))) { break '__kf_loop_1; }
            __qdf_trace_noop((((86 as i32)) as u32), ((b"inter type  :   %d\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (*(pi)).interf)) as *mut interf_rsp)).wrapping_offset((i) as isize))).interf_type)) as *const u8)) as i32));
            __qdf_trace_noop((((86 as i32)) as u32), ((b"min freq    :   %d\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (*(pi)).interf)) as *mut interf_rsp)).wrapping_offset((i) as isize))).interf_min_freq)) as *const u16)) as i32));
            __qdf_trace_noop((((86 as i32)) as u32), ((b"max freq    :   %d\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (*(pi)).interf)) as *mut interf_rsp)).wrapping_offset((i) as isize))).interf_max_freq)) as *const u16)) as i32));
        }
    }
}

// source line 328
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_get_offset_swar_sec80(mut channel_width: u32) -> u32 {
    let mut offset: u32 = (0 as u32);
    match ((channel_width) as i128) {
        0 => '__kf_sw_1: {
            offset = (((65 as i32)) as u32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            offset = (((62 as i32)) as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            offset = (((56 as i32)) as u32);
            break '__kf_sw_1;
        },
        3 | 4 => '__kf_sw_1: {
            offset = (((50 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            offset = (((56 as i32)) as u32);
            break '__kf_sw_1;
        },
    }
    return offset;
}

// source line 365
unsafe extern "C" fn target_if_dump_summary_report_gen2(mut ptlv: *mut spectral_phyerr_tlv_gen2, mut tlvlen: i32, mut is_160_format: bool) -> i32 {
    let mut agc_mb_gain: u32 = 0 as u32;
    let mut sscan_gidx: u32 = 0 as u32;
    let mut agc_total_gain: u32 = 0 as u32;
    let mut recent_rfsat: u32 = 0 as u32;
    let mut ob_flag: u32 = 0 as u32;
    let mut nb_mask: u32 = 0 as u32;
    let mut peak_mag: u32 = 0 as u32;
    let mut peak_inx: i16 = 0 as i16;
    let mut ss_summary_A: u32 = (0 as u32);
    let mut ss_summary_B: u32 = (0 as u32);
    let mut ss_summary_C: u32 = (0 as u32);
    let mut ss_summary_D: u32 = (0 as u32);
    let mut ss_summary_E: u32 = (0 as u32);
    let mut phdr: *mut spectral_phyerr_hdr_gen2 = (((((ptlv) as *mut u8)).wrapping_offset(((4u64)) as isize)) as *mut spectral_phyerr_hdr_gen2);
    __qdf_trace_noop((((86 as i32)) as u32), ((b"SPECTRAL : SPECTRAL SUMMARY REPORT\0".as_ptr()) as *const u8));
    if is_160_format {
        if ((tlvlen) != ((20 as i32))) {
            qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unexpected TLV length %d for Spectral Summary Report! Hexdump follows\0".as_ptr()) as *const u8), ((b"target_if_dump_summary_report_gen2\0".as_ptr()) as *const u8), tlvlen);
            target_if_print_buf(((ptlv) as *mut u8), ((tlvlen).wrapping_add((4 as i32))));
            return ((1 as i32)).wrapping_neg();
        }
        qdf_mem_copy((((((&raw mut (ss_summary_A))) as *mut u32)) as *mut core::ffi::c_void), ((((phdr) as *mut u8)) as *const core::ffi::c_void), (((4u64)) as u32));
        qdf_mem_copy((((((&raw mut (ss_summary_B))) as *mut u32)) as *mut core::ffi::c_void), (((((phdr) as *mut u8)).wrapping_offset(((4u64)) as isize)) as *const core::ffi::c_void), (((4u64)) as u32));
        qdf_mem_copy((((((&raw mut (ss_summary_C))) as *mut u32)) as *mut core::ffi::c_void), (((((phdr) as *mut u8)).wrapping_offset(((8 as u64)) as isize)) as *const core::ffi::c_void), (((4u64)) as u32));
        qdf_mem_copy((((((&raw mut (ss_summary_D))) as *mut u32)) as *mut core::ffi::c_void), (((((phdr) as *mut u8)).wrapping_offset(((12 as u64)) as isize)) as *const core::ffi::c_void), (((4u64)) as u32));
        qdf_mem_copy((((((&raw mut (ss_summary_E))) as *mut u32)) as *mut core::ffi::c_void), (((((phdr) as *mut u8)).wrapping_offset(((16 as u64)) as isize)) as *const core::ffi::c_void), (((4u64)) as u32));
        recent_rfsat = ((((ss_summary_A) >> (((8 as i32)) as u32))) & ((((1 as i32)) as u32)));
        sscan_gidx = ((ss_summary_A) & ((((255 as i32)) as u32)));
        __qdf_trace_noop((((86 as i32)) as u32), ((b"sscan_gidx=%d, is_recent_rfsat=%d\0".as_ptr()) as *const u8), sscan_gidx, recent_rfsat);
        agc_mb_gain = ((((ss_summary_B) >> (((10 as i32)) as u32))) & ((((127 as i32)) as u32)));
        agc_total_gain = ((ss_summary_B) & ((((1023 as i32)) as u32)));
        nb_mask = ((((ss_summary_C) >> (((22 as i32)) as u32))) & ((((255 as i32)) as u32)));
        ob_flag = ((((ss_summary_B) >> (((17 as i32)) as u32))) & ((((1 as i32)) as u32)));
        peak_inx = ((((ss_summary_C) & ((((4095 as i32)) as u32)))) as i16);
        if ((((peak_inx) as i32)) > ((2047 as i32))) {
            peak_inx = ((((((peak_inx) as i32)).wrapping_sub((4096 as i32)))) as i16);
        }
        peak_mag = ((((ss_summary_C) >> (((12 as i32)) as u32))) & ((((1023 as i32)) as u32)));
        __qdf_trace_noop((((86 as i32)) as u32), ((b"agc_total_gain_segid0 = 0x%.2x, agc_mb_gain_segid0=%d\0".as_ptr()) as *const u8), agc_total_gain, agc_mb_gain);
        __qdf_trace_noop((((86 as i32)) as u32), ((b"nb_mask_segid0 = 0x%.2x, ob_flag_segid0=%d, peak_index_segid0=%d, peak_mag_segid0=%d\0".as_ptr()) as *const u8), nb_mask, ob_flag, ((peak_inx) as i32), peak_mag);
        agc_mb_gain = ((((ss_summary_D) >> (((10 as i32)) as u32))) & ((((127 as i32)) as u32)));
        agc_total_gain = ((ss_summary_D) & ((((1023 as i32)) as u32)));
        nb_mask = ((((ss_summary_E) >> (((22 as i32)) as u32))) & ((((255 as i32)) as u32)));
        ob_flag = ((((ss_summary_D) >> (((17 as i32)) as u32))) & ((((1 as i32)) as u32)));
        peak_inx = ((((ss_summary_E) & ((((4095 as i32)) as u32)))) as i16);
        if ((((peak_inx) as i32)) > ((2047 as i32))) {
            peak_inx = ((((((peak_inx) as i32)).wrapping_sub((4096 as i32)))) as i16);
        }
        peak_mag = ((((ss_summary_E) >> (((12 as i32)) as u32))) & ((((1023 as i32)) as u32)));
        __qdf_trace_noop((((86 as i32)) as u32), ((b"agc_total_gain_segid1 = 0x%.2x, agc_mb_gain_segid1=%d\0".as_ptr()) as *const u8), agc_total_gain, agc_mb_gain);
        __qdf_trace_noop((((86 as i32)) as u32), ((b"nb_mask_segid1 = 0x%.2x, ob_flag_segid1=%d, peak_index_segid1=%d, peak_mag_segid1=%d\0".as_ptr()) as *const u8), nb_mask, ob_flag, ((peak_inx) as i32), peak_mag);
    } else {
        if ((tlvlen) != ((8 as i32))) {
            qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unexpected TLV length %d for Spectral Summary Report! Hexdump follows\0".as_ptr()) as *const u8), ((b"target_if_dump_summary_report_gen2\0".as_ptr()) as *const u8), tlvlen);
            target_if_print_buf(((ptlv) as *mut u8), ((tlvlen).wrapping_add((4 as i32))));
            return ((1 as i32)).wrapping_neg();
        }
        qdf_mem_copy((((((&raw mut (ss_summary_A))) as *mut u32)) as *mut core::ffi::c_void), ((((phdr) as *mut u8)) as *const core::ffi::c_void), (((4u64)) as u32));
        qdf_mem_copy((((((&raw mut (ss_summary_B))) as *mut u32)) as *mut core::ffi::c_void), (((((phdr) as *mut u8)).wrapping_offset(((4u64)) as isize)) as *const core::ffi::c_void), (((4u64)) as u32));
        nb_mask = ((((ss_summary_B) >> (((22 as i32)) as u32))) & ((((255 as i32)) as u32)));
        ob_flag = ((((ss_summary_B) >> (((30 as i32)) as u32))) & ((((1 as i32)) as u32)));
        peak_inx = ((((ss_summary_B) & ((((4095 as i32)) as u32)))) as i16);
        if ((((peak_inx) as i32)) > ((2047 as i32))) {
            peak_inx = ((((((peak_inx) as i32)).wrapping_sub((4096 as i32)))) as i16);
        }
        peak_mag = ((((ss_summary_B) >> (((12 as i32)) as u32))) & ((((1023 as i32)) as u32)));
        agc_mb_gain = ((((ss_summary_A) >> (((24 as i32)) as u32))) & ((((127 as i32)) as u32)));
        agc_total_gain = ((ss_summary_A) & ((((1023 as i32)) as u32)));
        sscan_gidx = ((((ss_summary_A) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)));
        recent_rfsat = ((((ss_summary_B) >> (((31 as i32)) as u32))) & ((((1 as i32)) as u32)));
        __qdf_trace_noop((((86 as i32)) as u32), ((b"nb_mask = 0x%.2x, ob_flag=%d, peak_index=%d, peak_mag=%d, agc_mb_gain=%d, agc_total_gain=%d, sscan_gidx=%d, recent_rfsat=%d\0".as_ptr()) as *const u8), nb_mask, ob_flag, ((peak_inx) as i32), peak_mag, agc_mb_gain, agc_total_gain, sscan_gidx, recent_rfsat);
    }
    return (0 as i32);
}

// source line 508
unsafe extern "C" fn target_if_process_sfft_report_gen2(mut ptlv: *mut spectral_phyerr_tlv_gen2, mut tlvlen: i32, mut p_fft_info: *mut spectral_search_fft_info_gen2) -> i32 {
    let mut relpwr_db: u32 = 0 as u32;
    let mut num_str_bins_ib: u32 = 0 as u32;
    let mut base_pwr: u32 = 0 as u32;
    let mut total_gain_info: u32 = 0 as u32;
    let mut fft_chn_idx: u32 = 0 as u32;
    let mut peak_inx: i16 = 0 as i16;
    let mut avgpwr_db: u32 = 0 as u32;
    let mut peak_mag: u32 = 0 as u32;
    let mut fft_summary_A: u32 = (0 as u32);
    let mut fft_summary_B: u32 = (0 as u32);
    let mut tmp: *mut u8 = ((ptlv) as *mut u8);
    let mut phdr: *mut spectral_phyerr_hdr_gen2 = (((tmp).wrapping_offset(((4u64)) as isize)) as *mut spectral_phyerr_hdr_gen2);
    if ((tlvlen) < ((8 as i32))) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unexpected TLV length %d for Spectral Summary Report! Hexdump follows\0".as_ptr()) as *const u8), ((b"target_if_process_sfft_report_gen2\0".as_ptr()) as *const u8), tlvlen);
        target_if_print_buf(((ptlv) as *mut u8), ((tlvlen).wrapping_add((4 as i32))));
        return ((1 as i32)).wrapping_neg();
    }
    qdf_mem_copy((((((&raw mut (fft_summary_A))) as *mut u32)) as *mut core::ffi::c_void), ((((phdr) as *mut u8)) as *const core::ffi::c_void), (((4u64)) as u32));
    qdf_mem_copy((((((&raw mut (fft_summary_B))) as *mut u32)) as *mut core::ffi::c_void), (((((phdr) as *mut u8)).wrapping_offset(((4u64)) as isize)) as *const core::ffi::c_void), (((4u64)) as u32));
    relpwr_db = ((((fft_summary_B) >> (((26 as i32)) as u32))) & ((((63 as i32)) as u32)));
    num_str_bins_ib = ((fft_summary_B) & ((((255 as i32)) as u32)));
    base_pwr = ((((fft_summary_A) >> (((14 as i32)) as u32))) & ((((511 as i32)) as u32)));
    total_gain_info = ((((fft_summary_A) >> (((23 as i32)) as u32))) & ((((511 as i32)) as u32)));
    fft_chn_idx = ((((fft_summary_A) >> (((12 as i32)) as u32))) & ((((3 as i32)) as u32)));
    peak_inx = ((((fft_summary_A) & ((((4095 as i32)) as u32)))) as i16);
    if ((((peak_inx) as i32)) > ((2047 as i32))) {
        peak_inx = ((((((peak_inx) as i32)).wrapping_sub((4096 as i32)))) as i16);
    }
    avgpwr_db = ((((fft_summary_B) >> (((18 as i32)) as u32))) & ((((255 as i32)) as u32)));
    peak_mag = ((((fft_summary_B) >> (((8 as i32)) as u32))) & ((((1023 as i32)) as u32)));
    if !(p_fft_info).is_null() {
        (*(p_fft_info)).relpwr_db = relpwr_db;
        (*(p_fft_info)).num_str_bins_ib = num_str_bins_ib;
        (*(p_fft_info)).base_pwr = base_pwr;
        (*(p_fft_info)).total_gain_info = total_gain_info;
        (*(p_fft_info)).fft_chn_idx = fft_chn_idx;
        (*(p_fft_info)).peak_inx = peak_inx;
        (*(p_fft_info)).avgpwr_db = avgpwr_db;
        (*(p_fft_info)).peak_mag = peak_mag;
    }
    return (0 as i32);
}

// source line 592
unsafe extern "C" fn target_if_dump_adc_report_gen2(mut ptlv: *mut spectral_phyerr_tlv_gen2, mut tlvlen: i32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut pdata: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut data: u32 = 0 as u32;
    let mut samp_fmt: u32 = 0 as u32;
    let mut chn_idx: u32 = 0 as u32;
    let mut recent_rfsat: u32 = 0 as u32;
    let mut agc_mb_gain: u32 = 0 as u32;
    let mut agc_total_gain: u32 = 0 as u32;
    let mut adc_summary: u32 = (0 as u32);
    let mut ptmp: *mut u8 = ((ptlv) as *mut u8);
    __qdf_trace_noop((((86 as i32)) as u32), ((b"SPECTRAL : ADC REPORT\0".as_ptr()) as *const u8));
    if ((tlvlen) < ((4 as i32))) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unexpected TLV length %d for ADC Report! Hexdump follows\0".as_ptr()) as *const u8), ((b"target_if_dump_adc_report_gen2\0".as_ptr()) as *const u8), tlvlen);
        target_if_print_buf(((ptlv) as *mut u8), ((tlvlen).wrapping_add((4 as i32))));
        return ((1 as i32)).wrapping_neg();
    }
    qdf_mem_copy((((((&raw mut (adc_summary))) as *mut u32)) as *mut core::ffi::c_void), (((((ptlv).wrapping_offset(((4 as i32)) as isize)) as *mut u8)) as *const core::ffi::c_void), (((4u64)) as u32));
    samp_fmt = ((((adc_summary) >> (((28 as i32)) as u32))) & ((((1 as i32)) as u32)));
    chn_idx = ((((adc_summary) >> (((24 as i32)) as u32))) & ((((3 as i32)) as u32)));
    recent_rfsat = ((((adc_summary) >> (((23 as i32)) as u32))) & ((((1 as i32)) as u32)));
    agc_mb_gain = ((((adc_summary) >> (((16 as i32)) as u32))) & ((((127 as i32)) as u32)));
    agc_total_gain = ((adc_summary) & ((((1023 as i32)) as u32)));
    __qdf_trace_noop((((86 as i32)) as u32), ((b"samp_fmt= %u, chn_idx= %u, recent_rfsat= %u, agc_mb_gain=%u agc_total_gain=%u\0".as_ptr()) as *const u8), samp_fmt, chn_idx, recent_rfsat, agc_mb_gain, agc_total_gain);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ({ let __a: i32 = tlvlen; let __b: i32 = (4 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }))) { break '__kf_loop_1; }
            pdata = ((((ptmp).wrapping_offset(((4 as i32)) as isize)).wrapping_offset((((i).wrapping_mul((4 as i32)))) as isize)) as *mut u32);
            data = (*(pdata));
            {
                let mut i1: u8 = 0 as u8;
                let mut q1: u8 = 0 as u8;
                let mut i2: u8 = 0 as u8;
                let mut q2: u8 = 0 as u8;
                let mut si1: i8 = 0 as i8;
                let mut sq1: i8 = 0 as i8;
                let mut si2: i8 = 0 as i8;
                let mut sq2: i8 = 0 as i8;
                i1 = ((((data) & ((((255 as i32)) as u32)))) as u8);
                q1 = ((((((data) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                i2 = ((((((data) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                q2 = ((((((data) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                if ((((i1) as i32)) > ((127 as i32))) {
                    si1 = ((((((i1) as i32)).wrapping_sub((256 as i32)))) as i8);
                } else {
                    si1 = ((i1) as i8);
                }
                if ((((q1) as i32)) > ((127 as i32))) {
                    sq1 = ((((((q1) as i32)).wrapping_sub((256 as i32)))) as i8);
                } else {
                    sq1 = ((q1) as i8);
                }
                if ((((i2) as i32)) > ((127 as i32))) {
                    si2 = ((((((i2) as i32)).wrapping_sub((256 as i32)))) as i8);
                } else {
                    si2 = ((i2) as i8);
                }
                if ((((q2) as i32)) > ((127 as i32))) {
                    sq2 = ((((((q2) as i32)).wrapping_sub((256 as i32)))) as i8);
                } else {
                    sq2 = ((q2) as i8);
                }
                __qdf_trace_noop((((86 as i32)) as u32), ((b"SPECTRAL ADC : Interpreting capture format 1\0".as_ptr()) as *const u8));
                __qdf_trace_noop((((86 as i32)) as u32), ((b"adc_data_format_1 # %d %d %d\0".as_ptr()) as *const u8), (((2 as i32)).wrapping_mul(i)), ((si1) as i32), ((sq1) as i32));
                __qdf_trace_noop((((86 as i32)) as u32), ((b"adc_data_format_1 # %d %d %d\0".as_ptr()) as *const u8), (((((2 as i32)).wrapping_mul(i))).wrapping_add((1 as i32))), ((si2) as i32), ((sq2) as i32));
            }
            {
                let mut i1: u16 = 0 as u16;
                let mut q1: u16 = 0 as u16;
                let mut si1: i16 = 0 as i16;
                let mut sq1: i16 = 0 as i16;
                i1 = ((((data) & ((((65535 as i32)) as u32)))) as u16);
                q1 = ((((((data) >> (((16 as i32)) as u32))) & ((((65535 as i32)) as u32)))) as u16);
                if ((((i1) as i32)) > ((32767 as i32))) {
                    si1 = ((((((i1) as i32)).wrapping_sub((65536 as i32)))) as i16);
                } else {
                    si1 = ((i1) as i16);
                }
                if ((((q1) as i32)) > ((32767 as i32))) {
                    sq1 = ((((((q1) as i32)).wrapping_sub((65536 as i32)))) as i16);
                } else {
                    sq1 = ((q1) as i16);
                }
                __qdf_trace_noop((((86 as i32)) as u32), ((b"SPECTRAL ADC : Interpreting capture format 0\0".as_ptr()) as *const u8));
                __qdf_trace_noop((((86 as i32)) as u32), ((b"adc_data_format_2 # %d %d %d\0".as_ptr()) as *const u8), i, ((si1) as i32), ((sq1) as i32));
            }
        }
    }
    __qdf_trace_noop((((86 as i32)) as u32), ((b"\n\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 722
unsafe extern "C" fn target_if_dump_sfft_report_gen2(mut ptlv: *mut spectral_phyerr_tlv_gen2, mut tlvlen: i32, mut is_160_format: bool) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut fft_mag: u32 = 0 as u32;
    let mut relpwr_db: u32 = 0 as u32;
    let mut num_str_bins_ib: u32 = 0 as u32;
    let mut base_pwr: u32 = 0 as u32;
    let mut total_gain_info: u32 = 0 as u32;
    let mut fft_chn_idx: u32 = 0 as u32;
    let mut peak_inx: i16 = 0 as i16;
    let mut avgpwr_db: u32 = 0 as u32;
    let mut peak_mag: u32 = 0 as u32;
    let mut segid: u8 = 0 as u8;
    let mut fft_summary_A: u32 = (0 as u32);
    let mut fft_summary_B: u32 = (0 as u32);
    let mut fft_summary_C: u32 = (0 as u32);
    let mut tmp: *mut u8 = ((ptlv) as *mut u8);
    let mut phdr: *mut spectral_phyerr_hdr_gen2 = (((tmp).wrapping_offset(((4u64)) as isize)) as *mut spectral_phyerr_hdr_gen2);
    let mut segid_skiplen: u32 = (0 as u32);
    if is_160_format {
        segid_skiplen = (((4u64)) as u32);
    }
    __qdf_trace_noop((((86 as i32)) as u32), ((b"SPECTRAL : SEARCH FFT REPORT\0".as_ptr()) as *const u8));
    if ((((tlvlen) as u32)) < ((((((8 as i32)) as u32)).wrapping_add(segid_skiplen)))) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unexpected TLV length %d for Spectral Summary Report! Hexdump follows\0".as_ptr()) as *const u8), ((b"target_if_dump_sfft_report_gen2\0".as_ptr()) as *const u8), tlvlen);
        target_if_print_buf(((ptlv) as *mut u8), ((tlvlen).wrapping_add((4 as i32))));
        return ((1 as i32)).wrapping_neg();
    }
    qdf_mem_copy((((((&raw mut (fft_summary_A))) as *mut u32)) as *mut core::ffi::c_void), ((((phdr) as *mut u8)) as *const core::ffi::c_void), (((4u64)) as u32));
    qdf_mem_copy((((((&raw mut (fft_summary_B))) as *mut u32)) as *mut core::ffi::c_void), (((((phdr) as *mut u8)).wrapping_offset(((4u64)) as isize)) as *const core::ffi::c_void), (((4u64)) as u32));
    if is_160_format {
        qdf_mem_copy((((((&raw mut (fft_summary_C))) as *mut u32)) as *mut core::ffi::c_void), (((((phdr) as *mut u8)).wrapping_offset(((8 as u64)) as isize)) as *const core::ffi::c_void), (((4u64)) as u32));
    }
    relpwr_db = ((((fft_summary_B) >> (((26 as i32)) as u32))) & ((((63 as i32)) as u32)));
    num_str_bins_ib = ((fft_summary_B) & ((((255 as i32)) as u32)));
    base_pwr = ((((fft_summary_A) >> (((14 as i32)) as u32))) & ((((511 as i32)) as u32)));
    total_gain_info = ((((fft_summary_A) >> (((23 as i32)) as u32))) & ((((511 as i32)) as u32)));
    fft_chn_idx = ((((fft_summary_A) >> (((12 as i32)) as u32))) & ((((3 as i32)) as u32)));
    peak_inx = ((((fft_summary_A) & ((((4095 as i32)) as u32)))) as i16);
    if ((((peak_inx) as i32)) > ((2047 as i32))) {
        peak_inx = ((((((peak_inx) as i32)).wrapping_sub((4096 as i32)))) as i16);
    }
    avgpwr_db = ((((fft_summary_B) >> (((18 as i32)) as u32))) & ((((255 as i32)) as u32)));
    peak_mag = ((((fft_summary_B) >> (((8 as i32)) as u32))) & ((((1023 as i32)) as u32)));
    __qdf_trace_noop((((86 as i32)) as u32), ((b"Header A = 0x%x Header B = 0x%x\0".as_ptr()) as *const u8), (*(phdr)).hdr_a, (*(phdr)).hdr_b);
    __qdf_trace_noop((((86 as i32)) as u32), ((b"Base Power= 0x%x, Total Gain= %d, relpwr_db=%d, num_str_bins_ib=%d fft_chn_idx=%d peak_inx=%d avgpwr_db=%d peak_mag=%d\0".as_ptr()) as *const u8), base_pwr, total_gain_info, relpwr_db, num_str_bins_ib, fft_chn_idx, ((peak_inx) as i32), avgpwr_db, peak_mag);
    if is_160_format {
        segid = ((((fft_summary_C) & ((((1 as i32)) as u32)))) as u8);
        __qdf_trace_noop((((86 as i32)) as u32), ((b"Segment ID: %hhu\0".as_ptr()) as *const u8), ((segid) as i32));
    }
    __qdf_trace_noop((((86 as i32)) as u32), ((b"FFT bins:\0".as_ptr()) as *const u8));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (((((((tlvlen).wrapping_sub((8 as i32)))) as u32)).wrapping_sub(segid_skiplen))))) { break '__kf_loop_1; }
            fft_mag = (((*(((ptlv) as *mut u8)).wrapping_offset(((((((((12 as i32)) as u32)).wrapping_add(segid_skiplen))).wrapping_add(((i) as u32)))) as isize))) as u32);
            __qdf_trace_noop((((86 as i32)) as u32), ((b"%d %d, \0".as_ptr()) as *const u8), i, fft_mag);
        }
    }
    __qdf_trace_noop((((86 as i32)) as u32), ((b"\n\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 833
unsafe extern "C" fn target_if_spectral_log_SAMP_param(mut params: *mut target_if_samp_msg_params) {
}

// source line 1744
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_process_phyerr_gen2(mut spectral: *mut target_if_spectral, mut data: *mut u8, mut datalen: u32, mut p_rfqual: *mut target_if_spectral_rfqual_info, mut p_chaninfo: *mut target_if_spectral_chan_info, mut tsf64: u64, mut acs_stats: *mut target_if_spectral_acs_stats) -> i32 {
    let mut params: target_if_samp_msg_params = core::mem::zeroed::<target_if_samp_msg_params>();
    let mut search_fft_info: spectral_search_fft_info_gen2 = core::mem::zeroed::<spectral_search_fft_info_gen2>();
    let mut p_sfft: *mut spectral_search_fft_info_gen2 = (((&raw mut (search_fft_info))) as *mut spectral_search_fft_info_gen2);
    let mut search_fft_info_sec80: spectral_search_fft_info_gen2 = core::mem::zeroed::<spectral_search_fft_info_gen2>();
    let mut p_sfft_sec80: *mut spectral_search_fft_info_gen2 = (((&raw mut (search_fft_info_sec80))) as *mut spectral_search_fft_info_gen2);
    let mut segid_skiplen: u32 = (0 as u32);
    let mut rssi_up: i8 = (0 as i8);
    let mut rssi_low: i8 = (0 as i8);
    let mut chn_idx_highest_enabled: i8 = (0 as i8);
    let mut chn_idx_lowest_enabled: i8 = (0 as i8);
    let mut control_rssi: u8 = (0 as u8);
    let mut extension_rssi: u8 = (0 as u8);
    let mut combined_rssi: u8 = (0 as u8);
    let mut tstamp: u32 = (0 as u32);
    let mut p_sops: *mut target_if_spectral_ops = (((&raw mut (*(spectral)).spectral_ops)) as *mut target_if_spectral_ops);
    let mut ptlv: *mut spectral_phyerr_tlv_gen2 = ((data) as *mut spectral_phyerr_tlv_gen2);
    let mut ptlv_sec80: *mut spectral_phyerr_tlv_gen2 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spectral_phyerr_tlv_gen2);
    let mut pfft: *mut spectral_phyerr_fft_gen2 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spectral_phyerr_fft_gen2);
    let mut pfft_sec80: *mut spectral_phyerr_fft_gen2 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spectral_phyerr_fft_gen2);
    let mut segid: u8 = (0 as u8);
    let mut segid_sec80: u8 = (0 as u8);
    let mut ch_width: u32 = (*((((&raw mut (*(spectral)).ch_width)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    if (*(spectral)).is_160_format {
        segid_skiplen = (((4u64)) as u32);
    }
    pfft = (((((data).wrapping_offset(((4u64)) as isize)).wrapping_offset(((8u64)) as isize)).wrapping_offset((segid_skiplen) as isize)) as *mut spectral_phyerr_fft_gen2);
    if (((spectral_debug_level) & ((1024 as i32)))) != 0 {
        target_if_spectral_dump_phyerr_data_gen2(data, datalen, (*(spectral)).is_160_format);
    }
    if (((spectral_debug_level) & ((4096 as i32)))) != 0 {
        target_if_spectral_dump_phyerr_data_gen2(data, datalen, (*(spectral)).is_160_format);
        spectral_debug_level = (256 as i32);
    }
    if ((((core::ptr::read_unaligned(((&raw mut (*(ptlv)).signature)) as *const u8)) as i32)) != ((187 as i32))) {
        { let __lp = ((&raw mut ((*(spectral)).diag_stats).spectral_mismatch)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return ((1 as i32)).wrapping_neg();
    }
    qdf_mem_zero((((((&raw mut (params))) as *mut target_if_samp_msg_params)) as *mut core::ffi::c_void), (((224u64)) as u32));
    (params).smode = (0 as u32);
    if ((((core::ptr::read_unaligned(((&raw mut (*(ptlv)).tag)) as *const u8)) as i32)) == ((251 as i32))) {
        if (*(spectral)).is_160_format {
            segid = (((*(((((((ptlv) as *mut u8)).wrapping_offset(((4u64)) as isize)).wrapping_offset(((8u64)) as isize)) as *mut u32)))) as u8);
            if ((((segid) as i32)) != ((0 as i32))) {
                let mut p_diag_stats: *mut spectral_diag_stats = (((&raw mut (*(spectral)).diag_stats)) as *mut spectral_diag_stats);
                { let __lp = ((&raw mut (*(p_diag_stats)).spectral_vhtseg1id_mismatch)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                return ((1 as i32)).wrapping_neg();
            }
        }
        target_if_process_sfft_report_gen2(ptlv, ((core::ptr::read_unaligned(((&raw mut (*(ptlv)).length)) as *const u16)) as i32), (((&raw mut (search_fft_info))) as *mut spectral_search_fft_info_gen2));
        tstamp = (((((((*(p_sops)).get_tsf64).unwrap_unchecked())(((spectral) as *mut core::ffi::c_void))) & ((((4294967295 as u32)) as u64)))) as u32);
        combined_rssi = (((*(p_rfqual)).rssi_comb) as u8);
        if ((*(spectral)).upper_is_control) != 0 {
            rssi_up = ((control_rssi) as i8);
        } else {
            rssi_up = ((extension_rssi) as i8);
        }
        if ((*(spectral)).lower_is_control) != 0 {
            rssi_low = ((control_rssi) as i8);
        } else {
            rssi_low = ((extension_rssi) as i8);
        }
        (params).rssi = (*(p_rfqual)).rssi_comb;
        (params).lower_rssi = rssi_low;
        (params).upper_rssi = rssi_up;
        if (target_if_spectral::__bf_get_sc_spectral_noise_pwr_cal(((spectral) as *const target_if_spectral))) != 0 {
            (*((((&raw mut (params).chain_ctl_rssi)) as *mut i8)).wrapping_offset(((0 as i32)) as isize)) = ((*((((&raw mut (*(p_rfqual)).pc_rssi_info)) as *mut target_if_spectral_perchain_rssi_info)).wrapping_offset(((0 as i32)) as isize))).rssi_pri20;
            (*((((&raw mut (params).chain_ctl_rssi)) as *mut i8)).wrapping_offset(((1 as i32)) as isize)) = ((*((((&raw mut (*(p_rfqual)).pc_rssi_info)) as *mut target_if_spectral_perchain_rssi_info)).wrapping_offset(((1 as i32)) as isize))).rssi_pri20;
            (*((((&raw mut (params).chain_ctl_rssi)) as *mut i8)).wrapping_offset(((2 as i32)) as isize)) = ((*((((&raw mut (*(p_rfqual)).pc_rssi_info)) as *mut target_if_spectral_perchain_rssi_info)).wrapping_offset(((2 as i32)) as isize))).rssi_pri20;
            (*((((&raw mut (params).chain_ext_rssi)) as *mut i8)).wrapping_offset(((0 as i32)) as isize)) = ((*((((&raw mut (*(p_rfqual)).pc_rssi_info)) as *mut target_if_spectral_perchain_rssi_info)).wrapping_offset(((0 as i32)) as isize))).rssi_sec20;
            (*((((&raw mut (params).chain_ext_rssi)) as *mut i8)).wrapping_offset(((1 as i32)) as isize)) = ((*((((&raw mut (*(p_rfqual)).pc_rssi_info)) as *mut target_if_spectral_perchain_rssi_info)).wrapping_offset(((1 as i32)) as isize))).rssi_sec20;
            (*((((&raw mut (params).chain_ext_rssi)) as *mut i8)).wrapping_offset(((2 as i32)) as isize)) = ((*((((&raw mut (*(p_rfqual)).pc_rssi_info)) as *mut target_if_spectral_perchain_rssi_info)).wrapping_offset(((2 as i32)) as isize))).rssi_sec20;
        }
        chn_idx_highest_enabled = (((if (((((((*((((&raw mut (*(spectral)).params)) as *mut spectral_config)).wrapping_offset(((params).smode) as isize))).ss_chn_mask) as i32)) & ((8 as i32)))) != 0 { (3 as i32) } else { (if (((((((*((((&raw mut (*(spectral)).params)) as *mut spectral_config)).wrapping_offset(((params).smode) as isize))).ss_chn_mask) as i32)) & ((4 as i32)))) != 0 { (2 as i32) } else { (if (((((((*((((&raw mut (*(spectral)).params)) as *mut spectral_config)).wrapping_offset(((params).smode) as isize))).ss_chn_mask) as i32)) & ((2 as i32)))) != 0 { (1 as i32) } else { (0 as i32) }) }) })) as i8);
        chn_idx_lowest_enabled = (((if (((((((*((((&raw mut (*(spectral)).params)) as *mut spectral_config)).wrapping_offset(((params).smode) as isize))).ss_chn_mask) as i32)) & ((1 as i32)))) != 0 { (0 as i32) } else { (if (((((((*((((&raw mut (*(spectral)).params)) as *mut spectral_config)).wrapping_offset(((params).smode) as isize))).ss_chn_mask) as i32)) & ((2 as i32)))) != 0 { (1 as i32) } else { (if (((((((*((((&raw mut (*(spectral)).params)) as *mut spectral_config)).wrapping_offset(((params).smode) as isize))).ss_chn_mask) as i32)) & ((4 as i32)))) != 0 { (2 as i32) } else { (3 as i32) }) }) })) as i8);
        control_rssi = ((((*((((&raw mut (*(p_rfqual)).pc_rssi_info)) as *mut target_if_spectral_perchain_rssi_info)).wrapping_offset((chn_idx_highest_enabled) as isize))).rssi_pri20) as u8);
        extension_rssi = ((((*((((&raw mut (*(p_rfqual)).pc_rssi_info)) as *mut target_if_spectral_perchain_rssi_info)).wrapping_offset((chn_idx_highest_enabled) as isize))).rssi_sec20) as u8);
        (params).bwinfo = (0 as u16);
        (params).tstamp = (0 as u32);
        (params).max_mag = (((*(p_sfft)).peak_mag) as u16);
        (params).max_index = (((*(p_sfft)).peak_inx) as u16);
        (params).max_exp = (0 as u8);
        (params).peak = (0 as i32);
        (params).bin_pwr_data = ((pfft) as *mut u8);
        (params).freq = (((((*(p_sops)).get_current_channel).unwrap_unchecked())(((spectral) as *mut core::ffi::c_void), (params).smode)) as u16);
        (params).freq_loading = (0 as u16);
        core::ptr::write_unaligned(((&raw mut ((params).interf_list).count)) as *mut u16, (0 as u16));
        (params).max_lower_index = (0 as u16);
        (params).max_upper_index = (0 as u16);
        (params).nb_lower = (0 as i8);
        (params).nb_upper = (0 as i8);
        (params).noise_floor = (*((((&raw mut (*(p_rfqual)).noise_floor)) as *mut i16)).wrapping_offset((chn_idx_highest_enabled) as isize));
        (params).datalen = core::ptr::read_unaligned(((&raw mut (*(ptlv)).length)) as *const u16);
        (params).pwr_count = ((((((((core::ptr::read_unaligned(((&raw mut (*(ptlv)).length)) as *const u16)) as u64)).wrapping_sub((8u64)))).wrapping_sub(((segid_skiplen) as u64)))) as i32);
        (params).tstamp = ((((tsf64) & ((((4294967295 as u32)) as u64)))) as u32);
        (*(acs_stats)).ctrl_nf = (((params).noise_floor) as i8);
        (*(acs_stats)).ext_nf = (((params).noise_floor) as i8);
        (*(acs_stats)).nfc_ctl_rssi = ((control_rssi) as i8);
        (*(acs_stats)).nfc_ext_rssi = ((extension_rssi) as i8);
        if ((((((*(spectral)).is_160_format) as i32)) != 0) && ((((is_ch_width_160_or_80p80(ch_width)) as i32)) != 0)) {
            if ((((datalen) as u64)) < ((((((2 as i32)) as u64)).wrapping_mul((((4u64)).wrapping_add(((core::ptr::read_unaligned(((&raw mut (*(ptlv)).length)) as *const u16)) as u64))))))) {
                let mut p_diag_stats: *mut spectral_diag_stats = (((&raw mut (*(spectral)).diag_stats)) as *mut spectral_diag_stats);
                { let __lp = ((&raw mut (*(p_diag_stats)).spectral_sec80_sfft_insufflen)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                return ((1 as i32)).wrapping_neg();
            }
            ptlv_sec80 = ((((data).wrapping_offset(((4u64)) as isize)).wrapping_offset((((core::ptr::read_unaligned(((&raw mut (*(ptlv)).length)) as *const u16)) as i32)) as isize)) as *mut spectral_phyerr_tlv_gen2);
            if ((((core::ptr::read_unaligned(((&raw mut (*(ptlv_sec80)).signature)) as *const u8)) as i32)) != ((187 as i32))) {
                { let __lp = ((&raw mut ((*(spectral)).diag_stats).spectral_mismatch)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                return ((1 as i32)).wrapping_neg();
            }
            if ((((core::ptr::read_unaligned(((&raw mut (*(ptlv_sec80)).tag)) as *const u8)) as i32)) != ((251 as i32))) {
                { let __lp = ((&raw mut ((*(spectral)).diag_stats).spectral_no_sec80_sfft)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                return ((1 as i32)).wrapping_neg();
            }
            segid_sec80 = (((*(((((((ptlv_sec80) as *mut u8)).wrapping_offset(((4u64)) as isize)).wrapping_offset(((8u64)) as isize)) as *mut u32)))) as u8);
            if ((((segid_sec80) as i32)) != ((1 as i32))) {
                let mut p_diag_stats: *mut spectral_diag_stats = (((&raw mut (*(spectral)).diag_stats)) as *mut spectral_diag_stats);
                { let __lp = ((&raw mut (*(p_diag_stats)).spectral_vhtseg2id_mismatch)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                return ((1 as i32)).wrapping_neg();
            }
            (params).vhtop_ch_freq_seg1 = (*(p_chaninfo)).center_freq1;
            (params).vhtop_ch_freq_seg2 = (*(p_chaninfo)).center_freq2;
            target_if_process_sfft_report_gen2(ptlv_sec80, ((core::ptr::read_unaligned(((&raw mut (*(ptlv_sec80)).length)) as *const u16)) as i32), (((&raw mut (search_fft_info_sec80))) as *mut spectral_search_fft_info_gen2));
            pfft_sec80 = (((((((ptlv_sec80) as *mut u8)).wrapping_offset(((4u64)) as isize)).wrapping_offset(((8u64)) as isize)).wrapping_offset((segid_skiplen) as isize)) as *mut spectral_phyerr_fft_gen2);
            (params).rssi_sec80 = (*(p_rfqual)).rssi_comb;
            if (*(spectral)).is_sec80_rssi_war_required {
                (params).rssi_sec80 = target_if_get_combrssi_sec80_seg_gen2(spectral, (((&raw mut (search_fft_info_sec80))) as *mut spectral_search_fft_info_gen2));
            }
            (params).noise_floor_sec80 = (*((((&raw mut (*(p_rfqual)).noise_floor)) as *mut i16)).wrapping_offset((chn_idx_highest_enabled) as isize));
            (params).noise_floor = (*((((&raw mut (*(p_rfqual)).noise_floor)) as *mut i16)).wrapping_offset((chn_idx_lowest_enabled) as isize));
            (params).max_mag_sec80 = (((*(p_sfft_sec80)).peak_mag) as u16);
            (params).max_index_sec80 = (((*(p_sfft_sec80)).peak_inx) as u16);
            (params).datalen_sec80 = core::ptr::read_unaligned(((&raw mut (*(ptlv_sec80)).length)) as *const u16);
            (params).pwr_count_sec80 = ((((((((core::ptr::read_unaligned(((&raw mut (*(ptlv_sec80)).length)) as *const u16)) as u64)).wrapping_sub((8u64)))).wrapping_sub(((segid_skiplen) as u64)))) as i32);
            (params).bin_pwr_data_sec80 = ((pfft_sec80) as *mut u8);
        }
        qdf_mem_copy((((((&raw mut (params).classifier_params)) as *mut spectral_classifier_params)) as *mut core::ffi::c_void), (((((&raw mut (*(spectral)).classifier_params)) as *mut spectral_classifier_params)) as *const core::ffi::c_void), (((20u64)) as u32));
        target_if_spectral_log_SAMP_param((((&raw mut (params))) as *mut target_if_samp_msg_params));
        target_if_spectral_create_samp_msg(spectral, (((&raw mut (params))) as *mut target_if_samp_msg_params));
    }
    return (0 as i32);
}

// source line 2069
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_spectral_dump_hdr_gen2(mut phdr: *mut spectral_phyerr_hdr_gen2) -> i32 {
    let mut a: u32 = (0 as u32);
    let mut b: u32 = (0 as u32);
    qdf_mem_copy((((((&raw mut (a))) as *mut u32)) as *mut core::ffi::c_void), ((((phdr) as *mut u8)) as *const core::ffi::c_void), (((4u64)) as u32));
    qdf_mem_copy((((((&raw mut (b))) as *mut u32)) as *mut core::ffi::c_void), (((((phdr) as *mut u8)).wrapping_offset(((4u64)) as isize)) as *const core::ffi::c_void), (((4u64)) as u32));
    __qdf_trace_noop((((86 as i32)) as u32), ((b"SPECTRAL : HEADER A 0x%x (%d)\0".as_ptr()) as *const u8), a, a);
    __qdf_trace_noop((((86 as i32)) as u32), ((b"SPECTRAL : HEADER B 0x%x (%d)\0".as_ptr()) as *const u8), b, b);
    return (0 as i32);
}

// source line 2085
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_get_combrssi_sec80_seg_gen2(mut spectral: *mut target_if_spectral, mut p_sfft_sec80: *mut spectral_search_fft_info_gen2) -> i8 {
    let mut avgpwr_db: u32 = (0 as u32);
    let mut total_gain_db: u32 = (0 as u32);
    let mut offset: u32 = (0 as u32);
    let mut comb_rssi: i8 = (0 as i8);
    avgpwr_db = (*(p_sfft_sec80)).avgpwr_db;
    total_gain_db = (*(p_sfft_sec80)).total_gain_info;
    offset = target_if_get_offset_swar_sec80((*((((&raw mut (*(spectral)).ch_width)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
    comb_rssi = ((((((avgpwr_db).wrapping_sub(total_gain_db))).wrapping_add(offset))) as i8);
    return comb_rssi;
}

// source line 2109
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_spectral_dump_tlv_gen2(mut ptlv: *mut spectral_phyerr_tlv_gen2, mut is_160_format: bool) -> i32 {
    let mut ret: i32 = (0 as i32);
    __qdf_trace_noop((((86 as i32)) as u32), ((b"SPECTRAL : TLV Length is 0x%x (%d)\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (*(ptlv)).length)) as *const u16)) as i32), ((core::ptr::read_unaligned(((&raw mut (*(ptlv)).length)) as *const u16)) as i32));
    match ((((core::ptr::read_unaligned(((&raw mut (*(ptlv)).tag)) as *const u8)) as i32)) as i128) {
        249 => '__kf_sw_1: {
            ret = target_if_dump_summary_report_gen2(ptlv, ((core::ptr::read_unaligned(((&raw mut (*(ptlv)).length)) as *const u16)) as i32), is_160_format);
            break '__kf_sw_1;
        },
        251 => '__kf_sw_1: {
            ret = target_if_dump_sfft_report_gen2(ptlv, ((core::ptr::read_unaligned(((&raw mut (*(ptlv)).length)) as *const u16)) as i32), is_160_format);
            break '__kf_sw_1;
        },
        250 => '__kf_sw_1: {
            ret = target_if_dump_adc_report_gen2(ptlv, ((core::ptr::read_unaligned(((&raw mut (*(ptlv)).length)) as *const u16)) as i32));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((86 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: INVALID TLV\0".as_ptr()) as *const u8), ((b"target_if_spectral_dump_tlv_gen2\0".as_ptr()) as *const u8));
            ret = ((1 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 2148
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_spectral_dump_phyerr_data_gen2(mut data: *mut u8, mut datalen: u32, mut is_160_format: bool) -> i32 {
    let mut ptlv: *mut spectral_phyerr_tlv_gen2 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spectral_phyerr_tlv_gen2);
    let mut bytes_processed: u32 = (0 as u32);
    let mut bytes_remaining: u32 = datalen;
    let mut curr_tlv_complete_size: u32 = (0 as u32);
    if ((((datalen) as u64)) < ((4u64))) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Total PHY error data length %u too short to contain any TLVs\0".as_ptr()) as *const u8), ((b"target_if_spectral_dump_phyerr_data_gen2\0".as_ptr()) as *const u8), datalen);
        return ((1 as i32)).wrapping_neg();
    }
    '__kf_loop_1: while ((bytes_processed) < (datalen)) {
        if ((((bytes_remaining) as u64)) < ((4u64))) {
            qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Remaining PHY error data length %u too short to contain a TLV\0".as_ptr()) as *const u8), ((b"target_if_spectral_dump_phyerr_data_gen2\0".as_ptr()) as *const u8), bytes_remaining);
            return ((1 as i32)).wrapping_neg();
        }
        ptlv = (((data).wrapping_offset((bytes_processed) as isize)) as *mut spectral_phyerr_tlv_gen2);
        if ((((core::ptr::read_unaligned(((&raw mut (*(ptlv)).signature)) as *const u8)) as i32)) != ((187 as i32))) {
            qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid signature 0x%x!\0".as_ptr()) as *const u8), ((b"target_if_spectral_dump_phyerr_data_gen2\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (*(ptlv)).signature)) as *const u8)) as i32));
            return ((1 as i32)).wrapping_neg();
        }
        curr_tlv_complete_size = (((((4u64)).wrapping_add(((core::ptr::read_unaligned(((&raw mut (*(ptlv)).length)) as *const u16)) as u64)))) as u32);
        if ((curr_tlv_complete_size) > (bytes_remaining)) {
            qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TLV size %d greater than number of bytes remaining %d\0".as_ptr()) as *const u8), ((b"target_if_spectral_dump_phyerr_data_gen2\0".as_ptr()) as *const u8), curr_tlv_complete_size, bytes_remaining);
            return ((1 as i32)).wrapping_neg();
        }
        if ((target_if_spectral_dump_tlv_gen2(ptlv, is_160_format)) == (((1 as i32)).wrapping_neg())) {
            return ((1 as i32)).wrapping_neg();
        }
        { let __old = bytes_processed; let __nv = __old.wrapping_add(curr_tlv_complete_size); bytes_processed = __nv; __nv };
        bytes_remaining = ((datalen).wrapping_sub(bytes_processed));
    }
    return (0 as i32);
}

// source line 2199
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_spectral_copy_fft_bins(mut spectral: *mut target_if_spectral, mut src_fft_buf: *const core::ffi::c_void, mut dest_fft_buf: *mut core::ffi::c_void, mut fft_bin_count: u32, mut bytes_copied: *mut u32, mut pwr_format: u16) -> u32 {
    let mut idx: u16 = 0 as u16;
    let mut dword_idx: u16 = 0 as u16;
    let mut fft_bin_idx: u16 = 0 as u16;
    let mut num_bins_per_dword: u8 = 0 as u8;
    let mut hw_fft_bin_width_bits: u8 = 0 as u8;
    let mut num_dwords: u32 = 0 as u32;
    let mut fft_bin_val: u16 = 0 as u16;
    let mut rparams: *mut spectral_report_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spectral_report_params);
    let mut dword_ptr: *const u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u32);
    let mut dword: u32 = 0 as u32;
    let mut fft_bin_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    (*(bytes_copied)) = (0 as u32);
    if (!(!(spectral).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: spectral lmac object is NULL\0".as_ptr()) as *const u8), ((b"target_if_spectral_copy_fft_bins\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!(!(src_fft_buf).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: source fft bin buffer is NULL\0".as_ptr()) as *const u8), ((b"target_if_spectral_copy_fft_bins\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!(!(dest_fft_buf).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: destination fft bin buffer is NULL\0".as_ptr()) as *const u8), ((b"target_if_spectral_copy_fft_bins\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    rparams = (((&raw mut (*(spectral)).rparams)) as *mut spectral_report_params);
    num_bins_per_dword = (({ let __a: i32 = (4 as i32); let __b: i32 = (((*(rparams)).hw_fft_bin_width) as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u8);
    num_dwords = { let __a: u32 = fft_bin_count; let __b: u32 = ((num_bins_per_dword) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    hw_fft_bin_width_bits = (((((((*(rparams)).hw_fft_bin_width) as i32)).wrapping_mul((8 as i32)))) as u8);
    fft_bin_idx = (0 as u16);
    dword_ptr = ((src_fft_buf) as *const u32);
    fft_bin_buf = ((dest_fft_buf) as *mut u8);
    {
        dword_idx = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = dword_idx; let __nv = (__old).wrapping_add(1); dword_idx = __nv; __old }; }
            if !(((((dword_idx) as u32)) < (num_dwords))) { break '__kf_loop_1; }
            dword = (*({ let __old = dword_ptr; let __nv = (__old).wrapping_offset(1); dword_ptr = __nv; __old }));
            {
                idx = (0 as u16);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
                    if !(((((idx) as i32)) < (((num_bins_per_dword) as i32)))) { break '__kf_loop_2; }
                    fft_bin_val = ((((((((dword) >> ((((((idx) as i32)).wrapping_mul(((hw_fft_bin_width_bits) as i32)))) as u32))) as u64)) & ((((((1 as u64)) << ((((hw_fft_bin_width_bits) as i32)) as u32))).wrapping_sub((((1 as i32)) as u64)))))) as u16);
                    (*(fft_bin_buf).wrapping_offset(({ let __old = fft_bin_idx; let __nv = (__old).wrapping_add(1); fft_bin_idx = __nv; __old }) as isize)) = clamp_fft_bin_value(fft_bin_val, pwr_format);
                }
            }
        }
    }
    (*(bytes_copied)) = ((num_dwords).wrapping_mul((((4 as i32)) as u32)));
    return (0 as u32);
}

// source line 2280
unsafe extern "C" fn target_if_get_spectral_mode(mut detector_id: u32, mut rparams: *mut spectral_report_params) -> u32 {
    if ((detector_id) >= ((((3 as i32)) as u32))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid detector id %d\0".as_ptr()) as *const u8), ((b"target_if_get_spectral_mode\0".as_ptr()) as *const u8), detector_id);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((255 as i32)) as u32);
    }
    return (*((((&raw mut (*(rparams)).detid_mode_table)) as *mut u32)).wrapping_offset((detector_id) as isize));
}

// source line 2305
unsafe extern "C" fn target_if_spectral_get_bin_count_after_len_adj(mut fft_bin_len: u64, mut rpt_mode: u8, mut swar: *mut spectral_fft_bin_len_adj_swar, mut fft_bin_size: *mut u64) -> u64 {
    let mut fft_bin_count: u64 = fft_bin_len;
    if ((((((rpt_mode) as i32)) == ((1 as i32)))) && (((((*(swar)).null_fftbin_adj) as i32)) != 0)) {
        fft_bin_count = (0 as u64);
        (*(fft_bin_size)) = (0 as u64);
    } else {
        match (((*(swar)).fftbin_size_war) as i128) {
            2 => '__kf_sw_1: {
                { let __old = fft_bin_count; let __nv = (__old >> (((2 as i32)) as u32)); fft_bin_count = __nv; __nv };
                (*(fft_bin_size)) = (((4 as i32)) as u64);
                break '__kf_sw_1;
            },
            1 => '__kf_sw_1: {
                { let __old = fft_bin_count; let __nv = (__old >> (((1 as i32)) as u32)); fft_bin_count = __nv; __nv };
                (*(fft_bin_size)) = (((2 as i32)) as u64);
                if ((*(swar)).packmode_fftbin_size_adj) != 0 {
                    { let __old = fft_bin_count; let __nv = (__old >> (((1 as i32)) as u32)); fft_bin_count = __nv; __nv };
                }
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                (*(fft_bin_size)) = (((1 as i32)) as u64);
            },
        }
        if ((((((rpt_mode) as i32)) == ((2 as i32)))) && (((((*(swar)).inband_fftbin_size_adj) as i32)) != 0)) {
            { let __old = fft_bin_count; let __nv = (__old >> (((1 as i32)) as u32)); fft_bin_count = __nv; __nv };
        }
    }
    return fft_bin_count;
}

// source line 2365
unsafe extern "C" fn target_if_process_sfft_report_gen3(mut p_fft_report: *mut spectral_phyerr_fft_report_gen3, mut p_sfft: *mut spectral_search_fft_info_gen3, mut rparams: *mut spectral_report_params) -> i32 {
    let mut peak_sidx: i32 = (0 as i32);
    let mut peak_mag: i32 = 0 as i32;
    if (((((!(!(p_fft_report).is_null()))) || ((!(!(p_sfft).is_null()))))) || ((!(!(rparams).is_null())))) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null params: p_fft_report %pK p_sfft %pK rparams %pK\0".as_ptr()) as *const u8), ((b"target_if_process_sfft_report_gen3\0".as_ptr()) as *const u8), p_fft_report, p_sfft, rparams);
        return ((22 as i32)).wrapping_neg();
    }
    (*(p_sfft)).timestamp = core::ptr::read_unaligned(((&raw mut (*(p_fft_report)).fft_timestamp)) as *const u32);
    (*(p_sfft)).fft_detector_id = ((core::ptr::read_unaligned(((&raw mut (*(p_fft_report)).hdr_a)) as *const u32)) & ((((3 as i32)) as u32)));
    (*(p_sfft)).fft_num = ((((core::ptr::read_unaligned(((&raw mut (*(p_fft_report)).hdr_a)) as *const u32)) >> (((2 as i32)) as u32))) & ((((7 as i32)) as u32)));
    match (((*(rparams)).version) as i128) {
        0 => '__kf_sw_1: {
            (*(p_sfft)).fft_radar_check = ((((core::ptr::read_unaligned(((&raw mut (*(p_fft_report)).hdr_a)) as *const u32)) >> (((5 as i32)) as u32))) & ((((4095 as i32)) as u32)));
            peak_sidx = ((((((core::ptr::read_unaligned(((&raw mut (*(p_fft_report)).hdr_a)) as *const u32)) >> (((17 as i32)) as u32))) & ((((2047 as i32)) as u32)))) as i32);
            (*(p_sfft)).fft_chn_idx = ((((core::ptr::read_unaligned(((&raw mut (*(p_fft_report)).hdr_a)) as *const u32)) >> (((28 as i32)) as u32))) & ((((7 as i32)) as u32)));
            (*(p_sfft)).fft_base_pwr_db = ((core::ptr::read_unaligned(((&raw mut (*(p_fft_report)).hdr_b)) as *const u32)) & ((((511 as i32)) as u32)));
            (*(p_sfft)).fft_total_gain_db = ((((core::ptr::read_unaligned(((&raw mut (*(p_fft_report)).hdr_b)) as *const u32)) >> (((9 as i32)) as u32))) & ((((255 as i32)) as u32)));
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            (*(p_sfft)).fft_radar_check = ((((core::ptr::read_unaligned(((&raw mut (*(p_fft_report)).hdr_a)) as *const u32)) >> (((5 as i32)) as u32))) & ((((16383 as i32)) as u32)));
            peak_sidx = ((((((core::ptr::read_unaligned(((&raw mut (*(p_fft_report)).hdr_a)) as *const u32)) >> (((19 as i32)) as u32))) & ((((2047 as i32)) as u32)))) as i32);
            (*(p_sfft)).fft_chn_idx = ((core::ptr::read_unaligned(((&raw mut (*(p_fft_report)).hdr_b)) as *const u32)) & ((((7 as i32)) as u32)));
            (*(p_sfft)).fft_base_pwr_db = ((((core::ptr::read_unaligned(((&raw mut (*(p_fft_report)).hdr_b)) as *const u32)) >> (((3 as i32)) as u32))) & ((((511 as i32)) as u32)));
            (*(p_sfft)).fft_total_gain_db = ((((core::ptr::read_unaligned(((&raw mut (*(p_fft_report)).hdr_b)) as *const u32)) >> (((12 as i32)) as u32))) & ((((255 as i32)) as u32)));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid spectral report format: %d\0".as_ptr()) as *const u8), ((b"target_if_process_sfft_report_gen3\0".as_ptr()) as *const u8), (*(rparams)).version);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return ((22 as i32)).wrapping_neg();
        },
    }
    (*(p_sfft)).fft_peak_sidx = (if ((peak_sidx) >= ((1024 as i32))) { ((peak_sidx).wrapping_sub((2048 as i32))) } else { peak_sidx });
    (*(p_sfft)).fft_num_str_bins_ib = ((core::ptr::read_unaligned(((&raw mut (*(p_fft_report)).hdr_c)) as *const u32)) & ((((255 as i32)) as u32)));
    peak_mag = ((((((core::ptr::read_unaligned(((&raw mut (*(p_fft_report)).hdr_c)) as *const u32)) >> (((8 as i32)) as u32))) & ((((1023 as i32)) as u32)))) as i32);
    (*(p_sfft)).fft_peak_mag = (if ((peak_mag) >= ((512 as i32))) { ((peak_mag).wrapping_sub((1024 as i32))) } else { peak_mag });
    (*(p_sfft)).fft_avgpwr_db = ((((core::ptr::read_unaligned(((&raw mut (*(p_fft_report)).hdr_c)) as *const u32)) >> (((18 as i32)) as u32))) & ((((127 as i32)) as u32)));
    (*(p_sfft)).fft_relpwr_db = ((((core::ptr::read_unaligned(((&raw mut (*(p_fft_report)).hdr_c)) as *const u32)) >> (((25 as i32)) as u32))) & ((((127 as i32)) as u32)));
    return (0 as i32);
}

// source line 2449
unsafe extern "C" fn target_if_dump_fft_report_gen3(mut spectral: *mut target_if_spectral, mut smode: u32, mut p_fft_report: *mut spectral_phyerr_fft_report_gen3, mut p_sfft: *mut spectral_search_fft_info_gen3) {
    let mut fft_hdr_length: u64 = 0 as u64;
    let mut report_len: u64 = 0 as u64;
    let mut fft_bin_len: u64 = 0 as u64;
    let mut fft_bin_count: u64 = 0 as u64;
    let mut fft_bin_size: u64 = 0 as u64;
    let mut fft_bin_len_inband_tfer: u64 = (0 as u64);
    let mut tag: u8 = 0 as u8;
    let mut signature: u8 = 0 as u8;
    if (!(!(spectral).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: spectral pointer is null.\0".as_ptr()) as *const u8), ((b"target_if_dump_fft_report_gen3\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return;
    }
    if (!((((*((((&raw mut (*(spectral)).params)) as *mut spectral_config)).wrapping_offset((smode) as isize))).ss_rpt_mode) != 0)) {
        return;
    }
    fft_hdr_length = ((((((core::ptr::read_unaligned(((&raw mut (*(p_fft_report)).fft_hdr_lts)) as *const u32)) & ((((65535 as i32)) as u32)))).wrapping_mul((((4 as i32)) as u32)))) as u64);
    tag = ((((((core::ptr::read_unaligned(((&raw mut (*(p_fft_report)).fft_hdr_lts)) as *const u32)) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    signature = ((((((core::ptr::read_unaligned(((&raw mut (*(p_fft_report)).fft_hdr_lts)) as *const u32)) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    report_len = ((fft_hdr_length).wrapping_add((((8 as i32)) as u64)));
    fft_bin_len = ((fft_hdr_length).wrapping_sub(((((*(spectral)).rparams).fft_report_hdr_len) as u64)));
    fft_bin_count = target_if_spectral_get_bin_count_after_len_adj(fft_bin_len, ((((*((((&raw mut (*(spectral)).params)) as *mut spectral_config)).wrapping_offset((smode) as isize))).ss_rpt_mode) as u8), (((&raw mut (*(spectral)).len_adj_swar)) as *mut spectral_fft_bin_len_adj_swar), (((&raw mut (fft_bin_size))) as *mut u64));
    if ((((((((*((((&raw mut (*(spectral)).params)) as *mut spectral_config)).wrapping_offset((smode) as isize))).ss_rpt_mode) as i32)) == ((2 as i32)))) && ((((((*(spectral)).len_adj_swar).inband_fftbin_size_adj) as i32)) != 0)) {
        fft_bin_len_inband_tfer = ((fft_bin_len) >> (((1 as i32)) as u32));
    }
    __qdf_trace_noop((((86 as i32)) as u32), ((b"Spectral FFT Report\0".as_ptr()) as *const u8));
    __qdf_trace_noop((((86 as i32)) as u32), ((b"fft_timestamp = 0x%x\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(p_fft_report)).fft_timestamp)) as *const u32));
    __qdf_trace_noop((((86 as i32)) as u32), ((b"fft_hdr_length = %zu(32 bit words)\0".as_ptr()) as *const u8), ((fft_hdr_length) >> (((2 as i32)) as u32)));
    __qdf_trace_noop((((86 as i32)) as u32), ((b"fft_hdr_tag = 0x%x\0".as_ptr()) as *const u8), ((tag) as i32));
    __qdf_trace_noop((((86 as i32)) as u32), ((b"fft_hdr_sig = 0x%x\0".as_ptr()) as *const u8), ((signature) as i32));
    __qdf_trace_noop((((86 as i32)) as u32), ((b"Length field in search fft report is %zu(0x%zx) bytes\0".as_ptr()) as *const u8), fft_hdr_length, fft_hdr_length);
    __qdf_trace_noop((((86 as i32)) as u32), ((b"Total length of search fft report is %zu(0x%zx) bytes\0".as_ptr()) as *const u8), report_len, report_len);
    __qdf_trace_noop((((86 as i32)) as u32), ((b"Target reported fftbins in report is %zu(0x%zx)\0".as_ptr()) as *const u8), fft_bin_len, fft_bin_len);
    if ((((((((*((((&raw mut (*(spectral)).params)) as *mut spectral_config)).wrapping_offset((smode) as isize))).ss_rpt_mode) as i32)) == ((1 as i32)))) && ((((((*(spectral)).len_adj_swar).null_fftbin_adj) as i32)) != 0)) {
        __qdf_trace_noop((((86 as i32)) as u32), ((b"WAR: Considering number of FFT bins as 0\0".as_ptr()) as *const u8));
    } else {
        if ((((((((*((((&raw mut (*(spectral)).params)) as *mut spectral_config)).wrapping_offset((smode) as isize))).ss_rpt_mode) as i32)) == ((2 as i32)))) && ((((((*(spectral)).len_adj_swar).inband_fftbin_size_adj) as i32)) != 0)) {
            __qdf_trace_noop((((86 as i32)) as u32), ((b"FW fftbins actually transferred (in-band report mode) %zu(0x%zx)\0".as_ptr()) as *const u8), fft_bin_len_inband_tfer, fft_bin_len_inband_tfer);
        }
    }
    __qdf_trace_noop((((86 as i32)) as u32), ((b"Actual number of fftbins in report is %zu(0x%zx)\0".as_ptr()) as *const u8), fft_bin_count, fft_bin_count);
    __qdf_trace_noop((((86 as i32)) as u32), ((b"fft_detector_id = %u\0".as_ptr()) as *const u8), (*(p_sfft)).fft_detector_id);
    __qdf_trace_noop((((86 as i32)) as u32), ((b"fft_num = %u\0".as_ptr()) as *const u8), (*(p_sfft)).fft_num);
    __qdf_trace_noop((((86 as i32)) as u32), ((b"fft_radar_check = %u\0".as_ptr()) as *const u8), (*(p_sfft)).fft_radar_check);
    __qdf_trace_noop((((86 as i32)) as u32), ((b"fft_peak_sidx = %d\0".as_ptr()) as *const u8), (*(p_sfft)).fft_peak_sidx);
    __qdf_trace_noop((((86 as i32)) as u32), ((b"fft_chn_idx = %u\0".as_ptr()) as *const u8), (*(p_sfft)).fft_chn_idx);
    __qdf_trace_noop((((86 as i32)) as u32), ((b"fft_base_pwr_db = %u\0".as_ptr()) as *const u8), (*(p_sfft)).fft_base_pwr_db);
    __qdf_trace_noop((((86 as i32)) as u32), ((b"fft_total_gain_db = %u\0".as_ptr()) as *const u8), (*(p_sfft)).fft_total_gain_db);
    __qdf_trace_noop((((86 as i32)) as u32), ((b"fft_num_str_bins_ib = %u\0".as_ptr()) as *const u8), (*(p_sfft)).fft_num_str_bins_ib);
    __qdf_trace_noop((((86 as i32)) as u32), ((b"fft_peak_mag = %d\0".as_ptr()) as *const u8), (*(p_sfft)).fft_peak_mag);
    __qdf_trace_noop((((86 as i32)) as u32), ((b"fft_avgpwr_db = %u\0".as_ptr()) as *const u8), (*(p_sfft)).fft_avgpwr_db);
    __qdf_trace_noop((((86 as i32)) as u32), ((b"fft_relpwr_db = %u\0".as_ptr()) as *const u8), (*(p_sfft)).fft_relpwr_db);
    if ((fft_bin_count) > ((0 as u64))) {
        let mut fft_bin_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        let mut bytes_copied: u32 = 0 as u32;
        let mut status: u32 = 0 as u32;
        fft_bin_buf = ((__qdf_mem_malloc(fft_bin_count, ((b"target_if_dump_fft_report_gen3\0".as_ptr()) as *const u8), (((2539 as i32)) as u32))) as *mut u8);
        if (!(!(fft_bin_buf).is_null())) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: memory allocation failed\0".as_ptr()) as *const u8), ((b"target_if_dump_fft_report_gen3\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return;
        }
        status = target_if_spectral_copy_fft_bins(spectral, (((((&raw mut (*(p_fft_report)).buf)) as *mut [u8; 0])) as *const core::ffi::c_void), ((fft_bin_buf) as *mut core::ffi::c_void), ((fft_bin_count) as u32), (((&raw mut (bytes_copied))) as *mut u32), ((*((((&raw mut (*(spectral)).params)) as *mut spectral_config)).wrapping_offset((smode) as isize))).ss_pwr_format);
        if (((0 as u32)) != (status)) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to populate FFT bins\0".as_ptr()) as *const u8), ((b"target_if_dump_fft_report_gen3\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            __qdf_mem_free(((fft_bin_buf) as *mut core::ffi::c_void));
            return;
        }
        __qdf_trace_noop((((86 as i32)) as u32), ((b"FFT bin buffer size = %zu\0".as_ptr()) as *const u8), fft_bin_count);
        __qdf_trace_noop((((86 as i32)) as u32), ((b"FFT bins:\0".as_ptr()) as *const u8));
        target_if_spectral_hexdump(fft_bin_buf, ((fft_bin_count) as i32));
        __qdf_mem_free(((fft_bin_buf) as *mut core::ffi::c_void));
    }
}

// source line 2612
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_160mhz_delivery_state_change(mut spectral: *mut target_if_spectral, mut smode: u32, mut detector_id: u8) -> u32 {
    let mut status: u32 = (0 as u32);
    if ((smode) >= ((((2 as i32)) as u32))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Spectral mode %d\0".as_ptr()) as *const u8), ((b"target_if_160mhz_delivery_state_change\0".as_ptr()) as *const u8), smode);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((4 as i32)) as u32);
    }
    if (!(is_ch_width_160_or_80p80((*((((&raw mut (*(spectral)).ch_width)) as *mut u32)).wrapping_offset((smode) as isize))))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Scan BW %d is not 160/80p80 for mode %d\0".as_ptr()) as *const u8), ((b"target_if_160mhz_delivery_state_change\0".as_ptr()) as *const u8), (*((((&raw mut (*(spectral)).ch_width)) as *mut u32)).wrapping_offset((smode) as isize)), smode);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((16 as i32)) as u32);
    }
    match (((*((((&raw mut (*(spectral)).state_160mhz_delivery)) as *mut u32)).wrapping_offset((smode) as isize))) as i128) {
        0 => '__kf_sw_1: {
            if ((((detector_id) as i32)) == ((0 as i32))) {
                (*((((&raw mut (*(spectral)).state_160mhz_delivery)) as *mut u32)).wrapping_offset((smode) as isize)) = (((1 as i32)) as u32);
            } else {
                status = (((16 as i32)) as u32);
                { let __lp = ((&raw mut ((*(spectral)).diag_stats).spectral_vhtseg1id_mismatch)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            if ((((detector_id) as i32)) == ((1 as i32))) {
                (*((((&raw mut (*(spectral)).state_160mhz_delivery)) as *mut u32)).wrapping_offset((smode) as isize)) = (((3 as i32)) as u32);
            } else {
                (*((((&raw mut (*(spectral)).state_160mhz_delivery)) as *mut u32)).wrapping_offset((smode) as isize)) = (0 as u32);
                status = (((16 as i32)) as u32);
                { let __lp = ((&raw mut ((*(spectral)).diag_stats).spectral_vhtseg2id_mismatch)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            }
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            reset_160mhz_delivery_state_machine(spectral, smode);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            (*((((&raw mut (*(spectral)).state_160mhz_delivery)) as *mut u32)).wrapping_offset((smode) as isize)) = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return status;
}

// source line 2680
unsafe extern "C" fn target_if_get_detector_id_sscan_summary_report_gen3(mut data: *mut u8, mut detector_id: *mut u8) -> u32 {
    let mut psscan_summary_report: *mut spectral_sscan_summary_report_gen3 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spectral_sscan_summary_report_gen3);
    if (!(!(data).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Argument(data) is null.\0".as_ptr()) as *const u8), ((b"target_if_get_detector_id_sscan_summary_report_gen3\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    psscan_summary_report = ((data) as *mut spectral_sscan_summary_report_gen3);
    (*(detector_id)) = ((((((core::ptr::read_unaligned(((&raw mut (*(psscan_summary_report)).hdr_a)) as *const u32)) >> (((29 as i32)) as u32))) & ((((3 as i32)) as u32)))) as u8);
    return (0 as u32);
}

// source line 2714
unsafe extern "C" fn target_if_consume_sscan_summary_report_gen3(mut data: *mut u8, mut fields: *mut sscan_report_fields_gen3, mut rparams: *mut spectral_report_params) {
    let mut psscan_summary_report: *mut spectral_sscan_summary_report_gen3 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spectral_sscan_summary_report_gen3);
    if (((((!(!(data).is_null()))) || ((!(!(fields).is_null()))))) || ((!(!(rparams).is_null())))) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null arguments: data %pK, fields %pK, rparams %pK.\0".as_ptr()) as *const u8), ((b"target_if_consume_sscan_summary_report_gen3\0".as_ptr()) as *const u8), data, fields, rparams);
        return;
    }
    psscan_summary_report = ((data) as *mut spectral_sscan_summary_report_gen3);
    (*(fields)).sscan_agc_total_gain = ((((core::ptr::read_unaligned(((&raw mut (*(psscan_summary_report)).hdr_a)) as *const u32)) & ((((255 as i32)) as u32)))) as u8);
    (*(fields)).inband_pwr_db = ((((((core::ptr::read_unaligned(((&raw mut (*(psscan_summary_report)).hdr_a)) as *const u32)) >> (((18 as i32)) as u32))) & ((((1023 as i32)) as u32)))) as i16);
    (*(fields)).sscan_pri80 = ((((((core::ptr::read_unaligned(((&raw mut (*(psscan_summary_report)).hdr_a)) as *const u32)) >> (((31 as i32)) as u32))) & ((((1 as i32)) as u32)))) as u8);
    match (((*(rparams)).version) as i128) {
        0 => '__kf_sw_1: {
            (*(fields)).sscan_gainchange = ((((((core::ptr::read_unaligned(((&raw mut (*(psscan_summary_report)).hdr_b)) as *const u32)) >> (((30 as i32)) as u32))) & ((((1 as i32)) as u32)))) as u8);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            (*(fields)).sscan_gainchange = ((((((core::ptr::read_unaligned(((&raw mut (*(psscan_summary_report)).hdr_c)) as *const u32)) >> (((16 as i32)) as u32))) & ((((1 as i32)) as u32)))) as u8);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid spectral report format version: %d.\0".as_ptr()) as *const u8), ((b"target_if_consume_sscan_summary_report_gen3\0".as_ptr()) as *const u8), (*(rparams)).version);
            return;
        },
    }
}

// source line 2775
unsafe extern "C" fn target_if_verify_sig_and_tag_gen3(mut spectral: *mut target_if_spectral, mut data: *mut u8, mut exp_tag: u8) -> i32 {
    let mut tag: u8 = (0 as u8);
    let mut signature: u8 = (0 as u8);
    let mut lts: u32 = (*((((data).wrapping_offset(((4 as u64)) as isize)) as *mut u32)));
    tag = ((((((lts) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    signature = ((((((lts) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    if ((((signature) as i32)) != ((250 as i32))) {
        { let __lp = ((&raw mut ((*(spectral)).diag_stats).spectral_mismatch)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return ((22 as i32)).wrapping_neg();
    }
    if ((((tag) as i32)) != (((exp_tag) as i32))) {
        { let __lp = ((&raw mut ((*(spectral)).diag_stats).spectral_mismatch)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 2810
unsafe extern "C" fn target_if_spectral_get_lowest_chn_idx(mut chainmask: u8) -> u8 {
    let mut idx: u8 = 0 as u8;
    {
        idx = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
            if !(((((idx) as i32)) < ((8 as i32)))) { break '__kf_loop_1; }
            if (((((chainmask) as i32)) & ((1 as i32)))) != 0 {
                break '__kf_loop_1;
            }
            { let __old = chainmask; let __nv = ((((__old) as i32) >> (((1 as i32)) as u32)) as u8); chainmask = __nv; __nv };
        }
    }
    return idx;
}

// source line 2936
unsafe extern "C" fn target_if_spectral_check_buffer_poisoning(mut spectral: *mut target_if_spectral, mut report: *mut spectral_report, mut num_fft_bins: i32, mut smode: u32) {
}

// source line 2950
unsafe extern "C" fn target_if_spectral_verify_ts(mut spectral: *mut target_if_spectral, mut buf: *mut u8, mut current_ts: u32) {
}

// source line 2971
unsafe extern "C" fn target_if_spectral_get_adjusted_timestamp(mut twar: *mut spectral_timestamp_war, mut raw_timestamp: u32, mut reset_delay: u32, mut smode: u32, mut tstamp: *mut u32) -> u32 {
    if ((smode) >= ((((2 as i32)) as u32))) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid spectral scan mode: %d\0".as_ptr()) as *const u8), ((b"target_if_spectral_get_adjusted_timestamp\0".as_ptr()) as *const u8), smode);
        return (((4 as i32)) as u32);
    }
    if (reset_delay) != 0 {
        let mut m: u32 = (0 as u32);
        {
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = m; let __nv = (__old).wrapping_add(1); m = __nv; __old }; }
                if !(((m) < ((((2 as i32)) as u32)))) { break '__kf_loop_1; }
                { let __lp = ((((((&raw mut (*(twar)).timestamp_war_offset)) as *mut u32)).wrapping_offset((m) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((reset_delay).wrapping_add((*((((&raw mut (*(twar)).last_fft_timestamp)) as *mut u32)).wrapping_offset((m) as isize))))); *__lp = __nv; __nv };
            }
        }
        { let __lp = ((&raw mut (*(twar)).target_reset_count)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    (*((((&raw mut (*(twar)).last_fft_timestamp)) as *mut u32)).wrapping_offset((smode) as isize)) = raw_timestamp;
    (*(tstamp)) = ((raw_timestamp).wrapping_add((*((((&raw mut (*(twar)).timestamp_war_offset)) as *mut u32)).wrapping_offset((smode) as isize))));
    return (0 as u32);
}

// source line 3717
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_consume_spectral_report_gen3(mut spectral: *mut target_if_spectral, mut report: *mut spectral_report) -> i32 {
    let mut params: target_if_samp_msg_params = core::mem::zeroed::<target_if_samp_msg_params>();
    let mut search_fft_info: spectral_search_fft_info_gen3 = core::mem::zeroed::<spectral_search_fft_info_gen3>();
    let mut p_sfft: *mut spectral_search_fft_info_gen3 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spectral_search_fft_info_gen3);
    let mut chn_idx_lowest_enabled: i8 = 0 as i8;
    let mut fft_hdr_length: i32 = 0 as i32;
    let mut report_len: i32 = 0 as i32;
    let mut fft_bin_count: u64 = 0 as u64;
    let mut fft_bin_size: u64 = 0 as u64;
    let mut p_sops: *mut target_if_spectral_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_if_spectral_ops);
    let mut p_fft_report: *mut spectral_phyerr_fft_report_gen3 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spectral_phyerr_fft_report_gen3);
    let mut rssi: i8 = 0 as i8;
    let mut data: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut vdev_rxchainmask: u8 = 0 as u8;
    let mut sscan_report_fields: sscan_report_fields_gen3 = core::mem::zeroed::<sscan_report_fields_gen3>();
    let mut detector_id: u32 = 0 as u32;
    let mut dtr_id: u8 = 0 as u8;
    let mut ret: u32 = 0 as u32;
    let mut spectral_mode: u32 = 0 as u32;
    let mut temp: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut finite_scan: bool = false;
    let mut tstamp: u32 = 0 as u32;
    let mut __ticks: u64 = 0 as u64;
    let mut rate_limited: bool = false;
    let mut __ticks__2: u64 = 0 as u64;
    let mut rate_limited__3: bool = false;
    let mut __ticks__5: u64 = 0 as u64;
    let mut rate_limited__6: bool = false;
    let mut __ticks__8: u64 = 0 as u64;
    let mut rate_limited__9: bool = false;
    let mut __ticks__11: u64 = 0 as u64;
    let mut rate_limited__12: bool = false;
    let mut __ticks__14: u64 = 0 as u64;
    let mut rate_limited__15: bool = false;
    let mut __ticks__17: u64 = 0 as u64;
    let mut rate_limited__18: bool = false;
    let mut __ticks__20: u64 = 0 as u64;
    let mut rate_limited__21: bool = false;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut marker: *mut spectral_fft_bin_markers_160_165mhz = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spectral_fft_bin_markers_160_165mhz);
    let mut __ticks__23: u64 = 0 as u64;
    let mut rate_limited__24: bool = false;
    let mut __ticks__26: u64 = 0 as u64;
    let mut rate_limited__27: bool = false;
    let mut __ticks__29: u64 = 0 as u64;
    let mut rate_limited__30: bool = false;
    let mut __ticks__32: u64 = 0 as u64;
    let mut rate_limited__33: bool = false;
    let mut __ticks__35: u64 = 0 as u64;
    let mut rate_limited__36: bool = false;
    '__lbl_fail_no_print: {
        '__lbl_fail: {
            params = { let mut __init: target_if_samp_msg_params = core::mem::zeroed();
__init.rssi = (0 as i8);
__init };
            p_sfft = (((&raw mut (search_fft_info))) as *mut spectral_search_fft_info_gen3);
            chn_idx_lowest_enabled = (0 as i8);
            fft_hdr_length = (0 as i32);
            report_len = (0 as i32);
            p_sops = (((&raw mut (*(spectral)).spectral_ops)) as *mut target_if_spectral_ops);
            data = (*(report)).data;
            sscan_report_fields = { let mut __init: sscan_report_fields_gen3 = core::mem::zeroed();
__init.sscan_agc_total_gain = (0 as u8);
__init };
            spectral_mode = (((255 as i32)) as u32);
            finite_scan = ((0 as i32)) != 0;
            if ((*(p_sops)).byte_swap_headers).is_some() {
                ret = (((*(p_sops)).byte_swap_headers).unwrap_unchecked())(spectral, ((data) as *mut core::ffi::c_void));
                if (((0 as u32)) != (ret)) {
                    { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Byte-swap on Spectral headers failed\0".as_ptr()) as *const u8), ((b"target_if_consume_spectral_report_gen3\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                    break '__lbl_fail;
                }
            }
            if ((target_if_verify_sig_and_tag_gen3(spectral, data, (((2 as i32)) as u8))) != ((0 as i32))) {
                { static mut __last_ticks__1: u64 = 0 as u64;
let mut __ticks__2: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__3: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__1).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__2))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Wrong tag/sig in sscan summary\0".as_ptr()) as *const u8), ((b"target_if_consume_spectral_report_gen3\0".as_ptr()) as *const u8));
    __last_ticks__1 = __ticks__2;
    rate_limited__3 = ((0 as i32)) != 0;
}
rate_limited__3 };
                break '__lbl_fail;
            }
            ret = target_if_get_detector_id_sscan_summary_report_gen3(data, (((&raw mut (dtr_id))) as *mut u8));
            if (((0 as u32)) != (ret)) {
                break '__lbl_fail;
            }
            detector_id = ((dtr_id) as u32);
            if ((detector_id) >= (((((*(spectral)).rparams).num_spectral_detectors) as u32))) {
                { let __lp = ((&raw mut ((*(spectral)).diag_stats).spectral_invalid_detector_id)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid detector id %u, expected is 0/1/2\0".as_ptr()) as *const u8), ((b"target_if_consume_spectral_report_gen3\0".as_ptr()) as *const u8), detector_id);
                break '__lbl_fail;
            }
            spectral_mode = target_if_get_spectral_mode(detector_id, (((&raw mut (*(spectral)).rparams)) as *mut spectral_report_params));
            if ((spectral_mode) >= ((((2 as i32)) as u32))) {
                { static mut __last_ticks__4: u64 = 0 as u64;
let mut __ticks__5: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__6: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__4).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__5))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No valid Spectral mode for detector id %u\0".as_ptr()) as *const u8), ((b"target_if_consume_spectral_report_gen3\0".as_ptr()) as *const u8), detector_id);
    __last_ticks__4 = __ticks__5;
    rate_limited__6 = ((0 as i32)) != 0;
}
rate_limited__6 };
                break '__lbl_fail;
            }
            if (!(((((*(p_sops)).is_spectral_active).unwrap_unchecked())(((spectral) as *mut core::ffi::c_void), spectral_mode)) != 0)) {
                { static mut __last_ticks__7: u64 = 0 as u64;
let mut __ticks__8: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__9: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__7).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__8))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((86 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Spectral scan is not active\0".as_ptr()) as *const u8), ((b"target_if_consume_spectral_report_gen3\0".as_ptr()) as *const u8));
    __last_ticks__7 = __ticks__8;
    rate_limited__9 = ((0 as i32)) != 0;
}
rate_limited__9 };
                break '__lbl_fail_no_print;
            }
            ret = target_if_spectral_is_finite_scan(spectral, spectral_mode, (((&raw mut (finite_scan))) as *mut bool));
            if (((0 as u32)) != (ret)) {
                { static mut __last_ticks__10: u64 = 0 as u64;
let mut __ticks__11: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__12: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__10).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__11))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to check scan is finite\0".as_ptr()) as *const u8), ((b"target_if_consume_spectral_report_gen3\0".as_ptr()) as *const u8));
    __last_ticks__10 = __ticks__11;
    rate_limited__12 = ((0 as i32)) != 0;
}
rate_limited__12 };
                break '__lbl_fail;
            }
            if finite_scan {
                ret = target_if_spectral_finite_scan_update(spectral, spectral_mode);
                if (((0 as u32)) != (ret)) {
                    { static mut __last_ticks__13: u64 = 0 as u64;
let mut __ticks__14: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__15: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__13).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__14))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to update scan count\0".as_ptr()) as *const u8), ((b"target_if_consume_spectral_report_gen3\0".as_ptr()) as *const u8));
    __last_ticks__13 = __ticks__14;
    rate_limited__15 = ((0 as i32)) != 0;
}
rate_limited__15 };
                    break '__lbl_fail;
                }
            }
            target_if_consume_sscan_summary_report_gen3(data, (((&raw mut (sscan_report_fields))) as *mut sscan_report_fields_gen3), (((&raw mut (*(spectral)).rparams)) as *mut spectral_report_params));
            { let __old = data; let __nv = __old.wrapping_offset(((24u64)) as isize); data = __nv; __nv };
            { let __old = data; let __nv = __old.wrapping_offset((((((*(spectral)).rparams).ssummary_padding_bytes) as i32)) as isize); data = __nv; __nv };
            (params).vhtop_ch_freq_seg1 = (((*(report)).cfreq1) as u16);
            (params).vhtop_ch_freq_seg2 = (((*(report)).cfreq2) as u16);
            if is_primaryseg_expected(spectral, spectral_mode) {
                rssi = (((((((sscan_report_fields).inband_pwr_db) as i32)) >> (((1 as i32)) as u32))) as i8);
                (params).agc_total_gain = (sscan_report_fields).sscan_agc_total_gain;
                (params).gainchange = (sscan_report_fields).sscan_gainchange;
                (params).pri80ind = (sscan_report_fields).sscan_pri80;
                if ((target_if_verify_sig_and_tag_gen3(spectral, data, (((3 as i32)) as u8))) != ((0 as i32))) {
                    { static mut __last_ticks__16: u64 = 0 as u64;
let mut __ticks__17: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__18: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__16).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__17))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unexpected tag/sig in sfft, detid= %u\0".as_ptr()) as *const u8), ((b"target_if_consume_spectral_report_gen3\0".as_ptr()) as *const u8), detector_id);
    __last_ticks__16 = __ticks__17;
    rate_limited__18 = ((0 as i32)) != 0;
}
rate_limited__18 };
                    break '__lbl_fail;
                }
                p_fft_report = ((data) as *mut spectral_phyerr_fft_report_gen3);
                fft_hdr_length = ((((((core::ptr::read_unaligned(((&raw mut (*(p_fft_report)).fft_hdr_lts)) as *const u32)) & ((((65535 as i32)) as u32)))).wrapping_mul((((4 as i32)) as u32)))) as i32);
                if ((fft_hdr_length) < ((16 as i32))) {
                    qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Wrong TLV length %u, detector id = %d\0".as_ptr()) as *const u8), ((b"target_if_consume_spectral_report_gen3\0".as_ptr()) as *const u8), fft_hdr_length, detector_id);
                    break '__lbl_fail;
                }
                report_len = ((fft_hdr_length).wrapping_add((8 as i32)));
                target_if_process_sfft_report_gen3(p_fft_report, p_sfft, (((&raw mut (*(spectral)).rparams)) as *mut spectral_report_params));
                if ((detector_id) != ((*(p_sfft)).fft_detector_id)) {
                    { static mut __last_ticks__19: u64 = 0 as u64;
let mut __ticks__20: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__21: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__19).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__20))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Different detid in ssummary(%u) and sfft(%u)\0".as_ptr()) as *const u8), ((b"target_if_consume_spectral_report_gen3\0".as_ptr()) as *const u8), detector_id, (*(p_sfft)).fft_detector_id);
    __last_ticks__19 = __ticks__20;
    rate_limited__21 = ((0 as i32)) != 0;
}
rate_limited__21 };
                    break '__lbl_fail;
                }
                if ((detector_id) > (((((*(spectral)).rparams).num_spectral_detectors) as u32))) {
                    { let __lp = ((&raw mut ((*(spectral)).diag_stats).spectral_invalid_detector_id)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid detector id %u, expected is 0/2\0".as_ptr()) as *const u8), ((b"target_if_consume_spectral_report_gen3\0".as_ptr()) as *const u8), detector_id);
                    break '__lbl_fail;
                }
                (params).smode = spectral_mode;
                fft_bin_count = target_if_spectral_get_bin_count_after_len_adj(((((fft_hdr_length).wrapping_sub(((((*(spectral)).rparams).fft_report_hdr_len) as i32)))) as u64), ((((*((((&raw mut (*(spectral)).params)) as *mut spectral_config)).wrapping_offset((spectral_mode) as isize))).ss_rpt_mode) as u8), (((&raw mut (*(spectral)).len_adj_swar)) as *mut spectral_fft_bin_len_adj_swar), (((&raw mut (fft_bin_size))) as *mut u64));
                (params).last_raw_timestamp = (*((((&raw mut ((*(spectral)).timestamp_war).last_fft_timestamp)) as *mut u32)).wrapping_offset((spectral_mode) as isize));
                (params).reset_delay = (*(report)).reset_delay;
                (params).raw_timestamp = (*(p_sfft)).timestamp;
                ret = target_if_spectral_get_adjusted_timestamp((((&raw mut (*(spectral)).timestamp_war)) as *mut spectral_timestamp_war), (*(p_sfft)).timestamp, (*(report)).reset_delay, spectral_mode, (((&raw mut (tstamp))) as *mut u32));
                if (((0 as u32)) != (ret)) {
                    break '__lbl_fail;
                }
                (params).tstamp = tstamp;
                (params).timestamp_war_offset = (*((((&raw mut ((*(spectral)).timestamp_war).timestamp_war_offset)) as *mut u32)).wrapping_offset((spectral_mode) as isize));
                (params).target_reset_count = ((((*(spectral)).timestamp_war).target_reset_count) as u32);
                if (((((is_ch_width_160_or_80p80((*((((&raw mut (*(spectral)).ch_width)) as *mut u32)).wrapping_offset((spectral_mode) as isize)))) as i32)) != 0) && (((((*((((&raw mut ((*(spectral)).rparams).fragmentation_160)) as *mut bool)).wrapping_offset((spectral_mode) as isize))) as i32)) != 0)) {
                    ret = target_if_160mhz_delivery_state_change(spectral, spectral_mode, ((detector_id) as u8));
                    if ((ret) != ((0 as u32))) {
                        break '__lbl_fail;
                    }
                }
                (params).rssi = rssi;
                vdev = target_if_spectral_get_vdev(spectral, spectral_mode);
                if (!(!(vdev).is_null())) {
                    __qdf_trace_noop((((86 as i32)) as u32), ((b"First vdev is NULL\0".as_ptr()) as *const u8));
                    reset_160mhz_delivery_state_machine(spectral, spectral_mode);
                    return ((1 as i32)).wrapping_neg();
                }
                vdev_rxchainmask = wlan_vdev_mlme_get_rxchainmask(vdev);
                if ((((vdev_rxchainmask) as i32)) == ((0 as i32))) {
                    qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Vdev rxchainmask is zero.\0".as_ptr()) as *const u8), ((b"target_if_consume_spectral_report_gen3\0".as_ptr()) as *const u8));
                    break '__lbl_fail;
                }
                wlan_objmgr_vdev_release_ref(vdev, (((27 as i32)) as u32));
                chn_idx_lowest_enabled = ((target_if_spectral_get_lowest_chn_idx(vdev_rxchainmask)) as i8);
                if ((((chn_idx_lowest_enabled) as i32)) >= ((8 as i32))) {
                    qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid chain index, detector id = %u\0".as_ptr()) as *const u8), ((b"target_if_consume_spectral_report_gen3\0".as_ptr()) as *const u8), detector_id);
                    break '__lbl_fail;
                }
                (params).max_mag = (((*(p_sfft)).fft_peak_mag) as u16);
                (params).freq = (((((*(p_sops)).get_current_channel).unwrap_unchecked())(((spectral) as *mut core::ffi::c_void), spectral_mode)) as u16);
                (params).agile_freq1 = (((((*((((&raw mut (*(spectral)).params)) as *mut spectral_config)).wrapping_offset(((1 as i32)) as isize))).ss_frequency).cfreq1) as u16);
                (params).agile_freq2 = (((((*((((&raw mut (*(spectral)).params)) as *mut spectral_config)).wrapping_offset(((1 as i32)) as isize))).ss_frequency).cfreq2) as u16);
                (params).noise_floor = (((*((((&raw mut (*(report)).noisefloor)) as *mut i32)).wrapping_offset((chn_idx_lowest_enabled) as isize))) as i16);
                temp = (((p_fft_report) as *mut u8)).wrapping_offset(((24 as u64)) as isize);
                if (((((is_ch_width_160_or_80p80((*((((&raw mut (*(spectral)).ch_width)) as *mut u32)).wrapping_offset((spectral_mode) as isize)))) as i32)) != 0) && ((!((*((((&raw mut ((*(spectral)).rparams).fragmentation_160)) as *mut bool)).wrapping_offset((spectral_mode) as isize)))))) {
                    if (!(!((*(spectral)).pdev_obj).is_null())) {
                        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is null\0".as_ptr()) as *const u8), ((b"target_if_consume_spectral_report_gen3\0".as_ptr()) as *const u8));
                        break '__lbl_fail;
                    }
                    psoc = wlan_pdev_get_psoc((*(spectral)).pdev_obj);
                    if (!(!(psoc).is_null())) {
                        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_if_consume_spectral_report_gen3\0".as_ptr()) as *const u8));
                        break '__lbl_fail;
                    }
                    (params).agc_total_gain_sec80 = (sscan_report_fields).sscan_agc_total_gain;
                    (params).gainchange_sec80 = (sscan_report_fields).sscan_gainchange;
                    (params).raw_timestamp_sec80 = (*(p_sfft)).timestamp;
                    (params).rssi_sec80 = rssi;
                    (params).noise_floor_sec80 = (((*((((&raw mut (*(report)).noisefloor)) as *mut i32)).wrapping_offset((chn_idx_lowest_enabled) as isize))) as i16);
                    (params).max_mag_sec80 = (((*(p_sfft)).fft_peak_mag) as u16);
                    (params).datalen = ((((fft_hdr_length).wrapping_mul((2 as i32)))) as u16);
                    (params).datalen_sec80 = ((((fft_hdr_length).wrapping_mul((2 as i32)))) as u16);
                    marker = (((((((&raw mut ((*(spectral)).rparams).marker)) as *mut spectral_fft_bin_markers_160_165mhz)).wrapping_offset((spectral_mode) as isize))) as *mut spectral_fft_bin_markers_160_165mhz);
                    if (!((*(marker)).is_valid)) {
                        break '__lbl_fail_no_print;
                    }
                    (params).bin_pwr_data = (temp).wrapping_offset(((((((*(marker)).start_pri80) as u64)).wrapping_mul(fft_bin_size))) as isize);
                    (params).pwr_count = (((*(marker)).num_pri80) as i32);
                    (params).bin_pwr_data_sec80 = (temp).wrapping_offset(((((((*(marker)).start_sec80) as u64)).wrapping_mul(fft_bin_size))) as isize);
                    (params).pwr_count_sec80 = (((*(marker)).num_sec80) as i32);
                    if (((((*((((&raw mut (*(spectral)).ch_width)) as *mut u32)).wrapping_offset((spectral_mode) as isize))) == ((((4 as i32)) as u32)))) && ((((wlan_psoc_nif_fw_ext_cap_get(psoc, (((1048576 as i32)) as u32))) as i32)) != 0)) {
                        (params).bin_pwr_data_5mhz = (temp).wrapping_offset(((((((*(marker)).start_5mhz) as u64)).wrapping_mul(fft_bin_size))) as isize);
                        (params).pwr_count_5mhz = (((*(marker)).num_5mhz) as i32);
                    }
                } else {
                    (params).bin_pwr_data = temp;
                    (params).pwr_count = ((fft_bin_count) as i32);
                    (params).datalen = ((((fft_hdr_length).wrapping_mul((4 as i32)))) as u16);
                }
                if ((*(p_sops)).byte_swap_fft_bins).is_some() {
                    ret = (((*(p_sops)).byte_swap_fft_bins).unwrap_unchecked())((((((&raw mut (*(spectral)).rparams)) as *mut spectral_report_params)) as *const spectral_report_params), ((temp) as *mut core::ffi::c_void), fft_bin_count);
                    if (((0 as u32)) != (ret)) {
                        { static mut __last_ticks__22: u64 = 0 as u64;
let mut __ticks__23: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__24: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__22).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__23))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Byte-swap on the FFT bins failed\0".as_ptr()) as *const u8), ((b"target_if_consume_spectral_report_gen3\0".as_ptr()) as *const u8));
    __last_ticks__22 = __ticks__23;
    rate_limited__24 = ((0 as i32)) != 0;
}
rate_limited__24 };
                        break '__lbl_fail;
                    }
                }
                if (((spectral_debug_level) & ((5120 as i32)))) != 0 {
                    target_if_dump_fft_report_gen3(spectral, spectral_mode, p_fft_report, p_sfft);
                }
                target_if_spectral_verify_ts(spectral, (*(report)).data, (params).tstamp);
            } else {
                if is_secondaryseg_expected(spectral, spectral_mode) {
                    rssi = (((((((sscan_report_fields).inband_pwr_db) as i32)) >> (((1 as i32)) as u32))) as i8);
                    (params).agc_total_gain_sec80 = (sscan_report_fields).sscan_agc_total_gain;
                    (params).gainchange_sec80 = (sscan_report_fields).sscan_gainchange;
                    (params).pri80ind_sec80 = (sscan_report_fields).sscan_pri80;
                    if ((target_if_verify_sig_and_tag_gen3(spectral, data, (((3 as i32)) as u8))) != ((0 as i32))) {
                        { static mut __last_ticks__25: u64 = 0 as u64;
let mut __ticks__26: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__27: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__25).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__26))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unexpected tag/sig in sfft, detid= %u\0".as_ptr()) as *const u8), ((b"target_if_consume_spectral_report_gen3\0".as_ptr()) as *const u8), detector_id);
    __last_ticks__25 = __ticks__26;
    rate_limited__27 = ((0 as i32)) != 0;
}
rate_limited__27 };
                        break '__lbl_fail;
                    }
                    p_fft_report = ((data) as *mut spectral_phyerr_fft_report_gen3);
                    fft_hdr_length = ((((((core::ptr::read_unaligned(((&raw mut (*(p_fft_report)).fft_hdr_lts)) as *const u32)) & ((((65535 as i32)) as u32)))).wrapping_mul((((4 as i32)) as u32)))) as i32);
                    if ((fft_hdr_length) < ((16 as i32))) {
                        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Wrong TLV length %u, detector id = %u\0".as_ptr()) as *const u8), ((b"target_if_consume_spectral_report_gen3\0".as_ptr()) as *const u8), fft_hdr_length, detector_id);
                        break '__lbl_fail;
                    }
                    report_len = ((fft_hdr_length).wrapping_add((8 as i32)));
                    target_if_process_sfft_report_gen3(p_fft_report, p_sfft, (((&raw mut (*(spectral)).rparams)) as *mut spectral_report_params));
                    if ((detector_id) != ((*(p_sfft)).fft_detector_id)) {
                        { static mut __last_ticks__28: u64 = 0 as u64;
let mut __ticks__29: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__30: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__28).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__29))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Different detid in ssummary(%u) and sfft(%u)\0".as_ptr()) as *const u8), ((b"target_if_consume_spectral_report_gen3\0".as_ptr()) as *const u8), detector_id, (*(p_sfft)).fft_detector_id);
    __last_ticks__28 = __ticks__29;
    rate_limited__30 = ((0 as i32)) != 0;
}
rate_limited__30 };
                        break '__lbl_fail;
                    }
                    if ((detector_id) > (((((*(spectral)).rparams).num_spectral_detectors) as u32))) {
                        { let __lp = ((&raw mut ((*(spectral)).diag_stats).spectral_invalid_detector_id)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid detector id %u, expected is 1\0".as_ptr()) as *const u8), ((b"target_if_consume_spectral_report_gen3\0".as_ptr()) as *const u8), detector_id);
                        break '__lbl_fail;
                    }
                    (params).smode = spectral_mode;
                    fft_bin_count = target_if_spectral_get_bin_count_after_len_adj(((((fft_hdr_length).wrapping_sub(((((*(spectral)).rparams).fft_report_hdr_len) as i32)))) as u64), ((((*((((&raw mut (*(spectral)).params)) as *mut spectral_config)).wrapping_offset((spectral_mode) as isize))).ss_rpt_mode) as u8), (((&raw mut (*(spectral)).len_adj_swar)) as *mut spectral_fft_bin_len_adj_swar), (((&raw mut (fft_bin_size))) as *mut u64));
                    (params).raw_timestamp_sec80 = (*(p_sfft)).timestamp;
                    if (((((is_ch_width_160_or_80p80((*((((&raw mut (*(spectral)).ch_width)) as *mut u32)).wrapping_offset((spectral_mode) as isize)))) as i32)) != 0) && (((((*((((&raw mut ((*(spectral)).rparams).fragmentation_160)) as *mut bool)).wrapping_offset((spectral_mode) as isize))) as i32)) != 0)) {
                        ret = target_if_160mhz_delivery_state_change(spectral, spectral_mode, ((detector_id) as u8));
                        if ((ret) != ((0 as u32))) {
                            break '__lbl_fail;
                        }
                    }
                    (params).rssi_sec80 = rssi;
                    vdev = target_if_spectral_get_vdev(spectral, spectral_mode);
                    if (!(!(vdev).is_null())) {
                        qdf_trace_msg((((86 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: First vdev is NULL\0".as_ptr()) as *const u8), ((b"target_if_consume_spectral_report_gen3\0".as_ptr()) as *const u8));
                        reset_160mhz_delivery_state_machine(spectral, spectral_mode);
                        return ((1 as i32)).wrapping_neg();
                    }
                    vdev_rxchainmask = wlan_vdev_mlme_get_rxchainmask(vdev);
                    if ((((vdev_rxchainmask) as i32)) == ((0 as i32))) {
                        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Vdev rxchainmask is zero.\0".as_ptr()) as *const u8), ((b"target_if_consume_spectral_report_gen3\0".as_ptr()) as *const u8));
                        break '__lbl_fail;
                    }
                    wlan_objmgr_vdev_release_ref(vdev, (((27 as i32)) as u32));
                    chn_idx_lowest_enabled = ((target_if_spectral_get_lowest_chn_idx(vdev_rxchainmask)) as i8);
                    if ((((chn_idx_lowest_enabled) as i32)) >= ((8 as i32))) {
                        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid chain index\0".as_ptr()) as *const u8), ((b"target_if_consume_spectral_report_gen3\0".as_ptr()) as *const u8));
                        break '__lbl_fail;
                    }
                    (params).noise_floor_sec80 = (((*((((&raw mut (*(report)).noisefloor)) as *mut i32)).wrapping_offset((chn_idx_lowest_enabled) as isize))) as i16);
                    (params).max_mag_sec80 = (((*(p_sfft)).fft_peak_mag) as u16);
                    (params).datalen_sec80 = ((((fft_hdr_length).wrapping_mul((4 as i32)))) as u16);
                    (params).pwr_count_sec80 = ((fft_bin_count) as i32);
                    (params).bin_pwr_data_sec80 = (((p_fft_report) as *mut u8)).wrapping_offset(((24 as u64)) as isize);
                    if ((*(p_sops)).byte_swap_fft_bins).is_some() {
                        ret = (((*(p_sops)).byte_swap_fft_bins).unwrap_unchecked())((((((&raw mut (*(spectral)).rparams)) as *mut spectral_report_params)) as *const spectral_report_params), (((params).bin_pwr_data_sec80) as *mut core::ffi::c_void), fft_bin_count);
                        if (((0 as u32)) != (ret)) {
                            { static mut __last_ticks__31: u64 = 0 as u64;
let mut __ticks__32: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__33: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__31).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__32))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Byte-swap on the FFT bins failed\0".as_ptr()) as *const u8), ((b"target_if_consume_spectral_report_gen3\0".as_ptr()) as *const u8));
    __last_ticks__31 = __ticks__32;
    rate_limited__33 = ((0 as i32)) != 0;
}
rate_limited__33 };
                            break '__lbl_fail;
                        }
                    }
                    if (((spectral_debug_level) & ((5120 as i32)))) != 0 {
                        target_if_dump_fft_report_gen3(spectral, spectral_mode, p_fft_report, p_sfft);
                    }
                } else {
                    qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Spectral state machine in undefined state\0".as_ptr()) as *const u8), ((b"target_if_consume_spectral_report_gen3\0".as_ptr()) as *const u8));
                    break '__lbl_fail;
                }
            }
            target_if_spectral_check_buffer_poisoning(spectral, report, ((fft_bin_count) as i32), spectral_mode);
            qdf_mem_copy((((((&raw mut (params).classifier_params)) as *mut spectral_classifier_params)) as *mut core::ffi::c_void), (((((&raw mut (*(spectral)).classifier_params)) as *mut spectral_classifier_params)) as *const core::ffi::c_void), (((20u64)) as u32));
            target_if_spectral_log_SAMP_param((((&raw mut (params))) as *mut target_if_samp_msg_params));
            target_if_spectral_create_samp_msg(spectral, (((&raw mut (params))) as *mut target_if_samp_msg_params));
            return (0 as i32);
        } // label: fail
        { static mut __last_ticks__34: u64 = 0 as u64;
let mut __ticks__35: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__36: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__34).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__35))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Error while processing Spectral report\0".as_ptr()) as *const u8), ((b"target_if_consume_spectral_report_gen3\0".as_ptr()) as *const u8));
    __last_ticks__34 = __ticks__35;
    rate_limited__36 = ((0 as i32)) != 0;
}
rate_limited__36 };
    } // label: fail_no_print
    if ((spectral_mode) != ((((255 as i32)) as u32))) {
        reset_160mhz_delivery_state_machine(spectral, spectral_mode);
    }
    return ((1 as i32)).wrapping_neg();
    0 as i32
}

// source line 4175
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_spectral_process_report_gen3(mut pdev: *mut wlan_objmgr_pdev, mut buf: *mut core::ffi::c_void) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut payload: *mut direct_buf_rx_data = ((buf) as *mut direct_buf_rx_data);
    let mut spectral: *mut target_if_spectral = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_if_spectral);
    let mut report: spectral_report = { let mut __init: spectral_report = core::mem::zeroed();
__init.data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
__init };
    let mut samp_msg_index: i32 = 0 as i32;
    let mut spectral_dp_stats: *mut spectral_data_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spectral_data_stats);
    spectral = get_target_if_spectral_handle_from_pdev(pdev);
    if (!(!(spectral).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Spectral target object is null\0".as_ptr()) as *const u8), ((b"target_if_spectral_process_report_gen3\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    spectral_dp_stats = (((&raw mut (*(spectral)).data_stats)) as *mut spectral_data_stats);
    { let __lp = ((&raw mut (*(spectral_dp_stats)).spectral_rx_events)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    (report).data = (((*(payload)).vaddr) as *mut u8);
    if (*(payload)).meta_data_valid {
        qdf_mem_copy((((((&raw mut (report).noisefloor)) as *mut i32)) as *mut core::ffi::c_void), (((((&raw mut ((*(payload)).meta_data).noisefloor)) as *mut i32)) as *const core::ffi::c_void), (({ let mut __UNIQUE_ID_x__1180: u64 = (32u64);
let mut __UNIQUE_ID_y__1181: u64 = (32u64);
{
    {
    }
}
(if ((__UNIQUE_ID_x__1180) < (__UNIQUE_ID_y__1181)) { __UNIQUE_ID_x__1180 } else { __UNIQUE_ID_y__1181 }) }) as u32));
        (report).reset_delay = ((*(payload)).meta_data).reset_delay;
        (report).cfreq1 = ((*(payload)).meta_data).cfreq1;
        (report).cfreq2 = ((*(payload)).meta_data).cfreq2;
        (report).ch_width = ((*(payload)).meta_data).ch_width;
    }
    if (((spectral_debug_level) & ((5120 as i32)))) != 0 {
        __qdf_trace_noop((((86 as i32)) as u32), ((b"Printing the spectral phyerr buffer for debug\0".as_ptr()) as *const u8));
        __qdf_trace_noop((((86 as i32)) as u32), ((b"Datalength of buffer = 0x%zx(%zd) bufptr = 0x%pK\0".as_ptr()) as *const u8), (*(payload)).dbr_len, (*(payload)).dbr_len, (*(payload)).vaddr);
        target_if_spectral_hexdump((((*(payload)).vaddr) as *mut u8), (1024 as i32));
    }
    samp_msg_index = (*(spectral)).spectral_sent_msg;
    ret = target_if_consume_spectral_report_gen3(spectral, (((&raw mut (report))) as *mut spectral_report));
    if (((((spectral_debug_level) & ((4096 as i32)))) != 0) && (((((ret) != ((0 as i32)))) || ((((*(spectral)).spectral_sent_msg) == (((samp_msg_index).wrapping_add((1 as i32))))))))) {
        spectral_debug_level = (256 as i32);
    }
    return ret;
}

