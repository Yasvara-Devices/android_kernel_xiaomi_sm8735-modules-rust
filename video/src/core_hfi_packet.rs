// ===========================================================================
// LAYER 1: Module Core Logic — hfi_packet
// Source: qcom/opensource/video-driver/driver/vidc/src/hfi_packet.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 14
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_hfi_port(mut inst: *mut msm_vidc_inst, mut port: u32) -> u32 {
    let mut hfi_port: u32 = (0 as u32);
    if is_decode_session(inst) {
        match ((port) as i128) {
            0 | 2 => '__kf_sw_1: {
                hfi_port = (((1 as i32)) as u32);
                break '__kf_sw_1;
            },
            1 | 3 => '__kf_sw_1: {
                hfi_port = (((2 as i32)) as u32);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid port type %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"get_hfi_port\0".as_ptr()) as *const u8), port) };
                    }
                }
                break '__kf_sw_1;
            },
        }
    } else {
        if is_encode_session(inst) {
            match ((port) as i128) {
                0 | 2 => '__kf_sw_2: {
                    hfi_port = (((2 as i32)) as u32);
                    break '__kf_sw_2;
                },
                1 | 3 => '__kf_sw_2: {
                    hfi_port = (((1 as i32)) as u32);
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    {
                        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid port type %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"get_hfi_port\0".as_ptr()) as *const u8), port) };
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
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid domain %#x\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"get_hfi_port\0".as_ptr()) as *const u8), (*(inst)).domain) };
                }
            }
        }
    }
    return hfi_port;
}

// source line 57
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_hfi_port_from_buffer_type(mut inst: *mut msm_vidc_inst, mut buffer_type: u32) -> u32 {
    let mut hfi_port: u32 = (0 as u32);
    if is_decode_session(inst) {
        match ((buffer_type) as i128) {
            1 | 3 | 7 | 9 | 10 | 11 | 15 => '__kf_sw_1: {
                hfi_port = (((1 as i32)) as u32);
                break '__kf_sw_1;
            },
            2 | 4 | 12 => '__kf_sw_1: {
                hfi_port = (((2 as i32)) as u32);
                break '__kf_sw_1;
            },
            13 => '__kf_sw_1: {
                hfi_port = (0 as u32);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid buffer type %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"get_hfi_port_from_buffer_type\0".as_ptr()) as *const u8), buffer_type) };
                    }
                }
                break '__kf_sw_1;
            },
        }
    } else {
        if is_encode_session(inst) {
            match ((buffer_type) as i128) {
                1 | 3 | 14 => '__kf_sw_2: {
                    hfi_port = (((2 as i32)) as u32);
                    break '__kf_sw_2;
                },
                2 | 4 | 7 | 9 | 10 | 11 | 12 => '__kf_sw_2: {
                    hfi_port = (((1 as i32)) as u32);
                    break '__kf_sw_2;
                },
                8 => '__kf_sw_2: {
                    hfi_port = (0 as u32);
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    {
                        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid buffer type %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"get_hfi_port_from_buffer_type\0".as_ptr()) as *const u8), buffer_type) };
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
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid domain %#x\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"get_hfi_port_from_buffer_type\0".as_ptr()) as *const u8), (*(inst)).domain) };
                }
            }
        }
    }
    return hfi_port;
}

// source line 118
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hfi_buf_type_from_driver(mut domain: u32, mut buffer_type: u32) -> u32 {
    match ((buffer_type) as i128) {
        1 => '__kf_sw_1: {
            if ((domain) == ((((2 as i32)) as u32))) {
                return (((1 as i32)) as u32);
            } else {
                return (((2 as i32)) as u32);
            }
        },
        2 => '__kf_sw_1: {
            if ((domain) == ((((2 as i32)) as u32))) {
                return (((2 as i32)) as u32);
            } else {
                return (((1 as i32)) as u32);
            }
        },
        3 | 4 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        7 => '__kf_sw_1: {
            return (((7 as i32)) as u32);
        },
        8 => '__kf_sw_1: {
            return (((9 as i32)) as u32);
        },
        9 => '__kf_sw_1: {
            return (((10 as i32)) as u32);
        },
        10 => '__kf_sw_1: {
            return (((11 as i32)) as u32);
        },
        11 => '__kf_sw_1: {
            return (((8 as i32)) as u32);
        },
        12 => '__kf_sw_1: {
            return (((6 as i32)) as u32);
        },
        13 => '__kf_sw_1: {
            return (((12 as i32)) as u32);
        },
        14 => '__kf_sw_1: {
            return (((13 as i32)) as u32);
        },
        15 => '__kf_sw_1: {
            return (((5 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: invalid buffer type %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), buffer_type) };
                }
            }
            return (0 as u32);
        },
    }
    0 as u32
}

// source line 160
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hfi_buf_type_to_driver(mut domain: u32, mut buffer_type: u32, mut port_type: u32) -> u32 {
    match ((buffer_type) as i128) {
        1 => '__kf_sw_1: {
            if ((domain) == ((((2 as i32)) as u32))) {
                return (((1 as i32)) as u32);
            } else {
                return (((2 as i32)) as u32);
            }
        },
        2 => '__kf_sw_1: {
            if ((domain) == ((((2 as i32)) as u32))) {
                return (((2 as i32)) as u32);
            } else {
                return (((1 as i32)) as u32);
            }
        },
        3 => '__kf_sw_1: {
            if ((domain) == ((((2 as i32)) as u32))) {
                if ((port_type) == ((((1 as i32)) as u32))) {
                    return (((3 as i32)) as u32);
                } else {
                    return (((4 as i32)) as u32);
                }
            } else {
                if ((port_type) == ((((1 as i32)) as u32))) {
                    return (((4 as i32)) as u32);
                } else {
                    return (((3 as i32)) as u32);
                }
            }
        },
        7 => '__kf_sw_1: {
            return (((7 as i32)) as u32);
        },
        9 => '__kf_sw_1: {
            return (((8 as i32)) as u32);
        },
        10 => '__kf_sw_1: {
            return (((9 as i32)) as u32);
        },
        11 => '__kf_sw_1: {
            return (((10 as i32)) as u32);
        },
        8 => '__kf_sw_1: {
            return (((11 as i32)) as u32);
        },
        6 => '__kf_sw_1: {
            return (((12 as i32)) as u32);
        },
        12 => '__kf_sw_1: {
            return (((13 as i32)) as u32);
        },
        13 => '__kf_sw_1: {
            return (((14 as i32)) as u32);
        },
        5 => '__kf_sw_1: {
            return (((15 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: invalid buffer type %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), buffer_type) };
                }
            }
            return (0 as u32);
        },
    }
    0 as u32
}

// source line 210
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_hfi_codec(mut inst: *mut msm_vidc_inst) -> u32 {
    match (((*(inst)).codec) as i128) {
        1 => '__kf_sw_1: {
            if is_encode_session(inst) {
                return (((2 as i32)) as u32);
            } else {
                return (((1 as i32)) as u32);
            }
        },
        2 | 8 => '__kf_sw_1: {
            if is_encode_session(inst) {
                return (((4 as i32)) as u32);
            } else {
                return (((3 as i32)) as u32);
            }
        },
        4 => '__kf_sw_1: {
            return (((5 as i32)) as u32);
        },
        16 => '__kf_sw_1: {
            return (((7 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: invalid codec %d, domain %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), (*(inst)).codec, (*(inst)).domain) };
                }
            }
            return (0 as u32);
        },
    }
    0 as u32
}

// source line 235
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_hfi_colorformat(mut inst: *mut msm_vidc_inst, mut colorformat: u32) -> u32 {
    let mut hfi_colorformat: u32 = (((2 as i32)) as u32);
    match ((colorformat) as i128) {
        2 => '__kf_sw_1: {
            hfi_colorformat = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            hfi_colorformat = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        16 => '__kf_sw_1: {
            hfi_colorformat = (((3 as i32)) as u32);
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            hfi_colorformat = (((4 as i32)) as u32);
            break '__kf_sw_1;
        },
        64 => '__kf_sw_1: {
            hfi_colorformat = (((5 as i32)) as u32);
            break '__kf_sw_1;
        },
        32 => '__kf_sw_1: {
            hfi_colorformat = (((6 as i32)) as u32);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            hfi_colorformat = (((7 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid colorformat %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"get_hfi_colorformat\0".as_ptr()) as *const u8), colorformat) };
                }
            }
            break '__kf_sw_1;
        },
    }
    return hfi_colorformat;
}

// source line 271
unsafe extern "C" fn get_hfi_region_flag(mut region: u32) -> u32 {
    match ((region) as i128) {
        1 => '__kf_sw_1: {
            return (((512 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((8192 as i32)) as u32);
        },
        3 => '__kf_sw_1: {
            return (((1024 as i32)) as u32);
        },
        4 => '__kf_sw_1: {
            return (((4096 as i32)) as u32);
        },
        5 => '__kf_sw_1: {
            return (((2048 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (0 as u32);
        },
    }
    0 as u32
}

// source line 291
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_hfi_buffer(mut inst: *mut msm_vidc_inst, mut buffer: *mut msm_vidc_buffer, mut buf: *mut hfi_buffer) -> i32 {
    memset(((buf) as *mut core::ffi::c_void), (0 as i32), (64u64));
    (*(buf)).r#type = hfi_buf_type_from_driver((*(inst)).domain, (*(buffer)).r#type);
    (*(buf)).index = (*(buffer)).index;
    (*(buf)).base_address = (*(buffer)).device_addr;
    (*(buf)).addr_offset = (0 as u32);
    (*(buf)).buffer_size = (*(buffer)).buffer_size;
    if (((((is_decode_session(inst)) as i32)) != 0) && ((((is_input_buffer((*(buffer)).r#type)) as i32)) != 0)) {
        (*(buf)).buffer_size = (((((*(buffer)).buffer_size).wrapping_add((255 as u32)))) & ((!((255 as u32)))));
    }
    (*(buf)).data_offset = (*(buffer)).data_offset;
    (*(buf)).data_size = (*(buffer)).data_size;
    if ((((*(buffer)).attr) & ((((2 as i32)) as u32)))) != 0 {
        { let __lp = ((&raw mut (*(buf)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((16 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if ((((*(buffer)).attr) & ((((4 as i32)) as u32)))) != 0 {
        { let __lp = ((&raw mut (*(buf)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if ((((*(buffer)).flags) & ((((16777216 as i32)) as u32)))) != 0 {
        { let __lp = ((&raw mut (*(buf)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((256 as i32)) as u32))); *__lp = __nv; __nv };
    }
    { let __lp = ((&raw mut (*(buf)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | (get_hfi_region_flag((*(buffer)).region))); *__lp = __nv; __nv };
    (*(buf)).timestamp = (*(buffer)).timestamp;
    return (0 as i32);
}

// source line 321
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hfi_create_header(mut packet: *mut u8, mut packet_size: u32, mut session_id: u32, mut header_id: u32) -> i32 {
    let mut hdr: *mut hfi_header = ((packet) as *mut hfi_header);
    if (((!(!(packet).is_null()))) || (((((packet_size) as u64)) < ((32u64))))) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"hfi_create_header\0".as_ptr()) as *const u8)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    memset(((hdr) as *mut core::ffi::c_void), (0 as i32), (32u64));
    (*(hdr)).size = (((32u64)) as u32);
    (*(hdr)).session_id = session_id;
    (*(hdr)).header_id = header_id;
    (*(hdr)).num_packets = (0 as u32);
    return (0 as i32);
}

// source line 340
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hfi_create_packet(mut packet: *mut u8, mut packet_size: u32, mut pkt_type: u32, mut pkt_flags: u32, mut payload_type: u32, mut port: u32, mut packet_id: u32, mut payload: *mut core::ffi::c_void, mut payload_size: u32) -> i32 {
    let mut hdr: *mut hfi_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_header);
    let mut pkt: *mut hfi_packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_packet);
    let mut pkt_size: u32 = 0 as u32;
    if (!(!(packet).is_null())) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"hfi_create_packet\0".as_ptr()) as *const u8)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    hdr = ((packet) as *mut hfi_header);
    if (((((*(hdr)).size) as u64)) < ((32u64))) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid hdr size %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"hfi_create_packet\0".as_ptr()) as *const u8), (*(hdr)).size) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    pkt = (((packet).wrapping_offset(((*(hdr)).size) as isize)) as *mut hfi_packet);
    pkt_size = (((((32u64)).wrapping_add(((payload_size) as u64)))) as u32);
    if ((packet_size) < ((((*(hdr)).size).wrapping_add(pkt_size)))) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid packet_size %d, %d %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"hfi_create_packet\0".as_ptr()) as *const u8), packet_size, (*(hdr)).size, pkt_size) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    memset(((pkt) as *mut core::ffi::c_void), (0 as i32), ((pkt_size) as u64));
    (*(pkt)).size = pkt_size;
    (*(pkt)).r#type = pkt_type;
    (*(pkt)).flags = pkt_flags;
    (*(pkt)).payload_info = payload_type;
    (*(pkt)).port = port;
    (*(pkt)).packet_id = packet_id;
    if (payload_size) != 0 {
        memcpy((((((pkt) as *mut u8)).wrapping_offset(((32u64)) as isize)) as *mut core::ffi::c_void), ((payload) as *const core::ffi::c_void), ((payload_size) as u64));
    }
    { let __lp = ((&raw mut (*(hdr)).num_packets)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    { let __lp = ((&raw mut (*(hdr)).size)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(pkt)).size); *__lp = __nv; __nv };
    return (0 as i32);
}

// source line 380
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hfi_packet_sys_init(mut core: *mut msm_vidc_core, mut pkt: *mut u8, mut pkt_size: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut payload: u32 = 0 as u32;
    let mut synx_client_data: [u32; 2] = core::mem::zeroed::<[u32; 2]>();
    '__lbl_err_sys_init: {
        rc = (0 as i32);
        payload = (0 as u32);
        rc = hfi_create_header(pkt, pkt_size, (0 as u32), { let __lp = ((&raw mut (*(core)).header_id)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old });
        if (rc) != 0 {
            break '__lbl_err_sys_init;
        }
        payload = (((1 as i32)) as u32);
        {
            if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: arch %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"hfi_packet_sys_init\0".as_ptr()) as *const u8), payload) };
            }
        }
        (*(core)).sys_init_id = { let __lp = ((&raw mut (*(core)).packet_id)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        rc = hfi_create_packet(pkt, pkt_size, (((16777217 as i32)) as u32), (((7 as i32)) as u32), (((1 as i32)) as u32), (0 as u32), (*(core)).sys_init_id, (((((&raw mut (payload))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32));
        if (rc) != 0 {
            break '__lbl_err_sys_init;
        }
        payload = (*(((*((*(core)).platform)).data).ubwc_config)).max_channels;
        {
            if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: ubwc max channels %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"hfi_packet_sys_init\0".as_ptr()) as *const u8), payload) };
            }
        }
        rc = hfi_create_packet(pkt, pkt_size, (((50331651 as i32)) as u32), (0 as u32), (((1 as i32)) as u32), (0 as u32), { let __lp = ((&raw mut (*(core)).packet_id)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }, (((((&raw mut (payload))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32));
        if (rc) != 0 {
            break '__lbl_err_sys_init;
        }
        payload = (*(((*((*(core)).platform)).data).ubwc_config)).mal_length;
        {
            if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: ubwc mal length %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"hfi_packet_sys_init\0".as_ptr()) as *const u8), payload) };
            }
        }
        rc = hfi_create_packet(pkt, pkt_size, (((50331652 as i32)) as u32), (0 as u32), (((1 as i32)) as u32), (0 as u32), { let __lp = ((&raw mut (*(core)).packet_id)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }, (((((&raw mut (payload))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32));
        if (rc) != 0 {
            break '__lbl_err_sys_init;
        }
        payload = (*(((*((*(core)).platform)).data).ubwc_config)).highest_bank_bit;
        {
            if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: ubwc hbb %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"hfi_packet_sys_init\0".as_ptr()) as *const u8), payload) };
            }
        }
        rc = hfi_create_packet(pkt, pkt_size, (((50331653 as i32)) as u32), (0 as u32), (((1 as i32)) as u32), (0 as u32), { let __lp = ((&raw mut (*(core)).packet_id)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }, (((((&raw mut (payload))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32));
        if (rc) != 0 {
            break '__lbl_err_sys_init;
        }
        payload = (*(((*((*(core)).platform)).data).ubwc_config)).bank_swzl_level;
        {
            if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: ubwc swzl1 %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"hfi_packet_sys_init\0".as_ptr()) as *const u8), payload) };
            }
        }
        rc = hfi_create_packet(pkt, pkt_size, (((50331654 as i32)) as u32), (0 as u32), (((1 as i32)) as u32), (0 as u32), { let __lp = ((&raw mut (*(core)).packet_id)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }, (((((&raw mut (payload))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32));
        if (rc) != 0 {
            break '__lbl_err_sys_init;
        }
        payload = (*(((*((*(core)).platform)).data).ubwc_config)).bank_swz2_level;
        {
            if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: ubwc swzl2 %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"hfi_packet_sys_init\0".as_ptr()) as *const u8), payload) };
            }
        }
        rc = hfi_create_packet(pkt, pkt_size, (((50331655 as i32)) as u32), (0 as u32), (((1 as i32)) as u32), (0 as u32), { let __lp = ((&raw mut (*(core)).packet_id)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }, (((((&raw mut (payload))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32));
        if (rc) != 0 {
            break '__lbl_err_sys_init;
        }
        payload = (*(((*((*(core)).platform)).data).ubwc_config)).bank_swz3_level;
        {
            if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: ubwc swzl3 %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"hfi_packet_sys_init\0".as_ptr()) as *const u8), payload) };
            }
        }
        rc = hfi_create_packet(pkt, pkt_size, (((50331656 as i32)) as u32), (0 as u32), (((1 as i32)) as u32), (0 as u32), { let __lp = ((&raw mut (*(core)).packet_id)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }, (((((&raw mut (payload))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32));
        if (rc) != 0 {
            break '__lbl_err_sys_init;
        }
        payload = (*(((*((*(core)).platform)).data).ubwc_config)).bank_spreading;
        {
            if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: ubwc bank spreading %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"hfi_packet_sys_init\0".as_ptr()) as *const u8), payload) };
            }
        }
        rc = hfi_create_packet(pkt, pkt_size, (((50331657 as i32)) as u32), (0 as u32), (((1 as i32)) as u32), (0 as u32), { let __lp = ((&raw mut (*(core)).packet_id)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }, (((((&raw mut (payload))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32));
        if (rc) != 0 {
            break '__lbl_err_sys_init;
        }
        if (((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((43 as i32)) as isize))).value) != 0 {
            (*((((&raw mut (synx_client_data))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = ((*(core)).synx_fence_data).client_id;
            (*((((&raw mut (synx_client_data))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = ((*(core)).synx_fence_data).client_flags;
            {
                if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: synx fence client id: %u client flags: %u\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"hfi_packet_sys_init\0".as_ptr()) as *const u8), (*((((&raw mut (synx_client_data))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (synx_client_data))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) };
                }
            }
            rc = hfi_create_packet(pkt, pkt_size, (((50331661 as i32)) as u32), (0 as u32), (((11 as i32)) as u32), (0 as u32), { let __lp = ((&raw mut (*(core)).packet_id)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }, (((((&raw mut (synx_client_data))) as *mut u32)) as *mut core::ffi::c_void), (((8 as u64)) as u32));
            if (rc) != 0 {
                break '__lbl_err_sys_init;
            }
        }
        {
            if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: System init packet created\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8)) };
            }
        }
        return rc;
    } // label: err_sys_init
    {
        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: create packet failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"hfi_packet_sys_init\0".as_ptr()) as *const u8)) };
        }
    }
    return rc;
    0 as i32
}

// source line 534
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hfi_packet_image_version(mut core: *mut msm_vidc_core, mut pkt: *mut u8, mut pkt_size: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_err_img_version: {
        rc = (0 as i32);
        rc = hfi_create_header(pkt, pkt_size, (0 as u32), { let __lp = ((&raw mut (*(core)).header_id)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old });
        if (rc) != 0 {
            break '__lbl_err_img_version;
        }
        rc = hfi_create_packet(pkt, pkt_size, (((50331649 as i32)) as u32), (((11 as i32)) as u32), (0 as u32), (0 as u32), { let __lp = ((&raw mut (*(core)).packet_id)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as u32));
        if (rc) != 0 {
            break '__lbl_err_img_version;
        }
        {
            if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Image version packet created\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8)) };
            }
        }
        return rc;
    } // label: err_img_version
    {
        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: create packet failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"hfi_packet_image_version\0".as_ptr()) as *const u8)) };
        }
    }
    return rc;
    0 as i32
}

// source line 566
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hfi_packet_sys_pc_prep(mut core: *mut msm_vidc_core, mut pkt: *mut u8, mut pkt_size: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_err_sys_pc: {
        rc = (0 as i32);
        rc = hfi_create_header(pkt, pkt_size, (0 as u32), { let __lp = ((&raw mut (*(core)).header_id)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old });
        if (rc) != 0 {
            break '__lbl_err_sys_pc;
        }
        rc = hfi_create_packet(pkt, pkt_size, (((16777218 as i32)) as u32), (0 as u32), (0 as u32), (0 as u32), { let __lp = ((&raw mut (*(core)).packet_id)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as u32));
        if (rc) != 0 {
            break '__lbl_err_sys_pc;
        }
        {
            if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Power collapse packet created\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8)) };
            }
        }
        return rc;
    } // label: err_sys_pc
    {
        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: create packet failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"hfi_packet_sys_pc_prep\0".as_ptr()) as *const u8)) };
        }
    }
    return rc;
    0 as i32
}

// source line 596
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hfi_packet_sys_debug_config(mut core: *mut msm_vidc_core, mut pkt: *mut u8, mut pkt_size: u32, mut debug_level: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut payload: u32 = 0 as u32;
    '__lbl_err_debug: {
        rc = (0 as i32);
        payload = (0 as u32);
        rc = hfi_create_header(pkt, pkt_size, (0 as u32), { let __lp = ((&raw mut (*(core)).header_id)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old });
        if (rc) != 0 {
            break '__lbl_err_debug;
        }
        payload = (*(core)).hfi_debug_config;
        rc = hfi_create_packet(pkt, pkt_size, (((50331658 as i32)) as u32), (0 as u32), (((9 as i32)) as u32), (0 as u32), { let __lp = ((&raw mut (*(core)).packet_id)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }, (((((&raw mut (payload))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32));
        if (rc) != 0 {
            break '__lbl_err_debug;
        }
        payload = debug_level;
        rc = hfi_create_packet(pkt, pkt_size, (((50331659 as i32)) as u32), (0 as u32), (((9 as i32)) as u32), (0 as u32), { let __lp = ((&raw mut (*(core)).packet_id)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }, (((((&raw mut (payload))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32));
        if (rc) != 0 {
            break '__lbl_err_debug;
        }
    } // label: err_debug
    if (rc) != 0 {
        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: create packet failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"hfi_packet_sys_debug_config\0".as_ptr()) as *const u8)) };
        }
    }
    return rc;
    0 as i32
}

// source line 641
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hfi_packet_sys_intraframe_powercollapse(mut core: *mut msm_vidc_core, mut pkt: *mut u8, mut pkt_size: u32, mut enable: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut payload: u32 = 0 as u32;
    '__lbl_err: {
        rc = (0 as i32);
        payload = (0 as u32);
        rc = hfi_create_header(pkt, pkt_size, (0 as u32), { let __lp = ((&raw mut (*(core)).header_id)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old });
        if (rc) != 0 {
            break '__lbl_err;
        }
        payload = enable;
        {
            if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: intra frame power collapse %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"hfi_packet_sys_intraframe_powercollapse\0".as_ptr()) as *const u8), payload) };
            }
        }
        rc = hfi_create_packet(pkt, pkt_size, (((50331650 as i32)) as u32), (0 as u32), (((1 as i32)) as u32), (0 as u32), { let __lp = ((&raw mut (*(core)).packet_id)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }, (((((&raw mut (payload))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32));
        if (rc) != 0 {
            break '__lbl_err;
        }
        {
            if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: IFPC packet created\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8)) };
            }
        }
        return rc;
    } // label: err
    {
        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: create packet failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"hfi_packet_sys_intraframe_powercollapse\0".as_ptr()) as *const u8)) };
        }
    }
    return rc;
    0 as i32
}

