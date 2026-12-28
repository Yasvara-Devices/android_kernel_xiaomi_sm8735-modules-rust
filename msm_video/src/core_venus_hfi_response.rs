// ===========================================================================
// LAYER 1: Module Core Logic — venus_hfi_response
// Source: qcom/opensource/video-driver/driver/vidc/src/venus_hfi_response.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 44
#[unsafe(no_mangle)]
pub unsafe extern "C" fn print_psc_properties(mut str: *const u8, mut inst: *mut msm_vidc_inst, mut subsc_params: msm_vidc_subscription_params) {
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: width %d, height %d, crop offsets[0] %#x, crop offsets[1] %#x, bit depth %#x, coded frames %d fw min count %d, poc %d, color info %d, profile %d, level %d, tier %d, fg present %d, sb enabled %d, max_num_reorder_frames %d, max_dec_frame_buffering_count %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), str, (((((subsc_params).bitstream_resolution) & ((4294901760 as u32)))) >> (((16 as i32)) as u32)), (((subsc_params).bitstream_resolution) & ((((65535 as i32)) as u32))), (*((((&raw mut (subsc_params).crop_offsets)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (subsc_params).crop_offsets)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (subsc_params).bit_depth, (subsc_params).coded_frames, (subsc_params).fw_min_count, (subsc_params).pic_order_cnt, (subsc_params).color_info, (subsc_params).profile, (subsc_params).level, (subsc_params).tier, (subsc_params).av1_film_grain_present, (subsc_params).av1_super_block_enabled, (((subsc_params).max_num_reorder_frames) >> (((16 as i32)) as u32)), (((subsc_params).max_num_reorder_frames) & ((((255 as i32)) as u32)))) };
        }
    }
}

// source line 61
unsafe extern "C" fn print_sfr_message(mut core: *mut msm_vidc_core) {
    let mut vsfr: *mut msm_vidc_sfr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_sfr);
    let mut vsfr_size: u32 = (0 as u32);
    let mut p: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    vsfr = ((((*(core)).sfr).align_virtual_addr) as *mut msm_vidc_sfr);
    if !(vsfr).is_null() {
        if (((*(vsfr)).buf_size) != (((*(core)).sfr).mem_size)) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Invalid SFR buf size %d actual %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), (*(vsfr)).buf_size, ((*(core)).sfr).mem_size) };
                }
            }
            return;
        }
        vsfr_size = ((((((((*(core)).sfr).mem_size) as u64)).wrapping_sub((4u64)))) as u32);
        p = memchr((((((&raw mut (*(vsfr)).rg_data)) as *mut u8)) as *const core::ffi::c_void), (0 as i32), ((vsfr_size) as u64));
        if ((p) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
            (*((((&raw mut (*(vsfr)).rg_data)) as *mut u8)).wrapping_offset((((vsfr_size).wrapping_sub((((1 as i32)) as u32)))) as isize)) = (0 as u8);
        }
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: SFR Message from FW: %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), (((&raw mut (*(vsfr)).rg_data)) as *mut u8)) };
            }
        }
    }
}

// source line 84
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vidc_port_from_hfi(mut inst: *mut msm_vidc_inst, mut hfi_port: u32) -> u32 {
    let mut port: u32 = (((5 as i32)) as u32);
    if is_decode_session(inst) {
        match ((hfi_port) as i128) {
            1 => '__kf_sw_1: {
                port = (0 as u32);
                break '__kf_sw_1;
            },
            2 => '__kf_sw_1: {
                port = (((1 as i32)) as u32);
                break '__kf_sw_1;
            },
            0 => '__kf_sw_1: {
                port = (((4 as i32)) as u32);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid hfi port type %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"vidc_port_from_hfi\0".as_ptr()) as *const u8), hfi_port) };
                    }
                }
                break '__kf_sw_1;
            },
        }
    } else {
        if is_encode_session(inst) {
            match ((hfi_port) as i128) {
                2 => '__kf_sw_2: {
                    port = (0 as u32);
                    break '__kf_sw_2;
                },
                1 => '__kf_sw_2: {
                    port = (((1 as i32)) as u32);
                    break '__kf_sw_2;
                },
                0 => '__kf_sw_2: {
                    port = (((4 as i32)) as u32);
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    {
                        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid hfi port type %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"vidc_port_from_hfi\0".as_ptr()) as *const u8), hfi_port) };
                        }
                    }
                    break '__kf_sw_2;
                },
            }
        } else {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid domain %#x\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"vidc_port_from_hfi\0".as_ptr()) as *const u8), (*(inst)).domain) };
                }
            }
        }
    }
    return port;
}

// source line 129
#[unsafe(no_mangle)]
pub unsafe extern "C" fn is_valid_hfi_port(mut inst: *mut msm_vidc_inst, mut port: u32, mut buffer_type: u32, mut func: *const u8) -> bool {
    '__lbl_invalid: {
        if ((((((port) == ((0 as u32)))) && (((buffer_type) != ((((9 as i32)) as u32)))))) && (((buffer_type) != ((((12 as i32)) as u32))))) {
            break '__lbl_invalid;
        }
        if ((((port) != ((((1 as i32)) as u32)))) && (((port) != ((((2 as i32)) as u32))))) {
            break '__lbl_invalid;
        }
        return ((1 as i32)) != 0;
    } // label: invalid
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid port %#x buffer_type %u\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), func, port, buffer_type) };
        }
    }
    return ((0 as i32)) != 0;
    false
}

// source line 148
#[unsafe(no_mangle)]
pub unsafe extern "C" fn is_valid_hfi_buffer_type(mut inst: *mut msm_vidc_inst, mut buffer_type: u32, mut func: *const u8) -> bool {
    if ((((((((((((((((((((((((buffer_type) != ((((1 as i32)) as u32)))) && (((buffer_type) != ((((2 as i32)) as u32)))))) && (((buffer_type) != ((((3 as i32)) as u32)))))) && (((buffer_type) != ((((7 as i32)) as u32)))))) && (((buffer_type) != ((((9 as i32)) as u32)))))) && (((buffer_type) != ((((10 as i32)) as u32)))))) && (((buffer_type) != ((((11 as i32)) as u32)))))) && (((buffer_type) != ((((8 as i32)) as u32)))))) && (((buffer_type) != ((((6 as i32)) as u32)))))) && (((buffer_type) != ((((12 as i32)) as u32)))))) && (((buffer_type) != ((((13 as i32)) as u32)))))) && (((buffer_type) != ((((5 as i32)) as u32))))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid buffer type %#x\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), func, buffer_type) };
            }
        }
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 170
#[unsafe(no_mangle)]
pub unsafe extern "C" fn validate_packet(mut response_pkt: *mut u8, mut core_resp_pkt: *mut u8, mut core_resp_pkt_size: u32, mut func: *const u8) -> i32 {
    let mut response_limit: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut response_pkt_size: u32 = (0 as u32);
    if (((((!(!(response_pkt).is_null()))) || ((!(!(core_resp_pkt).is_null()))))) || ((!((core_resp_pkt_size) != 0)))) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), func) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    response_limit = (core_resp_pkt).wrapping_offset((core_resp_pkt_size) as isize);
    if ((((response_pkt) < (core_resp_pkt))) || (((response_pkt) > (response_limit)))) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid packet address\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), func) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    response_pkt_size = (*(((response_pkt) as *mut u32)));
    if (!((response_pkt_size) != 0)) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: response packet size cannot be zero\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), func) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((((response_pkt_size) as u64)) < ((32u64))) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid packet size %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), func, response_pkt_size) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (((response_pkt).wrapping_offset((response_pkt_size) as isize)) > (response_limit)) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid packet size %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), func, response_pkt_size) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 208
#[unsafe(no_mangle)]
pub unsafe extern "C" fn validate_hdr_packet(mut core: *mut msm_vidc_core, mut hdr: *mut hfi_header, mut function: *const u8) -> i32 {
    let mut packet: *mut hfi_packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_packet);
    let mut pkt: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    if (((((*(hdr)).size) as u64)) < ((64 as u64))) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid header size %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"validate_hdr_packet\0".as_ptr()) as *const u8), (*(hdr)).size) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    pkt = (((hdr) as *mut u8)).wrapping_offset(((32u64)) as isize);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(hdr)).num_packets))) { break '__kf_loop_1; }
            packet = ((pkt) as *mut hfi_packet);
            rc = validate_packet(pkt, (*(core)).response_packet, (*(core)).packet_size, function);
            if (rc) != 0 {
                return rc;
            }
            { let __old = pkt; let __nv = __old.wrapping_offset(((*(packet)).size) as isize); pkt = __nv; __nv };
        }
    }
    return (0 as i32);
}

// source line 235
unsafe extern "C" fn check_for_packet_payload(mut inst: *mut msm_vidc_inst, mut pkt: *mut hfi_packet, mut func: *const u8) -> bool {
    let mut payload_size: u32 = (0 as u32);
    if (((*(pkt)).payload_info) == ((0 as u32))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: no playload available for packet %#x\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), func, (*(pkt)).r#type) };
            }
        }
        return ((0 as i32)) != 0;
    }
    match (((*(pkt)).payload_info) as i128) {
        1 | 2 | 8 | 9 | 10 => '__kf_sw_1: {
            payload_size = (((4 as i32)) as u32);
            break '__kf_sw_1;
        },
        3 | 4 | 13 => '__kf_sw_1: {
            payload_size = (((8 as i32)) as u32);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            if (((*(pkt)).r#type) == ((((16777225 as i32)) as u32))) {
                payload_size = (((64u64)) as u32);
            }
            break '__kf_sw_1;
        },
        6 | 7 => '__kf_sw_1: {
            payload_size = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        11 | 12 => '__kf_sw_1: {
            payload_size = (((4u64)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: unsupported payload_info %#x for packet %#x\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), func, (*(pkt)).payload_info, (*(pkt)).r#type) };
                }
            }
            return ((0 as i32)) != 0;
        },
    }
    if (((((*(pkt)).size) as u64)) < ((((32u64)).wrapping_add(((payload_size) as u64))))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid payload size %u payload type %#x for packet %#x\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), func, (*(pkt)).size, (*(pkt)).payload_info, (*(pkt)).r#type) };
            }
        }
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 290
unsafe extern "C" fn handle_session_last_flag_info(mut inst: *mut msm_vidc_inst, mut pkt: *mut hfi_packet) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (((*(pkt)).r#type) == ((((100663303 as i32)) as u32))) {
        if msm_vidc_allow_psc_last_flag(inst) {
            rc = msm_vidc_process_psc_last_flag(inst);
        } else {
            rc = ((22 as i32)).wrapping_neg();
        }
    } else {
        if (((*(pkt)).r#type) == ((((100663302 as i32)) as u32))) {
            if msm_vidc_allow_drain_last_flag(inst) {
                rc = msm_vidc_process_drain_last_flag(inst);
            } else {
                rc = ((22 as i32)).wrapping_neg();
            }
        } else {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid packet type %#x\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"handle_session_last_flag_info\0".as_ptr()) as *const u8), (*(pkt)).r#type) };
                }
            }
        }
    }
    if (rc) != 0 {
        msm_vidc_change_state(inst, (((5 as i32)) as u32), ((b"handle_session_last_flag_info\0".as_ptr()) as *const u8));
    }
    return rc;
}

// source line 316
unsafe extern "C" fn handle_session_info(mut inst: *mut msm_vidc_inst, mut pkt: *mut hfi_packet) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut info: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    match (((*(pkt)).r#type) as i128) {
        100663297 => '__kf_sw_1: {
            info = ((b"unsupported\0".as_ptr()) as *mut u8);
            break '__kf_sw_1;
        },
        100663298 => '__kf_sw_1: {
            info = ((b"data corrupt\0".as_ptr()) as *mut u8);
            ((*(inst)).hfi_frame_info).data_corrupt = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        100663300 => '__kf_sw_1: {
            info = ((b"buffer overflow\0".as_ptr()) as *mut u8);
            ((*(inst)).hfi_frame_info).overflow = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        100663304 => '__kf_sw_1: {
            info = ((b"synx v2 fence error\0".as_ptr()) as *mut u8);
            ((*(inst)).hfi_frame_info).fence_error = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        100663302 => '__kf_sw_1: {
            info = ((b"drain last flag\0".as_ptr()) as *mut u8);
            rc = handle_session_last_flag_info(inst, pkt);
            break '__kf_sw_1;
        },
        100663303 => '__kf_sw_1: {
            info = ((b"drc last flag\0".as_ptr()) as *mut u8);
            rc = handle_session_last_flag_info(inst, pkt);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            info = ((b"unknown\0".as_ptr()) as *mut u8);
            break '__kf_sw_1;
        },
    }
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: session info (%#x): %s\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), (*(pkt)).r#type, info) };
        }
    }
    return rc;
}

// source line 356
unsafe extern "C" fn handle_session_error(mut inst: *mut msm_vidc_inst, mut pkt: *mut hfi_packet) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut error: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    match (((*(pkt)).r#type) as i128) {
        67108866 => '__kf_sw_1: {
            error = ((b"exceeded max sessions\0".as_ptr()) as *mut u8);
            break '__kf_sw_1;
        },
        67108865 => '__kf_sw_1: {
            error = ((b"unknown session id\0".as_ptr()) as *mut u8);
            break '__kf_sw_1;
        },
        67108868 => '__kf_sw_1: {
            error = ((b"invalid operation for current state\0".as_ptr()) as *mut u8);
            break '__kf_sw_1;
        },
        67108869 => '__kf_sw_1: {
            error = ((b"insufficient resources\0".as_ptr()) as *mut u8);
            break '__kf_sw_1;
        },
        67108870 => '__kf_sw_1: {
            error = ((b"internal buffers not set\0".as_ptr()) as *mut u8);
            break '__kf_sw_1;
        },
        67108867 => '__kf_sw_1: {
            error = ((b"fatal error\0".as_ptr()) as *mut u8);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            error = ((b"unknown\0".as_ptr()) as *mut u8);
            break '__kf_sw_1;
        },
    }
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: session error received %#x: %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"handle_session_error\0".as_ptr()) as *const u8), (*(pkt)).r#type, error) };
        }
    }
    rc = msm_vidc_change_state(inst, (((5 as i32)) as u32), ((b"handle_session_error\0".as_ptr()) as *const u8));
    return rc;
}

// source line 393
#[unsafe(no_mangle)]
pub unsafe extern "C" fn handle_system_error(mut core: *mut msm_vidc_core, mut pkt: *mut hfi_packet) -> i32 {
    let mut bug_on: bool = ((0 as i32)) != 0;
    {
        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: system error received\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"handle_system_error\0".as_ptr()) as *const u8)) };
        }
    }
    print_sfr_message(core);
    if !(pkt).is_null() {
        if (((*(pkt)).r#type) == ((((83886083 as i32)) as u32))) {
            bug_on = (!((!((((msm_vidc_enable_bugon) & ((((1 as i32)) as u32)))) != 0))));
        } else {
            if (((*(pkt)).r#type) == ((((83886082 as i32)) as u32))) {
                bug_on = (!((!((((msm_vidc_enable_bugon) & ((((2 as i32)) as u32)))) != 0))));
                venus_hfi_noc_error_info(core);
            } else {
                if (((*(pkt)).r#type) == ((((83886081 as i32)) as u32))) {
                    bug_on = (!((!((((msm_vidc_enable_bugon) & ((((4 as i32)) as u32)))) != 0))));
                }
            }
        }
        if bug_on {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: force bugon for type %#x\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"handle_system_error\0".as_ptr()) as *const u8), (*(pkt)).r#type) };
                }
            }
            {
                {
                    {
                        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: bug on\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8)) };
                        }
                    }
                    {
                        {
                            __kabi_asm_msm_video_venus_hfi_response_12();
                            {
                                {
                                }
                                core::hint::unreachable_unchecked();
                            }
                        }
                    }
                }
            }
        }
    }
    core_lock(core, ((b"handle_system_error\0".as_ptr()) as *const u8));
    msm_vidc_change_core_state(core, (((3 as i32)) as u32), ((b"handle_system_error\0".as_ptr()) as *const u8));
    msm_vidc_core_deinit_locked(core, ((1 as i32)) != 0);
    core_unlock(core, ((b"handle_system_error\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 425
unsafe extern "C" fn handle_system_init(mut core: *mut msm_vidc_core, mut pkt: *mut hfi_packet) -> i32 {
    '__lbl_unlock: {
        if (!(((((*(pkt)).flags) & ((((1 as i32)) as u32)))) != 0)) {
            {
                if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: unhandled. flags=%d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"handle_system_init\0".as_ptr()) as *const u8), (*(pkt)).flags) };
                }
            }
            return (0 as i32);
        }
        core_lock(core, ((b"handle_system_init\0".as_ptr()) as *const u8));
        if (((*(pkt)).packet_id) != ((*(core)).sys_init_id)) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid pkt id %u, expected %u\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"handle_system_init\0".as_ptr()) as *const u8), (*(pkt)).packet_id, (*(core)).sys_init_id) };
                }
            }
            break '__lbl_unlock;
        }
        msm_vidc_change_core_state(core, (((2 as i32)) as u32), ((b"handle_system_init\0".as_ptr()) as *const u8));
        {
            if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: successful\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"handle_system_init\0".as_ptr()) as *const u8)) };
            }
        }
    } // label: unlock
    core_unlock(core, ((b"handle_system_init\0".as_ptr()) as *const u8));
    return (0 as i32);
    0 as i32
}

// source line 448
unsafe extern "C" fn handle_session_open(mut inst: *mut msm_vidc_inst, mut pkt: *mut hfi_packet) -> i32 {
    if ((((*(pkt)).flags) & ((((1 as i32)) as u32)))) != 0 {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: successful\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"handle_session_open\0".as_ptr()) as *const u8)) };
        }
    }
    return (0 as i32);
}

// source line 457
unsafe extern "C" fn handle_session_close(mut inst: *mut msm_vidc_inst, mut pkt: *mut hfi_packet) -> i32 {
    if ((((*(pkt)).flags) & ((((1 as i32)) as u32)))) != 0 {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: successful\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"handle_session_close\0".as_ptr()) as *const u8)) };
        }
    }
    signal_session_msg_receipt(inst, (((2 as i32)) as u32));
    return (0 as i32);
}

// source line 467
unsafe extern "C" fn handle_session_start(mut inst: *mut msm_vidc_inst, mut pkt: *mut hfi_packet) -> i32 {
    if ((((*(pkt)).flags) & ((((1 as i32)) as u32)))) != 0 {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: successful for port %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"handle_session_start\0".as_ptr()) as *const u8), (*(pkt)).port) };
        }
    }
    return (0 as i32);
}

// source line 476
unsafe extern "C" fn handle_session_stop(mut inst: *mut msm_vidc_inst, mut pkt: *mut hfi_packet) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut signal_type: u32 = ((((1 as i32)).wrapping_neg()) as u32);
    if ((((*(pkt)).flags) & ((((1 as i32)) as u32)))) != 0 {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: successful for port %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"handle_session_stop\0".as_ptr()) as *const u8), (*(pkt)).port) };
        }
    }
    if is_encode_session(inst) {
        if (((*(pkt)).port) == ((((2 as i32)) as u32))) {
            signal_type = (0 as u32);
        } else {
            if (((*(pkt)).port) == ((((1 as i32)) as u32))) {
                signal_type = (((1 as i32)) as u32);
            } else {
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid port: %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"handle_session_stop\0".as_ptr()) as *const u8), (*(pkt)).port) };
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
        }
    } else {
        if is_decode_session(inst) {
            if (((*(pkt)).port) == ((((2 as i32)) as u32))) {
                signal_type = (((1 as i32)) as u32);
            } else {
                if (((*(pkt)).port) == ((((1 as i32)) as u32))) {
                    signal_type = (0 as u32);
                } else {
                    {
                        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid port: %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"handle_session_stop\0".as_ptr()) as *const u8), (*(pkt)).port) };
                        }
                    }
                    return ((22 as i32)).wrapping_neg();
                }
            }
        } else {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid session\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"handle_session_stop\0".as_ptr()) as *const u8)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
    }
    if ((signal_type) != (((((1 as i32)).wrapping_neg()) as u32))) {
        rc = msm_vidc_process_stop_done(inst, signal_type);
        if (rc) != 0 {
            return rc;
        }
    }
    return (0 as i32);
}

// source line 520
unsafe extern "C" fn handle_session_drain(mut inst: *mut msm_vidc_inst, mut pkt: *mut hfi_packet) -> i32 {
    let mut rc: i32 = (0 as i32);
    if ((((*(pkt)).flags) & ((((1 as i32)) as u32)))) != 0 {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: successful\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"handle_session_drain\0".as_ptr()) as *const u8)) };
        }
    }
    rc = msm_vidc_process_drain_done(inst);
    if (rc) != 0 {
        return rc;
    }
    return rc;
}

// source line 535
unsafe extern "C" fn get_driver_buffer_flags(mut inst: *mut msm_vidc_inst, mut hfi_flags: u32) -> i32 {
    let mut driver_flags: u32 = (0 as u32);
    if (((((*(inst)).hfi_frame_info).picture_type) & ((((1 as i32)) as u32)))) != 0 {
        { let __old = driver_flags; let __nv = (__old | ((((8 as i32)) as u32))); driver_flags = __nv; __nv };
    } else {
        if (((((*(inst)).hfi_frame_info).picture_type) & ((((2 as i32)) as u32)))) != 0 {
            { let __old = driver_flags; let __nv = (__old | ((((16 as i32)) as u32))); driver_flags = __nv; __nv };
        } else {
            if (((((*(inst)).hfi_frame_info).picture_type) & ((((4 as i32)) as u32)))) != 0 {
                { let __old = driver_flags; let __nv = (__old | ((((32 as i32)) as u32))); driver_flags = __nv; __nv };
            } else {
                if (((((*(inst)).hfi_frame_info).picture_type) & ((((8 as i32)) as u32)))) != 0 {
                    { let __old = driver_flags; let __nv = (__old | ((((8 as i32)) as u32))); driver_flags = __nv; __nv };
                } else {
                    if (((((*(inst)).hfi_frame_info).picture_type) & ((((16 as i32)) as u32)))) != 0 {
                        { let __old = driver_flags; let __nv = (__old | ((((8 as i32)) as u32))); driver_flags = __nv; __nv };
                    } else {
                        if (((((*(inst)).hfi_frame_info).picture_type) & ((((32 as i32)) as u32)))) != 0 {
                            { let __old = driver_flags; let __nv = (__old | ((((8 as i32)) as u32))); driver_flags = __nv; __nv };
                        }
                    }
                }
            }
        }
    }
    if (((*(inst)).hfi_frame_info).data_corrupt) != 0 {
        { let __old = driver_flags; let __nv = (__old | ((((64 as i32)) as u32))); driver_flags = __nv; __nv };
    }
    if (((*(inst)).hfi_frame_info).overflow) != 0 {
        { let __old = driver_flags; let __nv = (__old | ((((64 as i32)) as u32))); driver_flags = __nv; __nv };
    }
    if (((*(inst)).hfi_frame_info).no_output) != 0 {
        if (((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((16 as i32)) as isize))).value) != 0) && ((!((((hfi_flags) & ((((256 as i32)) as u32)))) != 0)))) {
            { let __old = driver_flags; let __nv = (__old | ((((64 as i32)) as u32))); driver_flags = __nv; __nv };
        }
    }
    if (((*(inst)).hfi_frame_info).subframe_input) != 0 {
        if (((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((16 as i32)) as isize))).value) != 0 {
            { let __old = driver_flags; let __nv = (__old | ((((64 as i32)) as u32))); driver_flags = __nv; __nv };
        }
    }
    if (((hfi_flags) & ((((256 as i32)) as u32)))) != 0 {
        { let __old = driver_flags; let __nv = (__old | ((((16777216 as i32)) as u32))); driver_flags = __nv; __nv };
    }
    if (((((hfi_flags) & ((((268435456 as i32)) as u32)))) != 0) || ((((hfi_flags) & ((((536870912 as i32)) as u32)))) != 0)) {
        { let __old = driver_flags; let __nv = (__old | ((((1048576 as i32)) as u32))); driver_flags = __nv; __nv };
    }
    if (((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((177 as i32)) as isize))).value) != 0 {
        { let __old = driver_flags; let __nv = (__old & ((((!((1048576 as i32)))) as u32))); driver_flags = __nv; __nv };
    }
    return ((driver_flags) as i32);
}

// source line 585
unsafe extern "C" fn handle_read_only_buffer(mut inst: *mut msm_vidc_inst, mut buf: *mut msm_vidc_buffer) -> i32 {
    let mut ro_buf: *mut msm_vidc_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer);
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut found: bool = ((0 as i32)) != 0;
    core = (((*(inst)).core) as *mut msm_vidc_core);
    if (((!(is_decode_session(inst)))) || ((!(is_output_buffer((*(buf)).r#type))))) {
        return (0 as i32);
    }
    if (!(((((*(buf)).attr) & ((((2 as i32)) as u32)))) != 0)) {
        return (0 as i32);
    }
    {
        ro_buf = { {
}
((((((((*((((&raw mut (((*(inst)).buffers).read_only).list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut msm_vidc_buffer = { {
}
(((((((((*(ro_buf)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) }; ro_buf = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(ro_buf)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (((*(inst)).buffers).read_only).list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(ro_buf)).device_addr) == ((*(buf)).device_addr)) {
                found = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    if (!(found)) {
        ro_buf = ((msm_vidc_pool_alloc(inst, (0 as u32))) as *mut msm_vidc_buffer);
        if (!(!(ro_buf).is_null())) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: buffer alloc failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"handle_read_only_buffer\0".as_ptr()) as *const u8)) };
                }
            }
            return ((12 as i32)).wrapping_neg();
        }
        (*(ro_buf)).index = ((((1 as i32)).wrapping_neg()) as u32);
        (*(ro_buf)).inst = inst;
        (*(ro_buf)).r#type = (*(buf)).r#type;
        (*(ro_buf)).fd = (*(buf)).fd;
        (*(ro_buf)).dmabuf = (*(buf)).dmabuf;
        (*(ro_buf)).device_addr = (*(buf)).device_addr;
        (*(ro_buf)).data_offset = (*(buf)).data_offset;
        msm_vidc_buffer::__bf_set_dbuf_get(((ro_buf) as *mut msm_vidc_buffer), msm_vidc_buffer::__bf_get_dbuf_get(((buf) as *const msm_vidc_buffer)));
        msm_vidc_buffer::__bf_set_dbuf_get(((buf) as *mut msm_vidc_buffer), (0 as u32));
        INIT_LIST_HEAD((((&raw mut (*(ro_buf)).list)) as *mut list_head));
        list_add_tail((((&raw mut (*(ro_buf)).list)) as *mut list_head), (((&raw mut (((*(inst)).buffers).read_only).list)) as *mut list_head));
        print_vidc_buffer((((4 as i32)) as u32), ((b"low \0".as_ptr()) as *const u8), ((b"ro buf added\0".as_ptr()) as *const u8), inst, ro_buf);
    } else {
        print_vidc_buffer((((4 as i32)) as u32), ((b"low \0".as_ptr()) as *const u8), ((b"ro buf found\0".as_ptr()) as *const u8), inst, ro_buf);
    }
    { let __lp = ((&raw mut (*(ro_buf)).attr)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u32))); *__lp = __nv; __nv };
    return (0 as i32);
}

// source line 636
unsafe extern "C" fn handle_non_read_only_buffer(mut inst: *mut msm_vidc_inst, mut buffer: *mut hfi_buffer) -> i32 {
    let mut ro_buf: *mut msm_vidc_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer);
    if (((!(is_decode_session(inst)))) || ((((*(buffer)).r#type) != ((((2 as i32)) as u32))))) {
        return (0 as i32);
    }
    if ((((*(buffer)).flags) & ((((16 as i32)) as u32)))) != 0 {
        return (0 as i32);
    }
    {
        ro_buf = { {
}
((((((((*((((&raw mut (((*(inst)).buffers).read_only).list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut msm_vidc_buffer = { {
}
(((((((((*(ro_buf)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) }; ro_buf = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(ro_buf)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (((*(inst)).buffers).read_only).list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(ro_buf)).device_addr) == ((*(buffer)).base_address)) {
                { let __lp = ((&raw mut (*(ro_buf)).attr)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((2 as i32)))) as u32))); *__lp = __nv; __nv };
                break '__kf_loop_1;
            }
        }
    }
    return (0 as i32);
}

// source line 657
unsafe extern "C" fn handle_psc_last_flag_buffer(mut inst: *mut msm_vidc_inst, mut buffer: *mut hfi_buffer) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(((((*(buffer)).flags) & ((((536870912 as i32)) as u32)))) != 0)) {
        return (0 as i32);
    }
    if (!(msm_vidc_allow_psc_last_flag(inst))) {
        return ((22 as i32)).wrapping_neg();
    }
    rc = msm_vidc_process_psc_last_flag(inst);
    if (rc) != 0 {
        return rc;
    }
    return rc;
}

// source line 675
unsafe extern "C" fn handle_drain_last_flag_buffer(mut inst: *mut msm_vidc_inst, mut buffer: *mut hfi_buffer) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(((((*(buffer)).flags) & ((((268435456 as i32)) as u32)))) != 0)) {
        return (0 as i32);
    }
    if (!(msm_vidc_allow_drain_last_flag(inst))) {
        return ((22 as i32)).wrapping_neg();
    }
    rc = msm_vidc_process_drain_last_flag(inst);
    if (rc) != 0 {
        return rc;
    }
    return rc;
}

// source line 693
unsafe extern "C" fn handle_input_buffer(mut inst: *mut msm_vidc_inst, mut buffer: *mut hfi_buffer) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut buffers: *mut msm_vidc_buffers = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffers);
    let mut buf: *mut msm_vidc_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer);
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut frame_size: u32 = 0 as u32;
    let mut batch_size: u32 = 0 as u32;
    let mut found: bool = false;
    core = (((*(inst)).core) as *mut msm_vidc_core);
    buffers = msm_vidc_get_buffers(inst, (((1 as i32)) as u32), ((b"handle_input_buffer\0".as_ptr()) as *const u8));
    if (!(!(buffers).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    found = ((0 as i32)) != 0;
    {
        buf = { {
}
((((((((*((((&raw mut (*(buffers)).list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut msm_vidc_buffer = { {
}
(((((((((*(buf)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) }; buf = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(buf)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(buffers)).list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(buf)).index) == ((*(buffer)).index)) {
                found = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    if (!(found)) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid buffer idx %d addr %#llx data_offset %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"handle_input_buffer\0".as_ptr()) as *const u8), (*(buffer)).index, (*(buffer)).base_address, (*(buffer)).data_offset) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if msm_vidc_is_super_buffer(inst) {
        frame_size = (((if ((((!(core).is_null()) && (!((*(core)).session_ops).is_null()))) && (((*((*(core)).session_ops)).buffer_size).is_some())) { (((*((*(core)).session_ops)).buffer_size).unwrap_unchecked())(inst, (((1 as i32)) as u32)) } else { (0 as i32) })) as u32);
        batch_size = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((104 as i32)) as isize))).value) as u32);
        if (((!((frame_size) != 0))) || ((!((batch_size) != 0)))) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid size: frame %u, batch %u\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"handle_input_buffer\0".as_ptr()) as *const u8), frame_size, batch_size) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        if (({ let __a: u32 = (*(buffer)).addr_offset; let __b: u32 = frame_size; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) < (((batch_size).wrapping_sub((((1 as i32)) as u32))))) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: superframe last buffer not reached: %u, %u, %u\n\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"handle_input_buffer\0".as_ptr()) as *const u8), (*(buffer)).addr_offset, frame_size, batch_size) };
                }
            }
            msm_vidc_remove_buffer_stats(inst, buf, (*(buffer)).timestamp);
            return (0 as i32);
        }
    }
    if (!(((((*(buf)).attr) & ((((8 as i32)) as u32)))) != 0)) {
        print_vidc_buffer((((1 as i32)) as u32), ((b"err \0".as_ptr()) as *const u8), ((b"not queued\0".as_ptr()) as *const u8), inst, buf);
        return (0 as i32);
    }
    if (((((is_decode_session(inst)) as i32)) != 0) && ((((*(inst)).codec) == ((((16 as i32)) as u32))))) {
        if (((*(inst)).hfi_frame_info).av1_tile_rows_columns) != 0 {
            ((*(inst)).power).fw_av1_tile_rows = ((((*(inst)).hfi_frame_info).av1_tile_rows_columns) >> (((16 as i32)) as u32));
            ((*(inst)).power).fw_av1_tile_columns = ((((*(inst)).hfi_frame_info).av1_tile_rows_columns) & ((((65535 as i32)) as u32)));
        }
        if ((*(inst)).hfi_frame_info).av1_non_uniform_tile_spacing {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: av1_non_uniform_tile_spacing %d\n\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"handle_input_buffer\0".as_ptr()) as *const u8), ((((*(inst)).hfi_frame_info).av1_non_uniform_tile_spacing) as i32)) };
            }
        }
    }
    (*(buf)).data_size = (*(buffer)).data_size;
    { let __lp = ((&raw mut (*(buf)).attr)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((8 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(buf)).attr)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((16 as i32)) as u32))); *__lp = __nv; __nv };
    (*(buf)).flags = (0 as u32);
    (*(buf)).flags = ((get_driver_buffer_flags(inst, (*(buffer)).flags)) as u32);
    if (((((is_ts_reorder_allowed(inst)) as i32)) != 0) && ((((*(inst)).hfi_frame_info).no_output) != 0)) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: received no_output buffer. remove timestamp %lld\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"handle_input_buffer\0".as_ptr()) as *const u8), (*(buf)).timestamp) };
            }
        }
        msm_vidc_ts_reorder_remove_timestamp(inst, (*(buf)).timestamp);
    }
    print_vidc_buffer((((2 as i32)) as u32), ((b"high\0".as_ptr()) as *const u8), ((b"dqbuf\0".as_ptr()) as *const u8), inst, buf);
    msm_vidc_update_stats(inst, buf, (((1 as i32)) as u32));
    msm_vidc_remove_buffer_stats(inst, buf, (*(buffer)).timestamp);
    return rc;
}

// source line 781
unsafe extern "C" fn msm_vidc_handle_fence_signal(mut inst: *mut msm_vidc_inst, mut buf: *mut msm_vidc_buffer) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut signal_error: bool = false;
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    '__lbl_signal: {
        rc = (0 as i32);
        signal_error = ((0 as i32)) != 0;
        core = (((*(inst)).core) as *mut msm_vidc_core);
        if ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((55 as i32)) as isize))).value) == ((0 as i64))) {
            return (0 as i32);
        }
        if is_meta_rx_inp_enabled(inst, (((7 as i32)) as u32)) {
            if (!((((*(inst)).hfi_frame_info).fence_id) != 0)) {
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: fence id is not received although fencing is enabled\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_handle_fence_signal\0".as_ptr()) as *const u8)) };
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
        } else {
            if (!((((*(inst)).hfi_frame_info).fence_id) != 0)) {
                return (0 as i32);
            }
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: fence id: %d is received although fencing is not enabled\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_handle_fence_signal\0".as_ptr()) as *const u8), ((*(inst)).hfi_frame_info).fence_id) };
                }
            }
            signal_error = ((1 as i32)) != 0;
            break '__lbl_signal;
        }
        if ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((55 as i32)) as isize))).value) == ((((2 as i32)) as i64))) {
            if (((*(inst)).hfi_frame_info).fence_error) != 0 {
                signal_error = ((1 as i32)) != 0;
            }
        } else {
            if ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((55 as i32)) as isize))).value) == ((((1 as i32)) as i64))) {
                if (!(((*(buf)).data_size) != 0)) {
                    signal_error = ((1 as i32)) != 0;
                }
                if (((*(inst)).hfi_frame_info).fence_error) != 0 {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: fence error info received for SW fence\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_handle_fence_signal\0".as_ptr()) as *const u8)) };
                    }
                }
            } else {
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid fence type\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_handle_fence_signal\0".as_ptr()) as *const u8)) };
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
        }
    } // label: signal
    if signal_error {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: signalling fence error for buf idx %d daddr %#llx\n\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_handle_fence_signal\0".as_ptr()) as *const u8), (*(buf)).index, (*(buf)).device_addr) };
            }
        }
        (if ((((!(core).is_null()) && (!((*(core)).fence_ops).is_null()))) && (((*((*(core)).fence_ops)).fence_destroy).is_some())) { { (((*((*(core)).fence_ops)).fence_destroy).unwrap_unchecked())(inst, ((((*(inst)).hfi_frame_info).fence_id) as u64)); } } else { { (0 as i32); } });
    } else {
        rc = (if ((((!(core).is_null()) && (!((*(core)).fence_ops).is_null()))) && (((*((*(core)).fence_ops)).fence_signal).is_some())) { (((*((*(core)).fence_ops)).fence_signal).unwrap_unchecked())(inst, ((((*(inst)).hfi_frame_info).fence_id) as u64)) } else { (0 as i32) });
        if (rc) != 0 {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: failed to signal fence\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_handle_fence_signal\0".as_ptr()) as *const u8)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
    }
    return (0 as i32);
    0 as i32
}

// source line 850
unsafe extern "C" fn handle_output_buffer(mut inst: *mut msm_vidc_inst, mut buffer: *mut hfi_buffer) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut buffers: *mut msm_vidc_buffers = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffers);
    let mut buf: *mut msm_vidc_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer);
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut found: bool = false;
    let mut fatal: bool = ((0 as i32)) != 0;
    core = (((*(inst)).core) as *mut msm_vidc_core);
    if ((((*(buffer)).flags) & ((((268435456 as i32)) as u32)))) != 0 {
        rc = handle_drain_last_flag_buffer(inst, buffer);
        if (rc) != 0 {
            msm_vidc_change_state(inst, (((5 as i32)) as u32), ((b"handle_output_buffer\0".as_ptr()) as *const u8));
        }
    }
    if is_decode_session(inst) {
        if ((((*(buffer)).flags) & ((((1 as i32)) as u32)))) != 0 {
            return handle_release_output_buffer(inst, buffer);
        }
        if ((((*(buffer)).flags) & ((((536870912 as i32)) as u32)))) != 0 {
            rc = handle_psc_last_flag_buffer(inst, buffer);
            if (rc) != 0 {
                msm_vidc_change_state(inst, (((5 as i32)) as u32), ((b"handle_output_buffer\0".as_ptr()) as *const u8));
            }
        }
        if (!(((((*(buffer)).flags) & ((((16 as i32)) as u32)))) != 0)) {
            rc = handle_non_read_only_buffer(inst, buffer);
            if (rc) != 0 {
                msm_vidc_change_state(inst, (((5 as i32)) as u32), ((b"handle_output_buffer\0".as_ptr()) as *const u8));
            }
        }
    }
    buffers = msm_vidc_get_buffers(inst, (((2 as i32)) as u32), ((b"handle_output_buffer\0".as_ptr()) as *const u8));
    if (!(!(buffers).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    found = ((0 as i32)) != 0;
    {
        buf = { {
}
((((((((*((((&raw mut (*(buffers)).list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut msm_vidc_buffer = { {
}
(((((((((*(buf)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) }; buf = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(buf)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(buffers)).list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (!(((((*(buf)).attr) & ((((8 as i32)) as u32)))) != 0)) {
                continue '__kf_loop_1;
            }
            if is_decode_session(inst) {
                found = (((((((*(buf)).index) == ((*(buffer)).index))) && ((((*(buf)).device_addr) == ((*(buffer)).base_address))))) && ((((*(buf)).data_offset) == ((*(buffer)).data_offset))));
            } else {
                found = (((*(buf)).index) == ((*(buffer)).index));
            }
            if found {
                break '__kf_loop_1;
            }
        }
    }
    if (!(found)) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid idx %d daddr %#llx\n\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"handle_output_buffer\0".as_ptr()) as *const u8), (*(buffer)).index, (*(buffer)).base_address) };
            }
        }
        return (0 as i32);
    }
    (*(buf)).data_offset = (*(buffer)).data_offset;
    (*(buf)).data_size = (*(buffer)).data_size;
    (*(buf)).timestamp = (*(buffer)).timestamp;
    { let __lp = ((&raw mut (*(buf)).attr)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((8 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(buf)).attr)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((16 as i32)) as u32))); *__lp = __nv; __nv };
    if is_encode_session(inst) {
        if (((*(inst)).hfi_frame_info).data_corrupt) != 0 {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: encode output is corrupted\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"handle_output_buffer\0".as_ptr()) as *const u8)) };
                }
            }
            fatal = ((1 as i32)) != 0;
        }
        if (((*(inst)).hfi_frame_info).overflow) != 0 {
            if is_image_session(inst) {
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: overflow detected for an image session\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"handle_output_buffer\0".as_ptr()) as *const u8)) };
                    }
                }
                fatal = ((1 as i32)) != 0;
            }
            if (((!(((*(buffer)).data_size) != 0))) && ((((*(inst)).hfi_rc_type) == ((((1 as i32)) as u32))))) {
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: overflow detected for cbr_cfr session\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"handle_output_buffer\0".as_ptr()) as *const u8)) };
                    }
                }
                fatal = ((1 as i32)) != 0;
            }
        }
        if fatal {
            msm_vidc_change_state(inst, (((5 as i32)) as u32), ((b"handle_output_buffer\0".as_ptr()) as *const u8));
        }
    }
    if ((((((*(buffer)).flags) & ((((268435456 as i32)) as u32)))) != 0) || (((((*(buffer)).flags) & ((((536870912 as i32)) as u32)))) != 0)) {
        if ((*(buffer)).data_size) != 0 {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: reset data size to zero for last flag buffer\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"handle_output_buffer\0".as_ptr()) as *const u8)) };
                }
            }
            (*(buf)).data_size = (0 as u32);
        }
        if ((((*(buffer)).flags) & ((((16 as i32)) as u32)))) != 0 {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: reset RO flag for last flag buffer\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"handle_output_buffer\0".as_ptr()) as *const u8)) };
                }
            }
            { let __lp = ((&raw mut (*(buffer)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((16 as i32)))) as u32))); *__lp = __nv; __nv };
        }
    }
    if is_decode_session(inst) {
        if ((((((*(inst)).buffers).dpb).size) != 0) && (((((*(buffer)).flags) & ((((16 as i32)) as u32)))) != 0)) {
            print_vidc_buffer((((1 as i32)) as u32), ((b"err \0".as_ptr()) as *const u8), ((b"unexpected RO flag\0".as_ptr()) as *const u8), inst, buf);
            msm_vidc_change_state(inst, (((5 as i32)) as u32), ((b"handle_output_buffer\0".as_ptr()) as *const u8));
        }
        if ((((*(buffer)).flags) & ((((16 as i32)) as u32)))) != 0 {
            { let __lp = ((&raw mut (*(buf)).attr)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u32))); *__lp = __nv; __nv };
            rc = handle_read_only_buffer(inst, buf);
            if (rc) != 0 {
                msm_vidc_change_state(inst, (((5 as i32)) as u32), ((b"handle_output_buffer\0".as_ptr()) as *const u8));
            }
        } else {
            { let __lp = ((&raw mut (*(buf)).attr)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((2 as i32)))) as u32))); *__lp = __nv; __nv };
        }
        if (msm_vidc_buffer::__bf_get_dbuf_get(((buf) as *const msm_vidc_buffer))) != 0 {
            (if ((((!(core).is_null()) && (!((*(core)).mem_ops).is_null()))) && (((*((*(core)).mem_ops)).dma_buf_put).is_some())) { { (((*((*(core)).mem_ops)).dma_buf_put).unwrap_unchecked())(inst, (((*(buf)).dmabuf) as *mut dma_buf)); } } else { { (0 as i32); } });
            msm_vidc_buffer::__bf_set_dbuf_get(((buf) as *mut msm_vidc_buffer), (0 as u32));
        }
    }
    (*(buf)).flags = (0 as u32);
    (*(buf)).flags = ((get_driver_buffer_flags(inst, (*(buffer)).flags)) as u32);
    rc = msm_vidc_handle_fence_signal(inst, buf);
    if (rc) != 0 {
        msm_vidc_change_state(inst, (((5 as i32)) as u32), ((b"handle_output_buffer\0".as_ptr()) as *const u8));
    }
    if is_decode_session(inst) {
        ((*(inst)).power).fw_cr = ((*(inst)).hfi_frame_info).cr;
        ((*(inst)).power).fw_cf = ((*(inst)).hfi_frame_info).cf;
    } else {
        ((*(inst)).power).fw_cr = ((*(inst)).hfi_frame_info).cr;
    }
    if (((((!(is_image_session(inst)))) && ((((is_decode_session(inst)) as i32)) != 0))) && (((*(buf)).data_size) != 0)) {
        msm_vidc_update_timestamp_rate(inst, (*(buf)).timestamp);
    }
    if (((((is_ts_reorder_allowed(inst)) as i32)) != 0) && (((*(buf)).data_size) != 0)) {
        msm_vidc_ts_reorder_get_first_timestamp(inst, (((&raw mut (*(buf)).timestamp)) as *mut u64));
    }
    print_vidc_buffer((((2 as i32)) as u32), ((b"high\0".as_ptr()) as *const u8), ((b"dqbuf\0".as_ptr()) as *const u8), inst, buf);
    msm_vidc_update_stats(inst, buf, (((3 as i32)) as u32));
    msm_vidc_remove_buffer_stats(inst, buf, (*(buffer)).timestamp);
    return rc;
}

// source line 1012
unsafe extern "C" fn handle_input_metadata_buffer(mut inst: *mut msm_vidc_inst, mut buffer: *mut hfi_buffer) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut buffers: *mut msm_vidc_buffers = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffers);
    let mut buf: *mut msm_vidc_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer);
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut frame_size: u32 = 0 as u32;
    let mut batch_size: u32 = 0 as u32;
    let mut found: bool = false;
    core = (((*(inst)).core) as *mut msm_vidc_core);
    buffers = msm_vidc_get_buffers(inst, (((3 as i32)) as u32), ((b"handle_input_metadata_buffer\0".as_ptr()) as *const u8));
    if (!(!(buffers).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    found = ((0 as i32)) != 0;
    {
        buf = { {
}
((((((((*((((&raw mut (*(buffers)).list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut msm_vidc_buffer = { {
}
(((((((((*(buf)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) }; buf = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(buf)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(buffers)).list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(buf)).index) == ((*(buffer)).index)) {
                found = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    if (!(found)) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid idx %d daddr %#llx data_offset %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"handle_input_metadata_buffer\0".as_ptr()) as *const u8), (*(buffer)).index, (*(buffer)).base_address, (*(buffer)).data_offset) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if msm_vidc_is_super_buffer(inst) {
        frame_size = (((if ((((!(core).is_null()) && (!((*(core)).session_ops).is_null()))) && (((*((*(core)).session_ops)).buffer_size).is_some())) { (((*((*(core)).session_ops)).buffer_size).unwrap_unchecked())(inst, (((3 as i32)) as u32)) } else { (0 as i32) })) as u32);
        batch_size = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((104 as i32)) as isize))).value) as u32);
        if (((!((frame_size) != 0))) || ((!((batch_size) != 0)))) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid size: frame %u, batch %u\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"handle_input_metadata_buffer\0".as_ptr()) as *const u8), frame_size, batch_size) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        if (({ let __a: u32 = (*(buffer)).addr_offset; let __b: u32 = frame_size; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) < (((batch_size).wrapping_sub((((1 as i32)) as u32))))) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: superframe last buffer not reached: %u, %u, %u\n\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"handle_input_metadata_buffer\0".as_ptr()) as *const u8), (*(buffer)).addr_offset, frame_size, batch_size) };
                }
            }
            return (0 as i32);
        }
    }
    if (!(((((*(buf)).attr) & ((((8 as i32)) as u32)))) != 0)) {
        print_vidc_buffer((((1 as i32)) as u32), ((b"err \0".as_ptr()) as *const u8), ((b"not queued\0".as_ptr()) as *const u8), inst, buf);
        return (0 as i32);
    }
    (*(buf)).data_size = (*(buffer)).data_size;
    { let __lp = ((&raw mut (*(buf)).attr)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((8 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(buf)).attr)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((16 as i32)) as u32))); *__lp = __nv; __nv };
    (*(buf)).flags = (0 as u32);
    if ((((((*(buffer)).flags) & ((((268435456 as i32)) as u32)))) != 0) || (((((*(buffer)).flags) & ((((536870912 as i32)) as u32)))) != 0)) {
        { let __lp = ((&raw mut (*(buf)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1048576 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if (((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((177 as i32)) as isize))).value) != 0 {
        { let __lp = ((&raw mut (*(buf)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((1048576 as i32)))) as u32))); *__lp = __nv; __nv };
    }
    print_vidc_buffer((((4 as i32)) as u32), ((b"low \0".as_ptr()) as *const u8), ((b"dqbuf\0".as_ptr()) as *const u8), inst, buf);
    return rc;
}

// source line 1080
unsafe extern "C" fn handle_output_metadata_buffer(mut inst: *mut msm_vidc_inst, mut buffer: *mut hfi_buffer) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut buffers: *mut msm_vidc_buffers = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffers);
    let mut buf: *mut msm_vidc_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer);
    let mut found: bool = false;
    buffers = msm_vidc_get_buffers(inst, (((4 as i32)) as u32), ((b"handle_output_metadata_buffer\0".as_ptr()) as *const u8));
    if (!(!(buffers).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    found = ((0 as i32)) != 0;
    {
        buf = { {
}
((((((((*((((&raw mut (*(buffers)).list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut msm_vidc_buffer = { {
}
(((((((((*(buf)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) }; buf = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(buf)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(buffers)).list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(buf)).index) == ((*(buffer)).index)) {
                found = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    if (!(found)) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid idx %d daddr %#llx data_offset %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"handle_output_metadata_buffer\0".as_ptr()) as *const u8), (*(buffer)).index, (*(buffer)).base_address, (*(buffer)).data_offset) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (!(((((*(buf)).attr) & ((((8 as i32)) as u32)))) != 0)) {
        print_vidc_buffer((((1 as i32)) as u32), ((b"err \0".as_ptr()) as *const u8), ((b"not queued\0".as_ptr()) as *const u8), inst, buf);
        return (0 as i32);
    }
    (*(buf)).data_size = (*(buffer)).data_size;
    { let __lp = ((&raw mut (*(buf)).attr)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((8 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(buf)).attr)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((16 as i32)) as u32))); *__lp = __nv; __nv };
    (*(buf)).flags = (0 as u32);
    if ((((((*(buffer)).flags) & ((((268435456 as i32)) as u32)))) != 0) || (((((*(buffer)).flags) & ((((536870912 as i32)) as u32)))) != 0)) {
        { let __lp = ((&raw mut (*(buf)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1048576 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if (((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((177 as i32)) as isize))).value) != 0 {
        { let __lp = ((&raw mut (*(buf)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((1048576 as i32)))) as u32))); *__lp = __nv; __nv };
    }
    print_vidc_buffer((((4 as i32)) as u32), ((b"low \0".as_ptr()) as *const u8), ((b"dqbuf\0".as_ptr()) as *const u8), inst, buf);
    return rc;
}

// source line 1130
unsafe extern "C" fn is_metabuffer_dequeued(mut inst: *mut msm_vidc_inst, mut buf: *mut msm_vidc_buffer) -> bool {
    let mut found: bool = ((0 as i32)) != 0;
    let mut buffers: *mut msm_vidc_buffers = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffers);
    let mut buffer: *mut msm_vidc_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer);
    let mut buffer_type: u32 = 0 as u32;
    if (((((is_input_buffer((*(buf)).r#type)) as i32)) != 0) && ((((is_input_meta_enabled(inst)) as i32)) != 0)) {
        buffer_type = (((3 as i32)) as u32);
    } else {
        if (((((is_output_buffer((*(buf)).r#type)) as i32)) != 0) && ((((is_output_meta_enabled(inst)) as i32)) != 0)) {
            buffer_type = (((4 as i32)) as u32);
        } else {
            return ((1 as i32)) != 0;
        }
    }
    buffers = msm_vidc_get_buffers(inst, buffer_type, ((b"is_metabuffer_dequeued\0".as_ptr()) as *const u8));
    if (!(!(buffers).is_null())) {
        return ((0 as i32)) != 0;
    }
    {
        buffer = { {
}
((((((((*((((&raw mut (*(buffers)).list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut msm_vidc_buffer = { {
}
(((((((((*(buffer)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) }; buffer = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(buffer)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(buffers)).list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((((*(buffer)).index) == ((*(buf)).index))) && (((((((*(buffer)).attr) & ((((16 as i32)) as u32)))) != 0) || (((((*(buffer)).attr) & ((((32 as i32)) as u32)))) != 0)))) {
                found = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    return found;
}

// source line 1166
unsafe extern "C" fn msm_vidc_check_meta_buffers(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut buffers: *mut msm_vidc_buffers = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffers);
    let mut buf: *mut msm_vidc_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer);
    static buffer_type: [u32; 2] = unsafe { { let mut __init: [u32; 2] = core::mem::zeroed();
__init[0] = (((1 as i32)) as u32);
__init[1] = (((2 as i32)) as u32);
__init } };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((2 as u64)))) { break '__kf_loop_1; }
            buffers = msm_vidc_get_buffers(inst, (*((((&raw const (buffer_type))) as *const u32)).wrapping_offset((i) as isize)), ((b"msm_vidc_check_meta_buffers\0".as_ptr()) as *const u8));
            if (!(!(buffers).is_null())) {
                return ((22 as i32)).wrapping_neg();
            }
            {
                buf = { {
}
((((((((*((((&raw mut (*(buffers)).list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut msm_vidc_buffer = { {
}
(((((((((*(buf)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) }; buf = __v; __v }; }
                    if !((!((list_is_head((((((&raw mut (*(buf)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(buffers)).list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                    if ((((*(buf)).attr) & ((((16 as i32)) as u32)))) != 0 {
                        if (!(is_metabuffer_dequeued(inst, buf))) {
                            print_vidc_buffer((((1 as i32)) as u32), ((b"err \0".as_ptr()) as *const u8), ((b"meta not dequeued\0".as_ptr()) as *const u8), inst, buf);
                            return ((22 as i32)).wrapping_neg();
                        }
                    }
                }
            }
        }
    }
    return rc;
}

// source line 1195
unsafe extern "C" fn handle_dequeue_buffers(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut buffers: *mut msm_vidc_buffers = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffers);
    let mut buf: *mut msm_vidc_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer);
    let mut dummy: *mut msm_vidc_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer);
    static buffer_type: [u32; 4] = unsafe { { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (((3 as i32)) as u32);
__init[1] = (((1 as i32)) as u32);
__init[2] = (((4 as i32)) as u32);
__init[3] = (((2 as i32)) as u32);
__init } };
    rc = msm_vidc_check_meta_buffers(inst);
    if (rc) != 0 {
        return rc;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((4 as u64)))) { break '__kf_loop_1; }
            buffers = msm_vidc_get_buffers(inst, (*((((&raw const (buffer_type))) as *const u32)).wrapping_offset((i) as isize)), ((b"handle_dequeue_buffers\0".as_ptr()) as *const u8));
            if (!(!(buffers).is_null())) {
                return ((22 as i32)).wrapping_neg();
            }
            {
                { { let __v: *mut msm_vidc_buffer = { {
}
((((((((*((((&raw mut (*(buffers)).list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) }; buf = __v; __v }; { let __v: *mut msm_vidc_buffer = { {
}
(((((((((*(buf)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) }; dummy = __v; __v } };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { { let __v: *mut msm_vidc_buffer = dummy; buf = __v; __v }; { let __v: *mut msm_vidc_buffer = { {
}
(((((((((*(dummy)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) }; dummy = __v; __v } }; }
                    if !((!((list_is_head((((((&raw mut (*(buf)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(buffers)).list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                    if ((((*(buf)).attr) & ((((16 as i32)) as u32)))) != 0 {
                        { let __lp = ((&raw mut (*(buf)).attr)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((16 as i32)))) as u32))); *__lp = __nv; __nv };
                        if ((((*(buf)).attr) & ((((32 as i32)) as u32)))) != 0 {
                            print_vidc_buffer((((2 as i32)) as u32), ((b"high\0".as_ptr()) as *const u8), ((b"vb2 done already\0".as_ptr()) as *const u8), inst, buf);
                        } else {
                            { let __lp = ((&raw mut (*(buf)).attr)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((32 as i32)) as u32))); *__lp = __nv; __nv };
                            rc = msm_vidc_vb2_buffer_done(inst, buf);
                            if (rc) != 0 {
                                print_vidc_buffer((((2 as i32)) as u32), ((b"err \0".as_ptr()) as *const u8), ((b"vb2 done failed\0".as_ptr()) as *const u8), inst, buf);
                                rc = (0 as i32);
                            }
                        }
                    }
                }
            }
        }
    }
    return rc;
}

// source line 1246
unsafe extern "C" fn handle_release_internal_buffer(mut inst: *mut msm_vidc_inst, mut buffer: *mut hfi_buffer) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut buffers: *mut msm_vidc_buffers = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffers);
    let mut buf: *mut msm_vidc_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer);
    let mut found: bool = false;
    buffers = msm_vidc_get_buffers(inst, hfi_buf_type_to_driver((*(inst)).domain, (*(buffer)).r#type, (0 as u32)), ((b"handle_release_internal_buffer\0".as_ptr()) as *const u8));
    if (!(!(buffers).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    found = ((0 as i32)) != 0;
    {
        buf = { {
}
((((((((*((((&raw mut (*(buffers)).list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut msm_vidc_buffer = { {
}
(((((((((*(buf)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) }; buf = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(buf)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(buffers)).list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(buf)).device_addr) == ((*(buffer)).base_address)) {
                found = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    if (!(found)) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid idx %d daddr %#llx\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"handle_release_internal_buffer\0".as_ptr()) as *const u8), (*(buffer)).index, (*(buffer)).base_address) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (!(is_internal_buffer((*(buf)).r#type))) {
        return (0 as i32);
    }
    { let __lp = ((&raw mut (*(buf)).attr)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((8 as i32)))) as u32))); *__lp = __nv; __nv };
    if ((((*(buf)).attr) & ((((4 as i32)) as u32)))) != 0 {
        rc = msm_vidc_destroy_internal_buffer(inst, buf);
        if (rc) != 0 {
            return rc;
        }
    }
    return rc;
}

// source line 1294
#[unsafe(no_mangle)]
pub unsafe extern "C" fn handle_release_output_buffer(mut inst: *mut msm_vidc_inst, mut buffer: *mut hfi_buffer) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut buf: *mut msm_vidc_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer);
    let mut found: bool = ((0 as i32)) != 0;
    {
        buf = { {
}
((((((((*((((&raw mut (((*(inst)).buffers).read_only).list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut msm_vidc_buffer = { {
}
(((((((((*(buf)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) }; buf = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(buf)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (((*(inst)).buffers).read_only).list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((((*(buf)).device_addr) == ((*(buffer)).base_address))) && (((((*(buf)).attr) & ((((4 as i32)) as u32)))) != 0)) {
                found = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    if (!(found)) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid idx %d daddr %#llx\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"handle_release_output_buffer\0".as_ptr()) as *const u8), (*(buffer)).index, (*(buffer)).base_address) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    { let __lp = ((&raw mut (*(buf)).attr)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((2 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(buf)).attr)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((4 as i32)))) as u32))); *__lp = __nv; __nv };
    print_vidc_buffer((((4 as i32)) as u32), ((b"low \0".as_ptr()) as *const u8), ((b"release done\0".as_ptr()) as *const u8), inst, buf);
    return rc;
}

// source line 1321
unsafe extern "C" fn handle_session_buffer(mut inst: *mut msm_vidc_inst, mut pkt: *mut hfi_packet) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    let mut buffer: *mut hfi_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_buffer);
    let mut hfi_handle_size: u32 = (0 as u32);
    let mut hfi_handle_arr: *const msm_vidc_hfi_buffer_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *const msm_vidc_hfi_buffer_handle);
    static enc_input_hfi_handle: [msm_vidc_hfi_buffer_handle; 3] = unsafe { { let mut __init: [msm_vidc_hfi_buffer_handle; 3] = core::mem::zeroed();
__init[0].r#type = (((3 as i32)) as u32);
__init[0].handle = Some(handle_input_metadata_buffer);
__init[1].r#type = (((2 as i32)) as u32);
__init[1].handle = Some(handle_input_buffer);
__init[2].r#type = (((13 as i32)) as u32);
__init[2].handle = Some(handle_release_internal_buffer);
__init } };
    static enc_output_hfi_handle: [msm_vidc_hfi_buffer_handle; 8] = unsafe { { let mut __init: [msm_vidc_hfi_buffer_handle; 8] = core::mem::zeroed();
__init[0].r#type = (((3 as i32)) as u32);
__init[0].handle = Some(handle_output_metadata_buffer);
__init[1].r#type = (((1 as i32)) as u32);
__init[1].handle = Some(handle_output_buffer);
__init[2].r#type = (((7 as i32)) as u32);
__init[2].handle = Some(handle_release_internal_buffer);
__init[3].r#type = (((10 as i32)) as u32);
__init[3].handle = Some(handle_release_internal_buffer);
__init[4].r#type = (((11 as i32)) as u32);
__init[4].handle = Some(handle_release_internal_buffer);
__init[5].r#type = (((8 as i32)) as u32);
__init[5].handle = Some(handle_release_internal_buffer);
__init[6].r#type = (((9 as i32)) as u32);
__init[6].handle = Some(handle_release_internal_buffer);
__init[7].r#type = (((6 as i32)) as u32);
__init[7].handle = Some(handle_release_internal_buffer);
__init } };
    static dec_input_hfi_handle: [msm_vidc_hfi_buffer_handle; 8] = unsafe { { let mut __init: [msm_vidc_hfi_buffer_handle; 8] = core::mem::zeroed();
__init[0].r#type = (((3 as i32)) as u32);
__init[0].handle = Some(handle_input_metadata_buffer);
__init[1].r#type = (((1 as i32)) as u32);
__init[1].handle = Some(handle_input_buffer);
__init[2].r#type = (((7 as i32)) as u32);
__init[2].handle = Some(handle_release_internal_buffer);
__init[3].r#type = (((10 as i32)) as u32);
__init[3].handle = Some(handle_release_internal_buffer);
__init[4].r#type = (((11 as i32)) as u32);
__init[4].handle = Some(handle_release_internal_buffer);
__init[5].r#type = (((8 as i32)) as u32);
__init[5].handle = Some(handle_release_internal_buffer);
__init[6].r#type = (((12 as i32)) as u32);
__init[6].handle = Some(handle_release_internal_buffer);
__init[7].r#type = (((5 as i32)) as u32);
__init[7].handle = Some(handle_release_internal_buffer);
__init } };
    static dec_output_hfi_handle: [msm_vidc_hfi_buffer_handle; 3] = unsafe { { let mut __init: [msm_vidc_hfi_buffer_handle; 3] = core::mem::zeroed();
__init[0].r#type = (((3 as i32)) as u32);
__init[0].handle = Some(handle_output_metadata_buffer);
__init[1].r#type = (((2 as i32)) as u32);
__init[1].handle = Some(handle_output_buffer);
__init[2].r#type = (((6 as i32)) as u32);
__init[2].handle = Some(handle_release_internal_buffer);
__init } };
    if (((*(pkt)).payload_info) == ((0 as u32))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: received hfi buffer packet without payload\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"handle_session_buffer\0".as_ptr()) as *const u8)) };
            }
        }
        return (0 as i32);
    }
    if (!(check_for_packet_payload(inst, pkt, ((b"handle_session_buffer\0".as_ptr()) as *const u8)))) {
        msm_vidc_change_state(inst, (((5 as i32)) as u32), ((b"handle_session_buffer\0".as_ptr()) as *const u8));
        return (0 as i32);
    }
    if (((*(pkt)).payload_info) != ((((5 as i32)) as u32))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid payload_info %#x for HFI_CMD_BUFFER, expected HFI_PAYLOAD_STRUCTURE\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"handle_session_buffer\0".as_ptr()) as *const u8), (*(pkt)).payload_info) };
            }
        }
        msm_vidc_change_state(inst, (((5 as i32)) as u32), ((b"handle_session_buffer\0".as_ptr()) as *const u8));
        return (0 as i32);
    }
    buffer = (((((pkt) as *mut u8)).wrapping_offset(((32u64)) as isize)) as *mut hfi_buffer);
    if (!(is_valid_hfi_buffer_type(inst, (*(buffer)).r#type, ((b"handle_session_buffer\0".as_ptr()) as *const u8)))) {
        msm_vidc_change_state(inst, (((5 as i32)) as u32), ((b"handle_session_buffer\0".as_ptr()) as *const u8));
        return (0 as i32);
    }
    if (!(is_valid_hfi_port(inst, (*(pkt)).port, (*(buffer)).r#type, ((b"handle_session_buffer\0".as_ptr()) as *const u8)))) {
        msm_vidc_change_state(inst, (((5 as i32)) as u32), ((b"handle_session_buffer\0".as_ptr()) as *const u8));
        return (0 as i32);
    }
    if is_encode_session(inst) {
        if (((*(pkt)).port) == ((((2 as i32)) as u32))) {
            hfi_handle_size = (((3 as u64)) as u32);
            hfi_handle_arr = (((&raw const (enc_input_hfi_handle))) as *const msm_vidc_hfi_buffer_handle);
        } else {
            if (((*(pkt)).port) == ((((1 as i32)) as u32))) {
                hfi_handle_size = (((8 as u64)) as u32);
                hfi_handle_arr = (((&raw const (enc_output_hfi_handle))) as *const msm_vidc_hfi_buffer_handle);
            }
        }
    } else {
        if is_decode_session(inst) {
            if (((*(pkt)).port) == ((((1 as i32)) as u32))) {
                hfi_handle_size = (((8 as u64)) as u32);
                hfi_handle_arr = (((&raw const (dec_input_hfi_handle))) as *const msm_vidc_hfi_buffer_handle);
            } else {
                if (((*(pkt)).port) == ((((2 as i32)) as u32))) {
                    hfi_handle_size = (((3 as u64)) as u32);
                    hfi_handle_arr = (((&raw const (dec_output_hfi_handle))) as *const msm_vidc_hfi_buffer_handle);
                }
            }
        }
    }
    if (((!(!(hfi_handle_arr).is_null()))) || ((!((hfi_handle_size) != 0)))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid session %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"handle_session_buffer\0".as_ptr()) as *const u8), (*(inst)).domain) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (hfi_handle_size))) { break '__kf_loop_1; }
            if ((((*(hfi_handle_arr).wrapping_offset((i) as isize))).r#type) == ((*(buffer)).r#type)) {
                rc = ((((*(hfi_handle_arr).wrapping_offset((i) as isize))).handle).unwrap_unchecked())(inst, buffer);
                if (rc) != 0 {
                    return rc;
                }
                break '__kf_loop_1;
            }
        }
    }
    if ((((i) as u32)) == (hfi_handle_size)) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: port %u, unknown buffer type %#x\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"handle_session_buffer\0".as_ptr()) as *const u8), (*(pkt)).port, (*(buffer)).r#type) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 1433
unsafe extern "C" fn handle_input_port_settings_change(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut allow: u32 = (0 as u32);
    allow = msm_vidc_allow_input_psc(inst);
    if ((allow) == ((0 as u32))) {
        return ((22 as i32)).wrapping_neg();
    } else {
        if ((allow) == ((((1 as i32)) as u32))) {
            rc = msm_vidc_state_change_input_psc(inst);
            if (rc) != 0 {
                return rc;
            }
            print_psc_properties(((b"INPUT_PSC\0".as_ptr()) as *const u8), inst, (*((((&raw mut (*(inst)).subcr_params)) as *mut msm_vidc_subscription_params)).wrapping_offset(((0 as i32)) as isize)));
            rc = msm_vdec_input_port_settings_change(inst);
            if (rc) != 0 {
                return rc;
            }
        }
    }
    return rc;
}

// source line 1454
unsafe extern "C" fn handle_output_port_settings_change(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut rc: i32 = (0 as i32);
    print_psc_properties(((b"OUTPUT_PSC\0".as_ptr()) as *const u8), inst, (*((((&raw mut (*(inst)).subcr_params)) as *mut msm_vidc_subscription_params)).wrapping_offset(((1 as i32)) as isize)));
    rc = msm_vdec_output_port_settings_change(inst);
    if (rc) != 0 {
        return rc;
    }
    return rc;
}

// source line 1466
unsafe extern "C" fn handle_port_settings_change(mut inst: *mut msm_vidc_inst, mut pkt: *mut hfi_packet) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_exit: {
        rc = (0 as i32);
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: Received port settings change, type %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"handle_port_settings_change\0".as_ptr()) as *const u8), (*(pkt)).port) };
            }
        }
        if (((*(pkt)).port) == ((((2 as i32)) as u32))) {
            rc = handle_output_port_settings_change(inst);
            if (rc) != 0 {
                break '__lbl_exit;
            }
        } else {
            if (((*(pkt)).port) == ((((1 as i32)) as u32))) {
                rc = handle_input_port_settings_change(inst);
                if (rc) != 0 {
                    break '__lbl_exit;
                }
            } else {
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid port type: %#x\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"handle_port_settings_change\0".as_ptr()) as *const u8), (*(pkt)).port) };
                    }
                }
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_exit;
            }
        }
    } // label: exit
    if (rc) != 0 {
        msm_vidc_change_state(inst, (((5 as i32)) as u32), ((b"handle_port_settings_change\0".as_ptr()) as *const u8));
    }
    return rc;
    0 as i32
}

// source line 1495
unsafe extern "C" fn handle_session_subscribe_mode(mut inst: *mut msm_vidc_inst, mut pkt: *mut hfi_packet) -> i32 {
    if ((((*(pkt)).flags) & ((((1 as i32)) as u32)))) != 0 {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: successful\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"handle_session_subscribe_mode\0".as_ptr()) as *const u8)) };
        }
    }
    return (0 as i32);
}

// source line 1503
unsafe extern "C" fn handle_session_delivery_mode(mut inst: *mut msm_vidc_inst, mut pkt: *mut hfi_packet) -> i32 {
    if ((((*(pkt)).flags) & ((((1 as i32)) as u32)))) != 0 {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: successful\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"handle_session_delivery_mode\0".as_ptr()) as *const u8)) };
        }
    }
    return (0 as i32);
}

// source line 1511
unsafe extern "C" fn handle_session_pause(mut inst: *mut msm_vidc_inst, mut pkt: *mut hfi_packet) -> i32 {
    if ((((*(pkt)).flags) & ((((1 as i32)) as u32)))) != 0 {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: successful\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"handle_session_pause\0".as_ptr()) as *const u8)) };
        }
    }
    return (0 as i32);
}

// source line 1519
unsafe extern "C" fn handle_session_resume(mut inst: *mut msm_vidc_inst, mut pkt: *mut hfi_packet) -> i32 {
    if ((((*(pkt)).flags) & ((((1 as i32)) as u32)))) != 0 {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: successful\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"handle_session_resume\0".as_ptr()) as *const u8)) };
        }
    }
    return (0 as i32);
}

// source line 1527
unsafe extern "C" fn handle_session_stability(mut inst: *mut msm_vidc_inst, mut pkt: *mut hfi_packet) -> i32 {
    if ((((*(pkt)).flags) & ((((1 as i32)) as u32)))) != 0 {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: successful\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"handle_session_stability\0".as_ptr()) as *const u8)) };
        }
    }
    return (0 as i32);
}

// source line 1535
unsafe extern "C" fn handle_session_command(mut inst: *mut msm_vidc_inst, mut pkt: *mut hfi_packet) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    static hfi_pkt_handle: [msm_vidc_hfi_packet_handle; 12] = unsafe { { let mut __init: [msm_vidc_hfi_packet_handle; 12] = core::mem::zeroed();
__init[0].r#type = (((16777219 as i32)) as u32);
__init[0].handle = Some(handle_session_open);
__init[1].r#type = (((16777220 as i32)) as u32);
__init[1].handle = Some(handle_session_close);
__init[2].r#type = (((16777221 as i32)) as u32);
__init[2].handle = Some(handle_session_start);
__init[3].r#type = (((16777222 as i32)) as u32);
__init[3].handle = Some(handle_session_stop);
__init[4].r#type = (((16777223 as i32)) as u32);
__init[4].handle = Some(handle_session_drain);
__init[5].r#type = (((16777225 as i32)) as u32);
__init[5].handle = Some(handle_session_buffer);
__init[6].r#type = (((16777228 as i32)) as u32);
__init[6].handle = Some(handle_port_settings_change);
__init[7].r#type = (((16777227 as i32)) as u32);
__init[7].handle = Some(handle_session_subscribe_mode);
__init[8].r#type = (((16777226 as i32)) as u32);
__init[8].handle = Some(handle_session_delivery_mode);
__init[9].r#type = (((16777233 as i32)) as u32);
__init[9].handle = Some(handle_session_pause);
__init[10].r#type = (((16777224 as i32)) as u32);
__init[10].handle = Some(handle_session_resume);
__init[11].r#type = (((16777230 as i32)) as u32);
__init[11].handle = Some(handle_session_stability);
__init } };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((12 as u64)))) { break '__kf_loop_1; }
            if ((((*((((&raw const (hfi_pkt_handle))) as *const msm_vidc_hfi_packet_handle)).wrapping_offset((i) as isize))).r#type) == ((*(pkt)).r#type)) {
                rc = ((((*((((&raw const (hfi_pkt_handle))) as *const msm_vidc_hfi_packet_handle)).wrapping_offset((i) as isize))).handle).unwrap_unchecked())(inst, pkt);
                if (rc) != 0 {
                    return rc;
                }
                break '__kf_loop_1;
            }
        }
    }
    if ((((i) as u64)) == ((12 as u64))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: Unsupported command type: %#x\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"handle_session_command\0".as_ptr()) as *const u8), (*(pkt)).r#type) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 1573
unsafe extern "C" fn handle_dpb_list_property(mut inst: *mut msm_vidc_inst, mut pkt: *mut hfi_packet) -> i32 {
    let mut payload_size: u32 = 0 as u32;
    let mut num_words_in_payload: u32 = 0 as u32;
    let mut payload_start: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut i: i32 = (0 as i32);
    let mut ro_buf: *mut msm_vidc_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer);
    let mut found: bool = ((0 as i32)) != 0;
    let mut device_addr: u64 = 0 as u64;
    if (!(is_decode_session(inst))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: unsupported for non-decode session\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"handle_dpb_list_property\0".as_ptr()) as *const u8)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(pkt)).payload_info) != ((((6 as i32)) as u32)))) && ((((*(pkt)).payload_info) != ((0 as u32))))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid payload_info %#x, expected HFI_PAYLOAD_BLOB or HFI_PAYLOAD_NONE\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"handle_dpb_list_property\0".as_ptr()) as *const u8), (*(pkt)).payload_info) };
            }
        }
        msm_vidc_change_state(inst, (((5 as i32)) as u32), ((b"handle_dpb_list_property\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    payload_size = (((((((*(pkt)).size) as u64)).wrapping_sub((32u64)))) as u32);
    num_words_in_payload = { let __a: u32 = payload_size; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    payload_start = (((pkt) as *mut u8)).wrapping_offset(((32u64)) as isize);
    memset((((((&raw mut (*(inst)).dpb_list_payload)) as *mut u32)) as *mut core::ffi::c_void), (0 as i32), (((64 as i32)) as u64));
    if ((payload_size) > ((((256 as i32)) as u32))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: dpb list payload size %d exceeds expected max size %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"handle_dpb_list_property\0".as_ptr()) as *const u8), payload_size, (256 as i32)) };
            }
        }
        msm_vidc_change_state(inst, (((5 as i32)) as u32), ((b"handle_dpb_list_property\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    memcpy((((((&raw mut (*(inst)).dpb_list_payload)) as *mut u32)) as *mut core::ffi::c_void), ((payload_start) as *const core::ffi::c_void), ((payload_size) as u64));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: i32 = ((i).wrapping_add((4 as i32))); i = __v; __v }; }
            if !(((((((i).wrapping_add((3 as i32)))) as u32)) < (num_words_in_payload))) { break '__kf_loop_1; }
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: base addr %#x %#x, addr offset %#x, data offset %#x\n\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"handle_dpb_list_property\0".as_ptr()) as *const u8), (*((((&raw mut (*(inst)).dpb_list_payload)) as *mut u32)).wrapping_offset((i) as isize)), (*((((&raw mut (*(inst)).dpb_list_payload)) as *mut u32)).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize)), (*((((&raw mut (*(inst)).dpb_list_payload)) as *mut u32)).wrapping_offset((((i).wrapping_add((2 as i32)))) as isize)), (*((((&raw mut (*(inst)).dpb_list_payload)) as *mut u32)).wrapping_offset((((i).wrapping_add((3 as i32)))) as isize))) };
                }
            }
        }
    }
    {
        ro_buf = { {
}
((((((((*((((&raw mut (((*(inst)).buffers).read_only).list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut msm_vidc_buffer = { {
}
(((((((((*(ro_buf)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) }; ro_buf = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(ro_buf)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (((*(inst)).buffers).read_only).list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
            found = ((0 as i32)) != 0;
            if (!(((((*(ro_buf)).attr) & ((((2 as i32)) as u32)))) != 0)) {
                continue '__kf_loop_2;
            }
            if ((((*(ro_buf)).attr) & ((((64 as i32)) as u32)))) != 0 {
                continue '__kf_loop_2;
            }
            if ((((*(ro_buf)).attr) & ((((4 as i32)) as u32)))) != 0 {
                continue '__kf_loop_2;
            }
            {
                i = (0 as i32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __v: i32 = ((i).wrapping_add((4 as i32))); i = __v; __v }; }
                    if !(((((((i).wrapping_add((3 as i32)))) as u32)) < (num_words_in_payload))) { break '__kf_loop_3; }
                    device_addr = (*((((((((((&raw mut (*(inst)).dpb_list_payload)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32)) as *mut u64)));
                    if (((*(ro_buf)).device_addr) == (device_addr)) {
                        found = ((1 as i32)) != 0;
                        break '__kf_loop_3;
                    }
                }
            }
            if (!(found)) {
                { let __lp = ((&raw mut (*(ro_buf)).attr)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((64 as i32)) as u32))); *__lp = __nv; __nv };
            }
        }
    }
    return (0 as i32);
}

// source line 1654
unsafe extern "C" fn validate_property_payload_info(mut inst: *mut msm_vidc_inst, mut pkt: *mut hfi_packet) -> bool {
    let mut expected: u32 = (0 as u32);
    match (((*(pkt)).r#type) as i128) {
        50331907 | 50331919 | 50331936 | 50331989 | 50331943 | 50332039 => '__kf_sw_1: {
            expected = (((10 as i32)) as u32);
            break '__kf_sw_1;
        },
        50331940 | 50331944 | 50332032 | 50332033 | 50332035 | 50332020 | 50332021 | 50332055 | 50331937 | 50331914 | 50331915 => '__kf_sw_1: {
            expected = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        50331911 | 50331912 | 50331913 | 50331976 => '__kf_sw_1: {
            expected = (((9 as i32)) as u32);
            break '__kf_sw_1;
        },
        50332002 => '__kf_sw_1: {
            if (((((*(pkt)).payload_info) != ((((1 as i32)) as u32)))) && ((((*(pkt)).payload_info) != ((((9 as i32)) as u32))))) {
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid payloadinfo %#x for property %#x, expected %#x or %#x\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"validate_property_payload_info\0".as_ptr()) as *const u8), (*(pkt)).payload_info, (*(pkt)).r#type, (1 as i32), (9 as i32)) };
                    }
                }
                return ((0 as i32)) != 0;
            }
            return ((1 as i32)) != 0;
        },
        50331909 => '__kf_sw_1: {
            if (((((*(pkt)).payload_info) != ((((13 as i32)) as u32)))) && ((((*(pkt)).payload_info) != ((((3 as i32)) as u32))))) {
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid payloadinfo %#x for property %#x, expected %#x or %#x\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"validate_property_payload_info\0".as_ptr()) as *const u8), (*(pkt)).payload_info, (*(pkt)).r#type, (13 as i32), (3 as i32)) };
                    }
                }
                return ((0 as i32)) != 0;
            }
            return ((1 as i32)) != 0;
        },
        50332026 => '__kf_sw_1: {
            if (((((*(pkt)).payload_info) != ((((6 as i32)) as u32)))) && ((((*(pkt)).payload_info) != ((0 as u32))))) {
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid payloadinfo %#x for property %#x, expected %#x or %#x\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"validate_property_payload_info\0".as_ptr()) as *const u8), (*(pkt)).payload_info, (*(pkt)).r#type, (6 as i32), (0 as i32)) };
                    }
                }
                return ((0 as i32)) != 0;
            }
            return ((1 as i32)) != 0;
        },
        _ => '__kf_sw_1: {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: unrecognized property %#x, skipping payload validation\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"validate_property_payload_info\0".as_ptr()) as *const u8), (*(pkt)).r#type) };
                }
            }
            return ((1 as i32)) != 0;
        },
    }
    if (((*(pkt)).payload_info) != (expected)) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid payload_info %#x for property %#x, expected %#x\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"validate_property_payload_info\0".as_ptr()) as *const u8), (*(pkt)).payload_info, (*(pkt)).r#type, expected) };
            }
        }
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 1746
unsafe extern "C" fn handle_property_with_payload(mut inst: *mut msm_vidc_inst, mut pkt: *mut hfi_packet, mut port: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut payload_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    if (!(validate_property_payload_info(inst, pkt))) {
        msm_vidc_change_state(inst, (((5 as i32)) as u32), ((b"handle_property_with_payload\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    payload_ptr = (((((pkt) as *mut u8)).wrapping_offset(((32u64)) as isize)) as *mut u32);
    if (!(!(payload_ptr).is_null())) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: payload_ptr cannot be null\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"handle_property_with_payload\0".as_ptr()) as *const u8)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    match (((*(pkt)).r#type) as i128) {
        50331907 => '__kf_sw_1: {
            ((*((((&raw mut (*(inst)).subcr_params)) as *mut msm_vidc_subscription_params)).wrapping_offset((port) as isize))).bitstream_resolution = (*(payload_ptr).wrapping_offset(((0 as i32)) as isize));
            break '__kf_sw_1;
        },
        50331909 => '__kf_sw_1: {
            (*((((&raw mut ((*((((&raw mut (*(inst)).subcr_params)) as *mut msm_vidc_subscription_params)).wrapping_offset((port) as isize))).crop_offsets)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*(payload_ptr).wrapping_offset(((0 as i32)) as isize));
            (*((((&raw mut ((*((((&raw mut (*(inst)).subcr_params)) as *mut msm_vidc_subscription_params)).wrapping_offset((port) as isize))).crop_offsets)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (*(payload_ptr).wrapping_offset(((1 as i32)) as isize));
            break '__kf_sw_1;
        },
        50331919 => '__kf_sw_1: {
            ((*((((&raw mut (*(inst)).subcr_params)) as *mut msm_vidc_subscription_params)).wrapping_offset((port) as isize))).bit_depth = (*(payload_ptr).wrapping_offset(((0 as i32)) as isize));
            break '__kf_sw_1;
        },
        50331936 => '__kf_sw_1: {
            ((*((((&raw mut (*(inst)).subcr_params)) as *mut msm_vidc_subscription_params)).wrapping_offset((port) as isize))).coded_frames = (*(payload_ptr).wrapping_offset(((0 as i32)) as isize));
            break '__kf_sw_1;
        },
        50331940 => '__kf_sw_1: {
            ((*((((&raw mut (*(inst)).subcr_params)) as *mut msm_vidc_subscription_params)).wrapping_offset((port) as isize))).fw_min_count = (*(payload_ptr).wrapping_offset(((0 as i32)) as isize));
            break '__kf_sw_1;
        },
        50331944 => '__kf_sw_1: {
            ((*((((&raw mut (*(inst)).subcr_params)) as *mut msm_vidc_subscription_params)).wrapping_offset((port) as isize))).pic_order_cnt = (*(payload_ptr).wrapping_offset(((0 as i32)) as isize));
            break '__kf_sw_1;
        },
        50331989 => '__kf_sw_1: {
            ((*((((&raw mut (*(inst)).subcr_params)) as *mut msm_vidc_subscription_params)).wrapping_offset((port) as isize))).color_info = (*(payload_ptr).wrapping_offset(((0 as i32)) as isize));
            break '__kf_sw_1;
        },
        50331911 => '__kf_sw_1: {
            ((*((((&raw mut (*(inst)).subcr_params)) as *mut msm_vidc_subscription_params)).wrapping_offset((port) as isize))).profile = (*(payload_ptr).wrapping_offset(((0 as i32)) as isize));
            break '__kf_sw_1;
        },
        50331912 => '__kf_sw_1: {
            ((*((((&raw mut (*(inst)).subcr_params)) as *mut msm_vidc_subscription_params)).wrapping_offset((port) as isize))).level = (*(payload_ptr).wrapping_offset(((0 as i32)) as isize));
            break '__kf_sw_1;
        },
        50331913 => '__kf_sw_1: {
            ((*((((&raw mut (*(inst)).subcr_params)) as *mut msm_vidc_subscription_params)).wrapping_offset((port) as isize))).tier = (*(payload_ptr).wrapping_offset(((0 as i32)) as isize));
            break '__kf_sw_1;
        },
        50332032 => '__kf_sw_1: {
            ((*((((&raw mut (*(inst)).subcr_params)) as *mut msm_vidc_subscription_params)).wrapping_offset((port) as isize))).av1_film_grain_present = (*(payload_ptr).wrapping_offset(((0 as i32)) as isize));
            break '__kf_sw_1;
        },
        50332033 => '__kf_sw_1: {
            ((*((((&raw mut (*(inst)).subcr_params)) as *mut msm_vidc_subscription_params)).wrapping_offset((port) as isize))).av1_super_block_enabled = (*(payload_ptr).wrapping_offset(((0 as i32)) as isize));
            break '__kf_sw_1;
        },
        50331943 => '__kf_sw_1: {
            ((*((((&raw mut (*(inst)).subcr_params)) as *mut msm_vidc_subscription_params)).wrapping_offset((port) as isize))).max_num_reorder_frames = (*(payload_ptr).wrapping_offset(((0 as i32)) as isize));
            break '__kf_sw_1;
        },
        50332002 => '__kf_sw_1: {
            ((*(inst)).hfi_frame_info).picture_type = (*(payload_ptr).wrapping_offset(((0 as i32)) as isize));
            if (((((*(inst)).hfi_frame_info).picture_type) & ((((4 as i32)) as u32)))) != 0 {
                (*(inst)).has_bframe = ((1 as i32)) != 0;
            }
            if (((((*(inst)).hfi_frame_info).picture_type) & ((((1 as i32)) as u32)))) != 0 {
                (*(inst)).iframe = ((1 as i32)) != 0;
            } else {
                (*(inst)).iframe = ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        50332035 => '__kf_sw_1: {
            if ((port) != ((0 as u32))) {
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid port: %d for property %#x\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"handle_property_with_payload\0".as_ptr()) as *const u8), (*(pkt)).port, (*(pkt)).r#type) };
                    }
                }
                break '__kf_sw_1;
            }
            ((*(inst)).hfi_frame_info).subframe_input = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        50332020 => '__kf_sw_1: {
            ((*(inst)).hfi_frame_info).cr = (*(payload_ptr).wrapping_offset(((0 as i32)) as isize));
            break '__kf_sw_1;
        },
        50332021 => '__kf_sw_1: {
            ((*(inst)).hfi_frame_info).cf = (*(payload_ptr).wrapping_offset(((0 as i32)) as isize));
            break '__kf_sw_1;
        },
        50332039 => '__kf_sw_1: {
            ((*(inst)).hfi_frame_info).av1_tile_rows_columns = (*(payload_ptr).wrapping_offset(((0 as i32)) as isize));
            break '__kf_sw_1;
        },
        50332055 => '__kf_sw_1: {
            if (!(((*(payload_ptr).wrapping_offset(((0 as i32)) as isize))) != 0)) {
                ((*(inst)).hfi_frame_info).av1_non_uniform_tile_spacing = ((1 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        50331937 => '__kf_sw_1: {
            if (((*(payload_ptr).wrapping_offset(((0 as i32)) as isize))) == ((((1 as i32)) as u32))) {
                msm_vidc_update_cap_value(inst, (((41 as i32)) as u32), (((1 as i32)) as i64), ((b"handle_property_with_payload\0".as_ptr()) as *const u8));
            } else {
                msm_vidc_update_cap_value(inst, (((41 as i32)) as u32), (0 as i64), ((b"handle_property_with_payload\0".as_ptr()) as *const u8));
            }
            break '__kf_sw_1;
        },
        50332026 => '__kf_sw_1: {
            rc = handle_dpb_list_property(inst, pkt);
            if (rc) != 0 {
                break '__kf_sw_1;
            }
            break '__kf_sw_1;
        },
        50331976 => '__kf_sw_1: {
            if ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((163 as i32)) as isize))).value) != ((((*(payload_ptr).wrapping_offset(((0 as i32)) as isize))) as i64))) {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: fw quality mode(%d) not matching the capability value(%lld)\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"handle_property_with_payload\0".as_ptr()) as *const u8), (*(payload_ptr).wrapping_offset(((0 as i32)) as isize)), ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((163 as i32)) as isize))).value) };
                }
            }
            break '__kf_sw_1;
        },
        50331914 => '__kf_sw_1: {
            if ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((43 as i32)) as isize))).value) != ((((*(payload_ptr).wrapping_offset(((0 as i32)) as isize))) as i64))) {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: fw stage mode(%d) not matching the capability value(%lld)\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"handle_property_with_payload\0".as_ptr()) as *const u8), (*(payload_ptr).wrapping_offset(((0 as i32)) as isize)), ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((43 as i32)) as isize))).value) };
                }
            }
            break '__kf_sw_1;
        },
        50331915 => '__kf_sw_1: {
            if ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((152 as i32)) as isize))).value) != ((((*(payload_ptr).wrapping_offset(((0 as i32)) as isize))) as i64))) {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: fw pipe mode(%d) not matching the capability value(%lld)\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"handle_property_with_payload\0".as_ptr()) as *const u8), (*(payload_ptr).wrapping_offset(((0 as i32)) as isize)), ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((152 as i32)) as isize))).value) };
                }
            }
            break '__kf_sw_1;
        },
        50332043 => '__kf_sw_1: {
            ((*(inst)).hfi_frame_info).fence_id = (*(payload_ptr).wrapping_offset(((0 as i32)) as isize));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid property %#x\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"handle_property_with_payload\0".as_ptr()) as *const u8), (*(pkt)).r#type) };
                }
            }
            break '__kf_sw_1;
        },
    }
    return rc;
}

// source line 1883
unsafe extern "C" fn handle_property_without_payload(mut inst: *mut msm_vidc_inst, mut pkt: *mut hfi_packet, mut port: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    match (((*(pkt)).r#type) as i128) {
        50332026 => '__kf_sw_1: {
            rc = handle_dpb_list_property(inst, pkt);
            if (rc) != 0 {
                break '__kf_sw_1;
            }
            break '__kf_sw_1;
        },
        50332010 => '__kf_sw_1: {
            if ((port) != ((0 as u32))) {
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid port: %d for property %#x\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"handle_property_without_payload\0".as_ptr()) as *const u8), (*(pkt)).port, (*(pkt)).r#type) };
                    }
                }
                break '__kf_sw_1;
            }
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: received no_output property\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8)) };
                }
            }
            ((*(inst)).hfi_frame_info).no_output = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid property %#x\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"handle_property_without_payload\0".as_ptr()) as *const u8), (*(pkt)).r#type) };
                }
            }
            break '__kf_sw_1;
        },
    }
    return rc;
}

// source line 1918
unsafe extern "C" fn handle_session_property(mut inst: *mut msm_vidc_inst, mut pkt: *mut hfi_packet) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut port: u32 = 0 as u32;
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: property type %#x\n\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"handle_session_property\0".as_ptr()) as *const u8), (*(pkt)).r#type) };
        }
    }
    port = vidc_port_from_hfi(inst, (*(pkt)).port);
    if ((port) >= ((((5 as i32)) as u32))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid port: %d for property %#x\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"handle_session_property\0".as_ptr()) as *const u8), (*(pkt)).port, (*(pkt)).r#type) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((((*(pkt)).flags) & ((((2 as i32)) as u32)))) != 0 {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: information flag received for property %#x packet\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"handle_session_property\0".as_ptr()) as *const u8), (*(pkt)).r#type) };
            }
        }
        return (0 as i32);
    }
    if check_for_packet_payload(inst, pkt, ((b"handle_session_property\0".as_ptr()) as *const u8)) {
        rc = handle_property_with_payload(inst, pkt, port);
        if (rc) != 0 {
            return rc;
        }
    } else {
        rc = handle_property_without_payload(inst, pkt, port);
        if (rc) != 0 {
            return rc;
        }
    }
    return rc;
}

// source line 1954
unsafe extern "C" fn handle_image_version_property(mut core: *mut msm_vidc_core, mut pkt: *mut hfi_packet) -> i32 {
    let mut i: u32 = (0 as u32);
    let mut str_image_version: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut req_bytes: u32 = 0 as u32;
    if (((*(pkt)).payload_info) != ((((7 as i32)) as u32))) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid payload_info %#x, expected HFI_PAYLOAD_STRING\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"handle_image_version_property\0".as_ptr()) as *const u8), (*(pkt)).payload_info) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    req_bytes = (((((((*(pkt)).size) as u64)).wrapping_sub((32u64)))) as u32);
    if ((req_bytes) < ((((127 as i32)) as u32))) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: bad_pkt: %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"handle_image_version_property\0".as_ptr()) as *const u8), req_bytes) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    str_image_version = (((pkt) as *mut u8)).wrapping_offset(((32u64)) as isize);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((127 as i32)) as u32)))) { break '__kf_loop_1; }
            if (((((*(str_image_version).wrapping_offset((i) as isize))) as i32)) != ((0 as i32))) {
                (*((((&raw mut (*(core)).fw_version)) as *mut u8)).wrapping_offset((i) as isize)) = (*(str_image_version).wrapping_offset((i) as isize));
            } else {
                (*((((&raw mut (*(core)).fw_version)) as *mut u8)).wrapping_offset((i) as isize)) = (((32 as i32)) as u8);
            }
        }
    }
    (*((((&raw mut (*(core)).fw_version)) as *mut u8)).wrapping_offset((i) as isize)) = (0 as u8);
    {
        if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: F/W version: %s\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"handle_image_version_property\0".as_ptr()) as *const u8), (((&raw mut (*(core)).fw_version)) as *mut u8)) };
        }
    }
    return (0 as i32);
}

// source line 1990
unsafe extern "C" fn handle_system_property(mut core: *mut msm_vidc_core, mut pkt: *mut hfi_packet) -> i32 {
    let mut rc: i32 = (0 as i32);
    match (((*(pkt)).r#type) as i128) {
        50331649 => '__kf_sw_1: {
            rc = handle_image_version_property(core, pkt);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: property type %#x successful\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"handle_system_property\0".as_ptr()) as *const u8), (*(pkt)).r#type) };
                }
            }
            break '__kf_sw_1;
        },
    }
    return rc;
}

// source line 2007
#[unsafe(no_mangle)]
pub unsafe extern "C" fn handle_system_response(mut core: *mut msm_vidc_core, mut hdr: *mut hfi_header) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut packet: *mut hfi_packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_packet);
    let mut pkt: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut start_pkt: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    static be: [msm_vidc_core_hfi_range; 3] = unsafe { { let mut __init: [msm_vidc_core_hfi_range; 3] = core::mem::zeroed();
__init[0].begin = (((83886080 as i32)) as u32);
__init[0].end = (((100663295 as i32)) as u32);
__init[0].handle = Some(handle_system_error);
__init[1].begin = (((50331648 as i32)) as u32);
__init[1].end = (((67108863 as i32)) as u32);
__init[1].handle = Some(handle_system_property);
__init[2].begin = (((16777216 as i32)) as u32);
__init[2].end = (((33554431 as i32)) as u32);
__init[2].handle = Some(handle_system_init);
__init } };
    '__lbl_exit: {
        rc = (0 as i32);
        start_pkt = (((hdr) as *mut u8)).wrapping_offset(((32u64)) as isize);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u64)) < ((3 as u64)))) { break '__kf_loop_1; }
                pkt = start_pkt;
                {
                    j = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((((j) as u32)) < ((*(hdr)).num_packets))) { break '__kf_loop_2; }
                        packet = ((pkt) as *mut hfi_packet);
                        if ((((*(packet)).flags) & ((((8 as i32)) as u32)))) != 0 {
                            {
                                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: received system error %#x\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"handle_system_response\0".as_ptr()) as *const u8), (*(packet)).r#type) };
                                }
                            }
                            rc = handle_system_error(core, packet);
                            if (rc) != 0 {
                                break '__lbl_exit;
                            }
                            break '__lbl_exit;
                        }
                        if ((((((*((((&raw const (be))) as *const msm_vidc_core_hfi_range)).wrapping_offset((i) as isize))).begin) < ((*(packet)).r#type))) && (((((*((((&raw const (be))) as *const msm_vidc_core_hfi_range)).wrapping_offset((i) as isize))).end) > ((*(packet)).r#type)))) {
                            rc = ((((*((((&raw const (be))) as *const msm_vidc_core_hfi_range)).wrapping_offset((i) as isize))).handle).unwrap_unchecked())(core, packet);
                            if (rc) != 0 {
                                break '__lbl_exit;
                            }
                            if (!((i) != 0)) {
                                {
                                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: skip processing anymore packets\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"handle_system_response\0".as_ptr()) as *const u8)) };
                                    }
                                }
                                break '__lbl_exit;
                            }
                        }
                        { let __old = pkt; let __nv = __old.wrapping_offset(((*(packet)).size) as isize); pkt = __nv; __nv };
                    }
                }
            }
        }
    } // label: exit
    return rc;
    0 as i32
}

// source line 2053
unsafe extern "C" fn __handle_session_response(mut inst: *mut msm_vidc_inst, mut hdr: *mut hfi_header) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut packet: *mut hfi_packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_packet);
    let mut pkt: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut start_pkt: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut dequeue: bool = ((0 as i32)) != 0;
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    static be: [msm_vidc_inst_hfi_range; 4] = unsafe { { let mut __init: [msm_vidc_inst_hfi_range; 4] = core::mem::zeroed();
__init[0].begin = (((67108864 as i32)) as u32);
__init[0].end = (((83886079 as i32)) as u32);
__init[0].handle = Some(handle_session_error);
__init[1].begin = (((100663296 as i32)) as u32);
__init[1].end = (((117440511 as i32)) as u32);
__init[1].handle = Some(handle_session_info);
__init[2].begin = (((50331648 as i32)) as u32);
__init[2].end = (((67108863 as i32)) as u32);
__init[2].handle = Some(handle_session_property);
__init[3].begin = (((16777216 as i32)) as u32);
__init[3].end = (((33554431 as i32)) as u32);
__init[3].handle = Some(handle_session_command);
__init } };
    memset((((((&raw mut (*(inst)).hfi_frame_info)) as *mut msm_vidc_hfi_frame_info)) as *mut core::ffi::c_void), (0 as i32), (44u64));
    start_pkt = (((hdr) as *mut u8)).wrapping_offset(((32u64)) as isize);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((4 as u64)))) { break '__kf_loop_1; }
            pkt = start_pkt;
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as u32)) < ((*(hdr)).num_packets))) { break '__kf_loop_2; }
                    packet = ((pkt) as *mut hfi_packet);
                    if ((((*(packet)).flags) & ((((4 as i32)) as u32)))) != 0 {
                        {
                            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: received session error %#x\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"__handle_session_response\0".as_ptr()) as *const u8), (*(packet)).r#type) };
                            }
                        }
                        handle_session_error(inst, packet);
                    }
                    if ((((((*((((&raw const (be))) as *const msm_vidc_inst_hfi_range)).wrapping_offset((i) as isize))).begin) < ((*(packet)).r#type))) && (((((*((((&raw const (be))) as *const msm_vidc_inst_hfi_range)).wrapping_offset((i) as isize))).end) > ((*(packet)).r#type)))) {
                        { let __old = dequeue; let __nv = (__old | ((((*(packet)).r#type) == ((((16777225 as i32)) as u32))))); dequeue = __nv; __nv };
                        rc = ((((*((((&raw const (be))) as *const msm_vidc_inst_hfi_range)).wrapping_offset((i) as isize))).handle).unwrap_unchecked())(inst, packet);
                        if (rc) != 0 {
                            msm_vidc_change_state(inst, (((5 as i32)) as u32), ((b"__handle_session_response\0".as_ptr()) as *const u8));
                        }
                    }
                    { let __old = pkt; let __nv = __old.wrapping_offset(((*(packet)).size) as isize); pkt = __nv; __nv };
                }
            }
        }
    }
    if dequeue {
        rc = handle_dequeue_buffers(inst);
        if (rc) != 0 {
            return rc;
        }
    }
    memset((((((&raw mut (*(inst)).hfi_frame_info)) as *mut msm_vidc_hfi_frame_info)) as *mut core::ffi::c_void), (0 as i32), (44u64));
    return rc;
}

// source line 2100
#[unsafe(no_mangle)]
pub unsafe extern "C" fn handle_session_response(mut inst: *mut msm_vidc_inst, mut hdr: *mut hfi_header) -> i32 {
    let mut packet: *mut hfi_packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_packet);
    let mut pkt: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut found_ipsc: bool = false;
    '__lbl_exit: {
        rc = (0 as i32);
        found_ipsc = ((0 as i32)) != 0;
        pkt = (((hdr) as *mut u8)).wrapping_offset(((32u64)) as isize);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(hdr)).num_packets))) { break '__kf_loop_1; }
                packet = ((pkt) as *mut hfi_packet);
                if (((*(packet)).r#type) == ((((16777228 as i32)) as u32))) {
                    if (((*(packet)).port) == ((((1 as i32)) as u32))) {
                        found_ipsc = ((1 as i32)) != 0;
                        break '__kf_loop_1;
                    }
                }
                { let __old = pkt; let __nv = __old.wrapping_offset(((*(packet)).size) as isize); pkt = __nv; __nv };
            }
        }
        if found_ipsc {
            msm_vdec_init_input_subcr_params(inst);
        }
        rc = __handle_session_response(inst, hdr);
        if (rc) != 0 {
            break '__lbl_exit;
        }
    } // label: exit
    return rc;
    0 as i32
}

