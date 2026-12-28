// ===========================================================================
// LAYER 1: Module Core Logic — dp_mst_sim_helper
// Source: qcom/opensource/display-drivers/msm/dp/dp_mst_sim_helper.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_msm_drm_c0_t26_init_completion"]
    fn init_completion(x: *mut completion);
}

// source line 118
unsafe extern "C" fn dp_sideband_hex_dump(mut name: *const u8, mut address: u32, mut buffer: *mut u8, mut size: u64) {
}

// source line 124
unsafe extern "C" fn dp_mst_sim_msg_header_crc4(mut data: *const u8, mut num_nibbles: u64) -> u8 {
    let mut bitmask: u8 = (((128 as i32)) as u8);
    let mut bitshift: u8 = (((7 as i32)) as u8);
    let mut array_index: u8 = (0 as u8);
    let mut number_of_bits: i32 = ((((num_nibbles).wrapping_mul((((4 as i32)) as u64)))) as i32);
    let mut remainder: u8 = (0 as u8);
    '__kf_loop_1: while ((number_of_bits) != ((0 as i32))) {
        { let __old = number_of_bits; let __nv = (__old).wrapping_sub(1); number_of_bits = __nv; __old };
        { let __old = remainder; let __nv = ((((__old) as i32) << (((1 as i32)) as u32)) as u8); remainder = __nv; __nv };
        { let __old = remainder; let __nv = (__old | ((((((((((*(data).wrapping_offset((array_index) as isize))) as i32)) & (((bitmask) as i32)))) >> ((((bitshift) as i32)) as u32))) as u8))); remainder = __nv; __nv };
        { let __old = bitmask; let __nv = ((((__old) as i32) >> (((1 as i32)) as u32)) as u8); bitmask = __nv; __nv };
        { let __old = bitshift; let __nv = (__old).wrapping_sub(1); bitshift = __nv; __old };
        if ((((bitmask) as i32)) == ((0 as i32))) {
            bitmask = (((128 as i32)) as u8);
            bitshift = (((7 as i32)) as u8);
            { let __old = array_index; let __nv = (__old).wrapping_add(1); array_index = __nv; __old };
        }
        if ((((((remainder) as i32)) & ((16 as i32)))) == ((16 as i32))) {
            { let __old = remainder; let __nv = (__old ^ ((((19 as i32)) as u8))); remainder = __nv; __nv };
        }
    }
    number_of_bits = (4 as i32);
    '__kf_loop_2: while ((number_of_bits) != ((0 as i32))) {
        { let __old = number_of_bits; let __nv = (__old).wrapping_sub(1); number_of_bits = __nv; __old };
        { let __old = remainder; let __nv = ((((__old) as i32) << (((1 as i32)) as u32)) as u8); remainder = __nv; __nv };
        if ((((((remainder) as i32)) & ((16 as i32)))) != ((0 as i32))) {
            { let __old = remainder; let __nv = (__old ^ ((((19 as i32)) as u8))); remainder = __nv; __nv };
        }
    }
    return remainder;
}

// source line 158
unsafe extern "C" fn dp_mst_sim_msg_data_crc4(mut data: *const u8, mut number_of_bytes: u8) -> u8 {
    let mut bitmask: u8 = (((128 as i32)) as u8);
    let mut bitshift: u8 = (((7 as i32)) as u8);
    let mut array_index: u8 = (0 as u8);
    let mut number_of_bits: i32 = ((((number_of_bytes) as i32)).wrapping_mul((8 as i32)));
    let mut remainder: u16 = (0 as u16);
    '__kf_loop_1: while ((number_of_bits) != ((0 as i32))) {
        { let __old = number_of_bits; let __nv = (__old).wrapping_sub(1); number_of_bits = __nv; __old };
        { let __old = remainder; let __nv = ((((__old) as i32) << (((1 as i32)) as u32)) as u16); remainder = __nv; __nv };
        { let __old = remainder; let __nv = (__old | ((((((((((*(data).wrapping_offset((array_index) as isize))) as i32)) & (((bitmask) as i32)))) >> ((((bitshift) as i32)) as u32))) as u16))); remainder = __nv; __nv };
        { let __old = bitmask; let __nv = ((((__old) as i32) >> (((1 as i32)) as u32)) as u8); bitmask = __nv; __nv };
        { let __old = bitshift; let __nv = (__old).wrapping_sub(1); bitshift = __nv; __old };
        if ((((bitmask) as i32)) == ((0 as i32))) {
            bitmask = (((128 as i32)) as u8);
            bitshift = (((7 as i32)) as u8);
            { let __old = array_index; let __nv = (__old).wrapping_add(1); array_index = __nv; __old };
        }
        if ((((((remainder) as i32)) & ((256 as i32)))) == ((256 as i32))) {
            { let __old = remainder; let __nv = (__old ^ ((((213 as i32)) as u16))); remainder = __nv; __nv };
        }
    }
    number_of_bits = (8 as i32);
    '__kf_loop_2: while ((number_of_bits) != ((0 as i32))) {
        { let __old = number_of_bits; let __nv = (__old).wrapping_sub(1); number_of_bits = __nv; __old };
        { let __old = remainder; let __nv = ((((__old) as i32) << (((1 as i32)) as u32)) as u16); remainder = __nv; __nv };
        if ((((((remainder) as i32)) & ((256 as i32)))) != ((0 as i32))) {
            { let __old = remainder; let __nv = (__old ^ ((((213 as i32)) as u16))); remainder = __nv; __nv };
        }
    }
    return ((((((remainder) as i32)) & ((255 as i32)))) as u8);
}

// source line 192
unsafe extern "C" fn dp_mst_sim_decode_sideband_msg_hdr(mut hdr: *mut drm_dp_sideband_msg_hdr, mut buf: *mut u8, mut buflen: i32, mut hdrlen: *mut u8) -> bool {
    let mut crc4: u8 = 0 as u8;
    let mut len: u8 = 0 as u8;
    let mut i: i32 = 0 as i32;
    let mut idx: u8 = 0 as u8;
    if (((((*(buf).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((0 as i32))) {
        return ((0 as i32)) != 0;
    }
    len = (((3 as i32)) as u8);
    { let __old = len; let __nv = __old.wrapping_add((({ let __a: i32 = (((((((*(buf).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((240 as i32)))) >> (((4 as i32)) as u32)); let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u8)); len = __nv; __nv };
    if ((((len) as i32)) > (buflen)) {
        return ((0 as i32)) != 0;
    }
    crc4 = dp_mst_sim_msg_header_crc4(((buf) as *const u8), ((((((((len) as i32)).wrapping_mul((2 as i32)))).wrapping_sub((1 as i32)))) as u64));
    if ((((((crc4) as i32)) & ((15 as i32)))) != ((((((*(buf).wrapping_offset((((((len) as i32)).wrapping_sub((1 as i32)))) as isize))) as i32)) & ((15 as i32))))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[d][%-4d]crc4 mismatch 0x%x 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((crc4) as i32), (((*(buf).wrapping_offset((((((len) as i32)).wrapping_sub((1 as i32)))) as isize))) as i32));
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]crc4 mismatch 0x%x 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((crc4) as i32), (((*(buf).wrapping_offset((((((len) as i32)).wrapping_sub((1 as i32)))) as isize))) as i32));
                } else {
                    (0 as i32);
                }
            }
        }
        return ((0 as i32)) != 0;
    }
    (*(hdr)).lct = (((((((((*(buf).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((240 as i32)))) >> (((4 as i32)) as u32))) as u8);
    (*(hdr)).lcr = (((((((*(buf).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((15 as i32)))) as u8);
    idx = (((1 as i32)) as u8);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ({ let __a: i32 = (((*(hdr)).lct) as i32); let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }))) { break '__kf_loop_1; }
            (*((((&raw mut (*(hdr)).rad)) as *mut u8)).wrapping_offset((i) as isize)) = (*(buf).wrapping_offset(({ let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }) as isize));
        }
    }
    (*(hdr)).broadcast = ((((((((*(buf).wrapping_offset((idx) as isize))) as i32)) >> (((7 as i32)) as u32))) & ((1 as i32)))) != 0;
    (*(hdr)).path_msg = ((((((((*(buf).wrapping_offset((idx) as isize))) as i32)) >> (((6 as i32)) as u32))) & ((1 as i32)))) != 0;
    (*(hdr)).msg_len = (((((((*(buf).wrapping_offset((idx) as isize))) as i32)) & ((63 as i32)))) as u8);
    { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
    (*(hdr)).somt = ((((((((*(buf).wrapping_offset((idx) as isize))) as i32)) >> (((7 as i32)) as u32))) & ((1 as i32)))) != 0;
    (*(hdr)).eomt = ((((((((*(buf).wrapping_offset((idx) as isize))) as i32)) >> (((6 as i32)) as u32))) & ((1 as i32)))) != 0;
    (*(hdr)).seqno = ((((((((*(buf).wrapping_offset((idx) as isize))) as i32)) >> (((4 as i32)) as u32))) & ((1 as i32)))) != 0;
    { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
    (*(hdrlen)) = idx;
    return ((1 as i32)) != 0;
}

// source line 230
unsafe extern "C" fn dp_mst_sim_sideband_msg_build(mut msg: *mut drm_dp_sideband_msg_rx, mut replybuf: *mut u8, mut replybuflen: u8, mut hdr: bool) -> bool {
    let mut ret: i32 = 0 as i32;
    let mut crc4: u8 = 0 as u8;
    if hdr {
        let mut hdrlen: u8 = 0 as u8;
        let mut recv_hdr: drm_dp_sideband_msg_hdr = core::mem::zeroed::<drm_dp_sideband_msg_hdr>();
        ret = ((dp_mst_sim_decode_sideband_msg_hdr((((&raw mut (recv_hdr))) as *mut drm_dp_sideband_msg_hdr), replybuf, ((replybuflen) as i32), (((&raw mut (hdrlen))) as *mut u8))) as i32);
        if ((ret) == ((0 as i32))) {
            return ((0 as i32)) != 0;
        }
        if (((!((recv_hdr).somt))) && ((!((*(msg)).have_somt)))) {
            return ((0 as i32)) != 0;
        }
        (*(msg)).curchunk_len = (recv_hdr).msg_len;
        (*(msg)).curchunk_hdrlen = hdrlen;
        if ((((((recv_hdr).somt) as i32)) != 0) && (((((*(msg)).have_somt) as i32)) != 0)) {
            return ((0 as i32)) != 0;
        }
        if (recv_hdr).somt {
            memcpy((((((&raw mut (*(msg)).initial_hdr)) as *mut drm_dp_sideband_msg_hdr)) as *mut core::ffi::c_void), (((((&raw mut (recv_hdr))) as *mut drm_dp_sideband_msg_hdr)) as *const core::ffi::c_void), (16u64));
            (*(msg)).have_somt = ((1 as i32)) != 0;
        }
        if (recv_hdr).eomt {
            (*(msg)).have_eomt = ((1 as i32)) != 0;
        }
        (*(msg)).curchunk_idx = (({ let mut __UNIQUE_ID_x__719: u8 = (*(msg)).curchunk_len;
let mut __UNIQUE_ID_y__720: u8 = ((((((replybuflen) as i32)).wrapping_sub(((hdrlen) as i32)))) as u8);
{
    {
    }
}
(if ((((__UNIQUE_ID_x__719) as i32)) < (((__UNIQUE_ID_y__720) as i32))) { ((__UNIQUE_ID_x__719) as i32) } else { ((__UNIQUE_ID_y__720) as i32) }) }) as u8);
        memcpy((((((((((&raw mut (*(msg)).chunk)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((replybuf).wrapping_offset((((hdrlen) as i32)) as isize)) as *const core::ffi::c_void), (((*(msg)).curchunk_idx) as u64));
    } else {
        memcpy((((((((((&raw mut (*(msg)).chunk)) as *mut u8)).wrapping_offset(((*(msg)).curchunk_idx) as isize))) as *mut u8)) as *mut core::ffi::c_void), ((replybuf) as *const core::ffi::c_void), ((replybuflen) as u64));
        { let __lp = ((&raw mut (*(msg)).curchunk_idx)) as *mut u8; let __old = *__lp; let __nv = __old.wrapping_add(((((replybuflen) as i32)) as u8)); *__lp = __nv; __nv };
    }
    if (((((*(msg)).curchunk_idx) as i32)) >= ((((*(msg)).curchunk_len) as i32))) {
        crc4 = dp_mst_sim_msg_data_crc4((((((&raw mut (*(msg)).chunk)) as *mut u8)) as *const u8), (((((((*(msg)).curchunk_len) as i32)).wrapping_sub((1 as i32)))) as u8));
        memcpy((((((((((&raw mut (*(msg)).msg)) as *mut u8)).wrapping_offset(((*(msg)).curlen) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(msg)).chunk)) as *mut u8)) as *const core::ffi::c_void), (((((((*(msg)).curchunk_len) as i32)).wrapping_sub((1 as i32)))) as u64));
        { let __lp = ((&raw mut (*(msg)).curlen)) as *mut u8; let __old = *__lp; let __nv = __old.wrapping_add((((((((*(msg)).curchunk_len) as i32)).wrapping_sub((1 as i32)))) as u8)); *__lp = __nv; __nv };
    }
    return ((1 as i32)) != 0;
}

// source line 288
unsafe extern "C" fn dp_mst_sim_encode_sideband_msg_hdr(mut hdr: *mut drm_dp_sideband_msg_hdr, mut buf: *mut u8, mut len: *mut i32) {
    let mut idx: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut crc4: u8 = 0 as u8;
    (*(buf).wrapping_offset(({ let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }) as isize)) = (((((((((((*(hdr)).lct) as i32)) & ((15 as i32)))) << (((4 as i32)) as u32))) | ((((((*(hdr)).lcr) as i32)) & ((15 as i32)))))) as u8);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ({ let __a: i32 = (((*(hdr)).lct) as i32); let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }))) { break '__kf_loop_1; }
            (*(buf).wrapping_offset(({ let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }) as isize)) = (*((((&raw mut (*(hdr)).rad)) as *mut u8)).wrapping_offset((i) as isize));
        }
    }
    (*(buf).wrapping_offset(({ let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }) as isize)) = (((((((((((*(hdr)).broadcast) as i32)) << (((7 as i32)) as u32))) | ((((((*(hdr)).path_msg) as i32)) << (((6 as i32)) as u32))))) | ((((((*(hdr)).msg_len) as i32)) & ((63 as i32)))))) as u8);
    (*(buf).wrapping_offset(({ let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }) as isize)) = (((((((((((*(hdr)).somt) as i32)) << (((7 as i32)) as u32))) | ((((((*(hdr)).eomt) as i32)) << (((6 as i32)) as u32))))) | ((((((*(hdr)).seqno) as i32)) << (((4 as i32)) as u32))))) as u8);
    crc4 = dp_mst_sim_msg_header_crc4(((buf) as *const u8), ((((((idx).wrapping_mul((2 as i32)))).wrapping_sub((1 as i32)))) as u64));
    { let __lp = (((buf).wrapping_offset((((idx).wrapping_sub((1 as i32)))) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((crc4) as i32)) & ((15 as i32)))) as u8))); *__lp = __nv; __nv };
    (*(len)) = idx;
}

// source line 308
unsafe extern "C" fn dp_get_one_sb_msg(mut msg: *mut drm_dp_sideband_msg_rx, mut aux_msg: *mut drm_dp_aux_msg) -> bool {
    let mut ret: i32 = 0 as i32;
    if (!((*(msg)).have_somt)) {
        ret = ((dp_mst_sim_sideband_msg_build(msg, (((*(aux_msg)).buffer) as *mut u8), (((*(aux_msg)).size) as u8), ((1 as i32)) != 0)) as i32);
        if (!((ret) != 0)) {
            {
                {
                    let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]sideband hdr build failed\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]sideband hdr build failed\n\0".as_ptr()) as *const u8), ((b"dp_get_one_sb_msg\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            return ((0 as i32)) != 0;
        }
    } else {
        ret = ((dp_mst_sim_sideband_msg_build(msg, (((*(aux_msg)).buffer) as *mut u8), (((*(aux_msg)).size) as u8), ((0 as i32)) != 0)) as i32);
        if (!((ret) != 0)) {
            {
                {
                    let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]sideband msg build failed\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]sideband msg build failed\n\0".as_ptr()) as *const u8), ((b"dp_get_one_sb_msg\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            return ((0 as i32)) != 0;
        }
    }
    return ((1 as i32)) != 0;
}

// source line 332
unsafe extern "C" fn dp_sideband_build_nak_rep(mut ctx: *mut dp_mst_sim_context) -> i32 {
    let mut msg: *mut drm_dp_sideband_msg_rx = (((&raw mut (*(ctx)).down_req)) as *mut drm_dp_sideband_msg_rx);
    let mut buf: *mut u8 = (((&raw mut ((*(ctx)).down_rep).msg)) as *mut u8);
    let mut idx: i32 = (0 as i32);
    (*(buf).wrapping_offset((idx) as isize)) = (((((((*((((&raw mut (*(msg)).msg)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) | ((128 as i32)))) as u8);
    { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
    memcpy(((((((buf).wrapping_offset((idx) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(ctx)).guid)) as *mut u8)) as *const core::ffi::c_void), (((16 as i32)) as u64));
    { let __old = idx; let __nv = __old.wrapping_add((16 as i32)); idx = __nv; __nv };
    (*(buf).wrapping_offset((idx) as isize)) = (((4 as i32)) as u8);
    { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
    (*(buf).wrapping_offset((idx) as isize)) = (0 as u8);
    { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
    return idx;
}

// source line 355
unsafe extern "C" fn dp_sideband_build_link_address_rep(mut ctx: *mut dp_mst_sim_context) -> i32 {
    let mut port: *mut dp_mst_sim_port = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mst_sim_port);
    let mut buf: *mut u8 = (((&raw mut ((*(ctx)).down_rep).msg)) as *mut u8);
    let mut idx: i32 = (0 as i32);
    let mut i: u32 = 0 as u32;
    let mut tmp: u32 = 0 as u32;
    (*(buf).wrapping_offset((idx) as isize)) = (((1 as i32)) as u8);
    { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
    memcpy(((((((buf).wrapping_offset((idx) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(ctx)).guid)) as *mut u8)) as *const core::ffi::c_void), (((16 as i32)) as u64));
    { let __old = idx; let __nv = __old.wrapping_add((16 as i32)); idx = __nv; __nv };
    (*(buf).wrapping_offset((idx) as isize)) = (((*(ctx)).port_num) as u8);
    { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(ctx)).port_num))) { break '__kf_loop_1; }
            port = (((((*(ctx)).ports).wrapping_offset((i) as isize))) as *mut dp_mst_sim_port);
            tmp = (0 as u32);
            if (*(port)).input {
                { let __old = tmp; let __nv = (__old | ((((128 as i32)) as u32))); tmp = __nv; __nv };
            }
            { let __old = tmp; let __nv = (__old | ((((((((*(port)).pdt) as i32)) << (((4 as i32)) as u32))) as u32))); tmp = __nv; __nv };
            { let __old = tmp; let __nv = (__old | (((i) & ((((15 as i32)) as u32))))); tmp = __nv; __nv };
            (*(buf).wrapping_offset((idx) as isize)) = ((tmp) as u8);
            { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
            tmp = (0 as u32);
            if (*(port)).mcs {
                { let __old = tmp; let __nv = (__old | ((((128 as i32)) as u32))); tmp = __nv; __nv };
            }
            if (*(port)).ddps {
                { let __old = tmp; let __nv = (__old | ((((64 as i32)) as u32))); tmp = __nv; __nv };
            }
            if (*(port)).input {
                (*(buf).wrapping_offset((idx) as isize)) = ((tmp) as u8);
                { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
                continue '__kf_loop_1;
            }
            if (*(port)).ldps {
                { let __old = tmp; let __nv = (__old | ((((32 as i32)) as u32))); tmp = __nv; __nv };
            }
            (*(buf).wrapping_offset((idx) as isize)) = ((tmp) as u8);
            { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
            (*(buf).wrapping_offset((idx) as isize)) = (*(port)).dpcd_rev;
            { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
            memcpy(((((((buf).wrapping_offset((idx) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(port)).peer_guid)) as *mut u8)) as *const core::ffi::c_void), (((16 as i32)) as u64));
            { let __old = idx; let __nv = __old.wrapping_add((16 as i32)); idx = __nv; __nv };
            (*(buf).wrapping_offset((idx) as isize)) = (((((((((*(port)).num_sdp_streams) as i32)) << (((4 as i32)) as u32))) | ((((*(port)).num_sdp_stream_sinks) as i32)))) as u8);
            { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
        }
    }
    return idx;
}

// source line 414
unsafe extern "C" fn dp_sideband_build_remote_i2c_read_rep(mut ctx: *mut dp_mst_sim_context) -> i32 {
    let mut port: *mut dp_mst_sim_port = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mst_sim_port);
    let mut i2c_read: drm_dp_remote_i2c_read = core::mem::zeroed::<drm_dp_remote_i2c_read>();
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut idx: i32 = 0 as i32;
    let mut i: u32 = 0 as u32;
    let mut start: u32 = 0 as u32;
    let mut len: u32 = 0 as u32;
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_err: {
        buf = (((&raw mut ((*(ctx)).down_req).msg)) as *mut u8);
        idx = (1 as i32);
        (i2c_read).num_transactions = (((((((*(buf).wrapping_offset((idx) as isize))) as i32)) & ((3 as i32)))) as u8);
        (i2c_read).port_number = (((((((*(buf).wrapping_offset((idx) as isize))) as i32)) >> (((4 as i32)) as u32))) as u8);
        { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
        if (((((i2c_read).port_number) as u32)) >= ((*(ctx)).port_num)) {
            break '__lbl_err;
        }
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((i2c_read).num_transactions) as u32)))) { break '__kf_loop_1; }
                ((*((((&raw mut (i2c_read).transactions)) as *mut drm_dp_remote_i2c_read_tx)).wrapping_offset((i) as isize))).i2c_dev_id = (((((((*(buf).wrapping_offset((idx) as isize))) as i32)) & ((127 as i32)))) as u8);
                { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
                ((*((((&raw mut (i2c_read).transactions)) as *mut drm_dp_remote_i2c_read_tx)).wrapping_offset((i) as isize))).num_bytes = (*(buf).wrapping_offset((idx) as isize));
                { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
                ((*((((&raw mut (i2c_read).transactions)) as *mut drm_dp_remote_i2c_read_tx)).wrapping_offset((i) as isize))).bytes = ((((buf).wrapping_offset((idx) as isize))) as *mut u8);
                { let __old = idx; let __nv = __old.wrapping_add(((((*((((&raw mut (i2c_read).transactions)) as *mut drm_dp_remote_i2c_read_tx)).wrapping_offset((i) as isize))).num_bytes) as i32)); idx = __nv; __nv };
                ((*((((&raw mut (i2c_read).transactions)) as *mut drm_dp_remote_i2c_read_tx)).wrapping_offset((i) as isize))).no_stop_bit = (((((((((*(buf).wrapping_offset((idx) as isize))) as i32)) >> (((4 as i32)) as u32))) & ((1 as i32)))) as u8);
                ((*((((&raw mut (i2c_read).transactions)) as *mut drm_dp_remote_i2c_read_tx)).wrapping_offset((i) as isize))).i2c_transaction_delay = (((((((*(buf).wrapping_offset((idx) as isize))) as i32)) & ((15 as i32)))) as u8);
                { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
            }
        }
        (i2c_read).read_i2c_device_id = (*(buf).wrapping_offset((idx) as isize));
        { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
        (i2c_read).num_bytes_read = (*(buf).wrapping_offset((idx) as isize));
        { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
        port = (((((*(ctx)).ports).wrapping_offset(((i2c_read).port_number) as isize))) as *mut dp_mst_sim_port);
        if (((((i2c_read).num_transactions) as i32)) == ((1 as i32))) {
            if ((((((((*((((&raw mut (i2c_read).transactions)) as *mut drm_dp_remote_i2c_read_tx)).wrapping_offset(((0 as i32)) as isize))).i2c_dev_id) as i32)) != ((80 as i32)))) || (((((((*((((&raw mut (i2c_read).transactions)) as *mut drm_dp_remote_i2c_read_tx)).wrapping_offset(((0 as i32)) as isize))).num_bytes) as i32)) != ((1 as i32))))) {
                {
                    {
                        ipc_logging_context = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context, ((b"[e][%-4d]unsupported i2c address\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                    }
                    { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]unsupported i2c address\n\0".as_ptr()) as *const u8), ((b"dp_sideband_build_remote_i2c_read_rep\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                }
                break '__lbl_err;
            }
            start = (((*(((*((((&raw mut (i2c_read).transactions)) as *mut drm_dp_remote_i2c_read_tx)).wrapping_offset(((0 as i32)) as isize))).bytes).wrapping_offset(((0 as i32)) as isize))) as u32);
        } else {
            if (((((i2c_read).num_transactions) as i32)) == ((2 as i32))) {
                if ((((((((((((*((((&raw mut (i2c_read).transactions)) as *mut drm_dp_remote_i2c_read_tx)).wrapping_offset(((0 as i32)) as isize))).i2c_dev_id) as i32)) != ((48 as i32)))) || (((((((*((((&raw mut (i2c_read).transactions)) as *mut drm_dp_remote_i2c_read_tx)).wrapping_offset(((0 as i32)) as isize))).num_bytes) as i32)) != ((1 as i32)))))) || (((((((*((((&raw mut (i2c_read).transactions)) as *mut drm_dp_remote_i2c_read_tx)).wrapping_offset(((1 as i32)) as isize))).i2c_dev_id) as i32)) != ((80 as i32)))))) || (((((((*((((&raw mut (i2c_read).transactions)) as *mut drm_dp_remote_i2c_read_tx)).wrapping_offset(((1 as i32)) as isize))).num_bytes) as i32)) != ((1 as i32))))) {
                    {
                        {
                            ipc_logging_context__1 = get_ipc_log_context();
                            ipc_log_string(ipc_logging_context__1, ((b"[e][%-4d]unsupported i2c address\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                        }
                        { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]unsupported i2c address\n\0".as_ptr()) as *const u8), ((b"dp_sideband_build_remote_i2c_read_rep\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                    }
                    break '__lbl_err;
                }
                start = (((((((((((*(((*((((&raw mut (i2c_read).transactions)) as *mut drm_dp_remote_i2c_read_tx)).wrapping_offset(((0 as i32)) as isize))).bytes).wrapping_offset(((0 as i32)) as isize))) as i32)).wrapping_mul((128 as i32)))).wrapping_mul((2 as i32)))).wrapping_add((((*(((*((((&raw mut (i2c_read).transactions)) as *mut drm_dp_remote_i2c_read_tx)).wrapping_offset(((1 as i32)) as isize))).bytes).wrapping_offset(((0 as i32)) as isize))) as i32)))) as u32);
            } else {
                {
                    {
                        ipc_logging_context__2 = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context__2, ((b"[e][%-4d]unsupported i2c transaction\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                    }
                    { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]unsupported i2c transaction\n\0".as_ptr()) as *const u8), ((b"dp_sideband_build_remote_i2c_read_rep\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                }
                break '__lbl_err;
            }
        }
        len = (((i2c_read).num_bytes_read) as u32);
        if ((((start).wrapping_add(len))) > ((*(port)).edid_size)) {
            {
                {
                    ipc_logging_context__3 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__3, ((b"[e][%-4d]edid data exceeds maximum\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]edid data exceeds maximum\n\0".as_ptr()) as *const u8), ((b"dp_sideband_build_remote_i2c_read_rep\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            break '__lbl_err;
        }
        buf = (((&raw mut ((*(ctx)).down_rep).msg)) as *mut u8);
        idx = (0 as i32);
        (*(buf).wrapping_offset((idx) as isize)) = (((34 as i32)) as u8);
        { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
        (*(buf).wrapping_offset((idx) as isize)) = (i2c_read).port_number;
        { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
        (*(buf).wrapping_offset((idx) as isize)) = ((len) as u8);
        { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
        memcpy(((((((buf).wrapping_offset((idx) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((((*(port)).edid).wrapping_offset((start) as isize))) as *const u8)) as *const core::ffi::c_void), ((len) as u64));
        { let __old = idx; let __nv = __old.wrapping_add(((len) as i32)); idx = __nv; __nv };
        return idx;
    } // label: err
    return dp_sideband_build_nak_rep(ctx);
    0 as i32
}

// source line 507
unsafe extern "C" fn dp_sideband_build_enum_path_resources_rep(mut ctx: *mut dp_mst_sim_context) -> i32 {
    let mut port: *mut dp_mst_sim_port = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mst_sim_port);
    let mut port_num: u8 = 0 as u8;
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut idx: i32 = 0 as i32;
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_err: {
        buf = (((&raw mut ((*(ctx)).down_req).msg)) as *mut u8);
        port_num = (((((((*(buf).wrapping_offset(((1 as i32)) as isize))) as i32)) >> (((4 as i32)) as u32))) as u8);
        if ((((port_num) as u32)) >= ((*(ctx)).port_num)) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid port num\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid port num\n\0".as_ptr()) as *const u8), ((b"dp_sideband_build_enum_path_resources_rep\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            break '__lbl_err;
        }
        port = (((((*(ctx)).ports).wrapping_offset((port_num) as isize))) as *mut dp_mst_sim_port);
        buf = (((&raw mut ((*(ctx)).down_rep).msg)) as *mut u8);
        idx = (0 as i32);
        (*(buf).wrapping_offset((idx) as isize)) = (((16 as i32)) as u8);
        { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
        (*(buf).wrapping_offset((idx) as isize)) = ((((((port_num) as i32)) << (((4 as i32)) as u32))) as u8);
        { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
        (*(buf).wrapping_offset((idx) as isize)) = (((((((*(port)).full_pbn) as i32)) >> (((8 as i32)) as u32))) as u8);
        { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
        (*(buf).wrapping_offset((idx) as isize)) = (((((((*(port)).full_pbn) as i32)) & ((255 as i32)))) as u8);
        { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
        (*(buf).wrapping_offset((idx) as isize)) = (((((((*(port)).avail_pbn) as i32)) >> (((8 as i32)) as u32))) as u8);
        { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
        (*(buf).wrapping_offset((idx) as isize)) = (((((((*(port)).avail_pbn) as i32)) & ((255 as i32)))) as u8);
        { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
        return idx;
    } // label: err
    return dp_sideband_build_nak_rep(ctx);
    0 as i32
}

// source line 551
unsafe extern "C" fn dp_sideband_build_allocate_payload_rep(mut ctx: *mut dp_mst_sim_context) -> i32 {
    let mut allocate_payload: drm_dp_allocate_payload = core::mem::zeroed::<drm_dp_allocate_payload>();
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut idx: i32 = 0 as i32;
    let mut i: u32 = 0 as u32;
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_err: {
        buf = (((&raw mut ((*(ctx)).down_req).msg)) as *mut u8);
        idx = (1 as i32);
        (allocate_payload).port_number = (((((((*(buf).wrapping_offset((idx) as isize))) as i32)) >> (((4 as i32)) as u32))) as u8);
        (allocate_payload).number_sdp_streams = (((((((*(buf).wrapping_offset((idx) as isize))) as i32)) & ((15 as i32)))) as u8);
        { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
        (allocate_payload).vcpi = (*(buf).wrapping_offset((idx) as isize));
        { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
        (allocate_payload).pbn = (((((((((*(buf).wrapping_offset((idx) as isize))) as i32)) << (((8 as i32)) as u32))) | ((((*(buf).wrapping_offset((((idx).wrapping_add((1 as i32)))) as isize))) as i32)))) as u16);
        { let __old = idx; let __nv = __old.wrapping_add((2 as i32)); idx = __nv; __nv };
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((({ let __a: i32 = (((allocate_payload).number_sdp_streams) as i32); let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u32)))) { break '__kf_loop_1; }
                (*((((&raw mut (allocate_payload).sdp_stream_sink)) as *mut u8)).wrapping_offset((((i).wrapping_mul((((2 as i32)) as u32)))) as isize)) = (((((((*(buf).wrapping_offset((idx) as isize))) as i32)) >> (((4 as i32)) as u32))) as u8);
                (*((((&raw mut (allocate_payload).sdp_stream_sink)) as *mut u8)).wrapping_offset((((((i).wrapping_mul((((2 as i32)) as u32)))).wrapping_add((((1 as i32)) as u32)))) as isize)) = (((((((*(buf).wrapping_offset((idx) as isize))) as i32)) & ((15 as i32)))) as u8);
                { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
            }
        }
        if ((((((allocate_payload).number_sdp_streams) as i32)) & ((1 as i32)))) != 0 {
            i = (((((((allocate_payload).number_sdp_streams) as i32)).wrapping_sub((1 as i32)))) as u32);
            (*((((&raw mut (allocate_payload).sdp_stream_sink)) as *mut u8)).wrapping_offset((i) as isize)) = (((((((*(buf).wrapping_offset((idx) as isize))) as i32)) >> (((4 as i32)) as u32))) as u8);
            { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
        }
        if (((((allocate_payload).port_number) as u32)) >= ((*(ctx)).port_num)) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid port num\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid port num\n\0".as_ptr()) as *const u8), ((b"dp_sideband_build_allocate_payload_rep\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            break '__lbl_err;
        }
        buf = (((&raw mut ((*(ctx)).down_rep).msg)) as *mut u8);
        idx = (0 as i32);
        (*(buf).wrapping_offset((idx) as isize)) = (((17 as i32)) as u8);
        { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
        (*(buf).wrapping_offset((idx) as isize)) = (allocate_payload).port_number;
        { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
        (*(buf).wrapping_offset((idx) as isize)) = (allocate_payload).vcpi;
        { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
        (*(buf).wrapping_offset((idx) as isize)) = (((((((allocate_payload).pbn) as i32)) >> (((8 as i32)) as u32))) as u8);
        { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
        (*(buf).wrapping_offset((idx) as isize)) = (((((((allocate_payload).pbn) as i32)) & ((255 as i32)))) as u8);
        { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
        return idx;
    } // label: err
    return dp_sideband_build_nak_rep(ctx);
    0 as i32
}

// source line 611
unsafe extern "C" fn dp_sideband_build_power_updown_phy_rep(mut ctx: *mut dp_mst_sim_context) -> i32 {
    let mut port_num: u8 = 0 as u8;
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut idx: i32 = 0 as i32;
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_err: {
        buf = (((&raw mut ((*(ctx)).down_req).msg)) as *mut u8);
        port_num = (((((((*(buf).wrapping_offset(((1 as i32)) as isize))) as i32)) >> (((4 as i32)) as u32))) as u8);
        if ((((port_num) as u32)) >= ((*(ctx)).port_num)) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid port num\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid port num\n\0".as_ptr()) as *const u8), ((b"dp_sideband_build_power_updown_phy_rep\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            break '__lbl_err;
        }
        buf = (((&raw mut ((*(ctx)).down_rep).msg)) as *mut u8);
        idx = (0 as i32);
        (*(buf).wrapping_offset((idx) as isize)) = (*((((&raw mut ((*(ctx)).down_req).msg)) as *mut u8)).wrapping_offset(((0 as i32)) as isize));
        { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
        (*(buf).wrapping_offset((idx) as isize)) = port_num;
        { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
        return idx;
    } // label: err
    return dp_sideband_build_nak_rep(ctx);
    0 as i32
}

// source line 640
unsafe extern "C" fn dp_sideband_build_clear_payload_id_table_rep(mut ctx: *mut dp_mst_sim_context) -> i32 {
    let mut buf: *mut u8 = (((&raw mut ((*(ctx)).down_rep).msg)) as *mut u8);
    let mut idx: i32 = (0 as i32);
    (*(buf).wrapping_offset((idx) as isize)) = (((20 as i32)) as u8);
    { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
    return idx;
}

// source line 652
unsafe extern "C" fn dp_sideband_build_connection_notify_req(mut ctx: *mut dp_mst_sim_context, mut port_idx: i32) -> i32 {
    let mut port: *mut dp_mst_sim_port = (((((*(ctx)).ports).wrapping_offset((port_idx) as isize))) as *mut dp_mst_sim_port);
    let mut buf: *mut u8 = (((&raw mut ((*(ctx)).down_rep).msg)) as *mut u8);
    let mut idx: i32 = (0 as i32);
    (*(buf).wrapping_offset((idx) as isize)) = (((2 as i32)) as u8);
    { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
    (*(buf).wrapping_offset((idx) as isize)) = ((((port_idx) << (((4 as i32)) as u32))) as u8);
    { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
    memcpy(((((((buf).wrapping_offset((idx) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(port)).peer_guid)) as *mut [u8; 16])) as *const core::ffi::c_void), (((16 as i32)) as u64));
    { let __old = idx; let __nv = __old.wrapping_add((16 as i32)); idx = __nv; __nv };
    (*(buf).wrapping_offset((idx) as isize)) = (((((((((((((((*(port)).ldps) as i32)) << (((6 as i32)) as u32))) | ((((((*(port)).ddps) as i32)) << (((5 as i32)) as u32))))) | ((((((*(port)).mcs) as i32)) << (((4 as i32)) as u32))))) | ((((((*(port)).input) as i32)) << (((3 as i32)) as u32))))) | ((((((*(port)).pdt) as i32)) & ((7 as i32)))))) as u8);
    { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
    return idx;
}

// source line 678
#[inline(always)]
unsafe extern "C" fn dp_sideband_update_esi(mut ctx: *mut dp_mst_sim_context, mut val: u8) -> i32 {
    (*((((&raw mut (*(ctx)).esi)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((*(ctx)).port_num) as u8);
    (*((((&raw mut (*(ctx)).esi)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = val;
    (*((((&raw mut (*(ctx)).esi)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (0 as u8);
    return (0 as i32);
}

// source line 688
#[inline(always)]
unsafe extern "C" fn dp_sideband_pending_esi(mut ctx: *mut dp_mst_sim_context, mut val: u8) -> bool {
    return (!((!(((((((*((((&raw mut (*(ctx)).esi)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) & (((val) as i32)))) != 0))));
}

// source line 694
unsafe extern "C" fn dp_mst_sim_clear_esi(mut ctx: *mut dp_mst_sim_context, mut msg: *mut drm_dp_aux_msg) -> i32 {
    let mut i: u64 = 0 as u64;
    let mut old_esi: u8 = (*((((&raw mut (*(ctx)).esi)) as *mut u8)).wrapping_offset(((1 as i32)) as isize));
    let mut addr: u32 = (((*(msg)).address).wrapping_sub((((8194 as i32)) as u32)));
    if (((((*(msg)).size).wrapping_sub(((addr) as u64)))) >= ((((16 as i32)) as u64))) {
        (*(msg)).reply = (((1 as i32)) as u8);
        return (0 as i32);
    }
    mutex_lock((((&raw mut (*(ctx)).session_lock)) as *mut mutex));
    {
        i = (0 as u64);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(msg)).size))) { break '__kf_loop_1; }
            { let __lp = ((((((&raw mut (*(ctx)).esi)) as *mut u8)).wrapping_offset((((((addr) as u64)).wrapping_add(i))) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((*((((*(msg)).buffer) as *mut u8)).wrapping_offset((i) as isize))) as i32)))) as u8))); *__lp = __nv; __nv };
        }
    }
    if ((((old_esi) as i32)) != ((((*((((&raw mut (*(ctx)).esi)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32))) {
        complete((((&raw mut (*(ctx)).session_comp)) as *mut completion));
    }
    mutex_unlock((((&raw mut (*(ctx)).session_lock)) as *mut mutex));
    (*(msg)).reply = (0 as u8);
    return (0 as i32);
}

// source line 720
unsafe extern "C" fn dp_mst_sim_read_esi(mut ctx: *mut dp_mst_sim_context, mut msg: *mut drm_dp_aux_msg) -> i32 {
    let mut addr: u32 = (((*(msg)).address).wrapping_sub((((8194 as i32)) as u32)));
    if (((((*(msg)).size).wrapping_sub(((addr) as u64)))) >= ((((16 as i32)) as u64))) {
        (*(msg)).reply = (((1 as i32)) as u8);
        return (0 as i32);
    }
    memcpy((*(msg)).buffer, (((((((((&raw mut (*(ctx)).esi)) as *mut u8)).wrapping_offset((addr) as isize))) as *mut u8)) as *const core::ffi::c_void), (*(msg)).size);
    (*(msg)).reply = (0 as u8);
    return (0 as i32);
}

// source line 736
unsafe extern "C" fn dp_mst_sim_down_req_internal(mut ctx: *mut dp_mst_sim_context, mut aux_msg: *mut drm_dp_aux_msg) -> i32 {
    let mut msg: *mut drm_dp_sideband_msg_rx = (((&raw mut (*(ctx)).down_req)) as *mut drm_dp_sideband_msg_rx);
    let mut hdr: drm_dp_sideband_msg_hdr = core::mem::zeroed::<drm_dp_sideband_msg_hdr>();
    let mut seqno: bool = false;
    let mut ret: i32 = 0 as i32;
    let mut size: i32 = 0 as i32;
    let mut len: i32 = 0 as i32;
    let mut hdr_len: i32 = 0 as i32;
    ret = ((dp_get_one_sb_msg(msg, aux_msg)) as i32);
    if (!((ret) != 0)) {
        return ((22 as i32)).wrapping_neg();
    }
    if (!((*(msg)).have_eomt)) {
        return (0 as i32);
    }
    seqno = ((*(msg)).initial_hdr).seqno;
    match (((((*((((&raw mut (*(msg)).msg)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) as i128) {
        1 => '__kf_sw_1: {
            size = dp_sideband_build_link_address_rep(ctx);
            break '__kf_sw_1;
        },
        34 => '__kf_sw_1: {
            size = dp_sideband_build_remote_i2c_read_rep(ctx);
            break '__kf_sw_1;
        },
        16 => '__kf_sw_1: {
            size = dp_sideband_build_enum_path_resources_rep(ctx);
            break '__kf_sw_1;
        },
        17 => '__kf_sw_1: {
            size = dp_sideband_build_allocate_payload_rep(ctx);
            break '__kf_sw_1;
        },
        37 | 36 => '__kf_sw_1: {
            size = dp_sideband_build_power_updown_phy_rep(ctx);
            break '__kf_sw_1;
        },
        20 => '__kf_sw_1: {
            size = dp_sideband_build_clear_payload_id_table_rep(ctx);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            size = dp_sideband_build_nak_rep(ctx);
            break '__kf_sw_1;
        },
    }
    if ((*(ctx)).host_req).is_some() {
        (((*(ctx)).host_req).unwrap_unchecked())((*(ctx)).host_dev, (((((&raw mut ((*(ctx)).down_req).msg)) as *mut u8)) as *const u8), ((((*(ctx)).down_req).curlen) as i32), (((&raw mut ((*(ctx)).down_rep).msg)) as *mut u8), (((&raw mut (size))) as *mut i32));
    }
    memset(((msg) as *mut core::ffi::c_void), (0 as i32), (326u64));
    msg = (((&raw mut (*(ctx)).down_rep)) as *mut drm_dp_sideband_msg_rx);
    (*(msg)).curlen = (0 as u8);
    mutex_lock((((&raw mut (*(ctx)).session_lock)) as *mut mutex));
    '__kf_loop_2: while (((((*(msg)).curlen) as i32)) < (size)) {
        if ((*(ctx)).reset_cnt) != 0 {
            break '__kf_loop_2;
        }
        len = { let mut __UNIQUE_ID_x__722: i32 = ((size).wrapping_sub((((*(msg)).curlen) as i32)));
let mut __UNIQUE_ID_y__723: i32 = (44 as i32);
{
    {
    }
}
(if ((__UNIQUE_ID_x__722) < (__UNIQUE_ID_y__723)) { __UNIQUE_ID_x__722 } else { __UNIQUE_ID_y__723 }) };
        memcpy((((((((((&raw mut (*(ctx)).dpcd)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((((((&raw mut (*(msg)).msg)) as *mut u8)).wrapping_offset(((*(msg)).curlen) as isize))) as *mut u8)) as *const core::ffi::c_void), ((len) as u64));
        { let __lp = ((&raw mut (*(msg)).curlen)) as *mut u8; let __old = *__lp; let __nv = __old.wrapping_add(((len) as u8)); *__lp = __nv; __nv };
        memset((((((&raw mut (hdr))) as *mut drm_dp_sideband_msg_hdr)) as *mut core::ffi::c_void), (0 as i32), (16u64));
        (hdr).broadcast = ((0 as i32)) != 0;
        (hdr).path_msg = ((0 as i32)) != 0;
        (hdr).lct = (((1 as i32)) as u8);
        (hdr).lcr = (0 as u8);
        (hdr).seqno = seqno;
        (hdr).msg_len = ((((len).wrapping_add((1 as i32)))) as u8);
        (hdr).eomt = (((((*(msg)).curlen) as i32)) == (size));
        (hdr).somt = (((((*(msg)).curlen) as i32)) == (len));
        dp_mst_sim_encode_sideband_msg_hdr((((&raw mut (hdr))) as *mut drm_dp_sideband_msg_hdr), (((&raw mut (*(ctx)).dpcd)) as *mut u8), (((&raw mut (hdr_len))) as *mut i32));
        (*((((&raw mut (*(ctx)).dpcd)) as *mut u8)).wrapping_offset((((len).wrapping_add((3 as i32)))) as isize)) = dp_mst_sim_msg_data_crc4((((((((((&raw mut (*(ctx)).dpcd)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as *mut u8)) as *const u8), ((len) as u8));
        dp_sideband_update_esi(ctx, (((16 as i32)) as u8));
        mutex_unlock((((&raw mut (*(ctx)).session_lock)) as *mut mutex));
        (((*(ctx)).host_hpd_irq).unwrap_unchecked())((*(ctx)).host_dev);
        mutex_lock((((&raw mut (*(ctx)).session_lock)) as *mut mutex));
        '__kf_loop_3: while dp_sideband_pending_esi(ctx, (((16 as i32)) as u8)) {
            if ((*(ctx)).reset_cnt) != 0 {
                break '__kf_loop_3;
            }
            mutex_unlock((((&raw mut (*(ctx)).session_lock)) as *mut mutex));
            wait_for_completion((((&raw mut (*(ctx)).session_comp)) as *mut completion));
            mutex_lock((((&raw mut (*(ctx)).session_lock)) as *mut mutex));
        }
    }
    mutex_unlock((((&raw mut (*(ctx)).session_lock)) as *mut mutex));
    return (0 as i32);
}

// source line 836
unsafe extern "C" fn dp_mst_sim_down_req_work(mut work: *mut work_struct) {
    let mut sim_work: *mut dp_mst_sim_work = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_mst_sim_work) };
    let mut msg: drm_dp_aux_msg = core::mem::zeroed::<drm_dp_aux_msg>();
    (msg).address = (*(sim_work)).address;
    (msg).buffer = (((((&raw mut (*(sim_work)).buffer)) as *mut u8)) as *mut core::ffi::c_void);
    (msg).size = (*(sim_work)).size;
    dp_mst_sim_down_req_internal((*(sim_work)).ctx, (((&raw mut (msg))) as *mut drm_dp_aux_msg));
    kfree(((sim_work) as *const core::ffi::c_void));
}

// source line 851
unsafe extern "C" fn dp_mst_sim_down_req(mut ctx: *mut dp_mst_sim_context, mut aux_msg: *mut drm_dp_aux_msg) -> i32 {
    let mut work: *mut dp_mst_sim_work = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mst_sim_work);
    if (((*(aux_msg)).size) >= ((((256 as i32)) as u64))) {
        (*(aux_msg)).reply = (((1 as i32)) as u8);
        return (0 as i32);
    }
    dp_sideband_hex_dump(((b"request\0".as_ptr()) as *const u8), (*(aux_msg)).address, (((*(aux_msg)).buffer) as *mut u8), (*(aux_msg)).size);
    work = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((312u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((312u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut dp_mst_sim_work);
    if (!(!(work).is_null())) {
        (*(aux_msg)).reply = (((1 as i32)) as u8);
        return (0 as i32);
    }
    (*(work)).ctx = ctx;
    (*(work)).address = (*(aux_msg)).address;
    (*(work)).size = (*(aux_msg)).size;
    memcpy((((((&raw mut (*(work)).buffer)) as *mut u8)) as *mut core::ffi::c_void), (((*(aux_msg)).buffer) as *const core::ffi::c_void), (*(aux_msg)).size);
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        {
            __init_work((((&raw mut (*(work)).base)) as *mut work_struct), (0 as i32));
            (*((((&raw mut (*(work)).base)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(work)).base)) as *mut work_struct))).entry)) as *mut list_head));
            (*((((&raw mut (*(work)).base)) as *mut work_struct))).func = Some(dp_mst_sim_down_req_work);
        }
    }
    queue_work((*(ctx)).wq, (((&raw mut (*(work)).base)) as *mut work_struct));
    (*(aux_msg)).reply = (0 as u8);
    return (0 as i32);
}

// source line 882
unsafe extern "C" fn dp_mst_sim_down_rep(mut ctx: *mut dp_mst_sim_context, mut msg: *mut drm_dp_aux_msg) -> i32 {
    let mut addr: u32 = (((*(msg)).address).wrapping_sub((((5120 as i32)) as u32)));
    memcpy((*(msg)).buffer, (((((((((&raw mut (*(ctx)).dpcd)) as *mut u8)).wrapping_offset((addr) as isize))) as *mut u8)) as *const core::ffi::c_void), (*(msg)).size);
    (*(msg)).reply = (0 as u8);
    dp_sideband_hex_dump(((b"reply\0".as_ptr()) as *const u8), addr, (((*(msg)).buffer) as *mut u8), (*(msg)).size);
    return (0 as i32);
}

// source line 896
unsafe extern "C" fn dp_mst_sim_up_req(mut ctx: *mut dp_mst_sim_context, mut msg: *mut drm_dp_aux_msg) -> i32 {
    let mut addr: u32 = (((*(msg)).address).wrapping_sub((((5632 as i32)) as u32)));
    memcpy((*(msg)).buffer, (((((((((&raw mut (*(ctx)).dpcd)) as *mut u8)).wrapping_offset((addr) as isize))) as *mut u8)) as *const core::ffi::c_void), (*(msg)).size);
    (*(msg)).reply = (0 as u8);
    dp_sideband_hex_dump(((b"up_req\0".as_ptr()) as *const u8), addr, (((*(msg)).buffer) as *mut u8), (*(msg)).size);
    return (0 as i32);
}

// source line 910
unsafe extern "C" fn dp_mst_sim_reset_work(mut work: *mut work_struct) {
    let mut notify_work: *mut dp_mst_notify_work = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_mst_notify_work) };
    let mut ctx: *mut dp_mst_sim_context = (*(notify_work)).ctx;
    mutex_lock((((&raw mut (*(ctx)).session_lock)) as *mut mutex));
    { let __lp = ((&raw mut (*(ctx)).reset_cnt)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __nv };
    reinit_completion((((&raw mut (*(ctx)).session_comp)) as *mut completion));
    mutex_unlock((((&raw mut (*(ctx)).session_lock)) as *mut mutex));
}

// source line 922
unsafe extern "C" fn dp_mst_sim_reset(mut ctx: *mut dp_mst_sim_context, mut msg: *mut drm_dp_aux_msg) -> i32 {
    let mut work: *mut dp_mst_notify_work = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mst_notify_work);
    if (((!(((*(msg)).size) != 0))) || (((((*((((*(msg)).buffer) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) != 0)) {
        return (((*(msg)).size) as i32);
    }
    mutex_lock((((&raw mut (*(ctx)).session_lock)) as *mut mutex));
    { let __lp = ((&raw mut (*(ctx)).reset_cnt)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
    complete((((&raw mut (*(ctx)).session_comp)) as *mut completion));
    mutex_unlock((((&raw mut (*(ctx)).session_lock)) as *mut mutex));
    work = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((48u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((48u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut dp_mst_notify_work);
    if (!(!(work).is_null())) {
        return (((*(msg)).size) as i32);
    }
    (*(work)).ctx = ctx;
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        {
            __init_work((((&raw mut (*(work)).base)) as *mut work_struct), (0 as i32));
            (*((((&raw mut (*(work)).base)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(work)).base)) as *mut work_struct))).entry)) as *mut list_head));
            (*((((&raw mut (*(work)).base)) as *mut work_struct))).func = Some(dp_mst_sim_reset_work);
        }
    }
    queue_work((*(ctx)).wq, (((&raw mut (*(work)).base)) as *mut work_struct));
    return (((*(msg)).size) as i32);
}

// source line 946
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mst_sim_transfer(mut mst_sim_context: *mut core::ffi::c_void, mut msg: *mut drm_dp_aux_msg) -> i32 {
    let mut ctx: *mut dp_mst_sim_context = ((mst_sim_context) as *mut dp_mst_sim_context);
    if (((((!(!(ctx).is_null()))) || ((!(((*(ctx)).port_num) != 0))))) || ((!(!(msg).is_null())))) {
        return ((2 as i32)).wrapping_neg();
    }
    if (((((*(msg)).request) as i32)) == ((8 as i32))) {
        if (((((*(msg)).address) >= ((((4096 as i32)) as u32)))) && ((((*(msg)).address) < ((((4352 as i32)) as u32))))) {
            return dp_mst_sim_down_req(((mst_sim_context) as *mut dp_mst_sim_context), msg);
        }
        if (((((*(msg)).address) >= ((((4608 as i32)) as u32)))) && ((((*(msg)).address) < ((((4864 as i32)) as u32))))) {
            return (0 as i32);
        }
        if (((((*(msg)).address) >= ((((8194 as i32)) as u32)))) && ((((*(msg)).address) < ((((8208 as i32)) as u32))))) {
            return dp_mst_sim_clear_esi(((mst_sim_context) as *mut dp_mst_sim_context), msg);
        }
        if (((*(msg)).address) == ((((273 as i32)) as u32))) {
            return dp_mst_sim_reset(((mst_sim_context) as *mut dp_mst_sim_context), msg);
        }
    } else {
        if (((((*(msg)).request) as i32)) == ((9 as i32))) {
            if (((((*(msg)).address) >= ((((5120 as i32)) as u32)))) && ((((*(msg)).address) < ((((5376 as i32)) as u32))))) {
                return dp_mst_sim_down_rep(((mst_sim_context) as *mut dp_mst_sim_context), msg);
            }
            if (((((*(msg)).address) >= ((((5632 as i32)) as u32)))) && ((((*(msg)).address) < ((((5888 as i32)) as u32))))) {
                return dp_mst_sim_up_req(((mst_sim_context) as *mut dp_mst_sim_context), msg);
            }
            if (((((*(msg)).address) >= ((((8194 as i32)) as u32)))) && ((((*(msg)).address) < ((((8208 as i32)) as u32))))) {
                return dp_mst_sim_read_esi(((mst_sim_context) as *mut dp_mst_sim_context), msg);
            }
        }
    }
    return ((22 as i32)).wrapping_neg();
}

// source line 986
unsafe extern "C" fn dp_mst_sim_up_req_work(mut work: *mut work_struct) {
    let mut notify_work: *mut dp_mst_notify_work = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_mst_notify_work) };
    let mut ctx: *mut dp_mst_sim_context = (*(notify_work)).ctx;
    let mut msg: *mut drm_dp_sideband_msg_rx = (((&raw mut (*(ctx)).down_rep)) as *mut drm_dp_sideband_msg_rx);
    let mut hdr: drm_dp_sideband_msg_hdr = core::mem::zeroed::<drm_dp_sideband_msg_hdr>();
    let mut len: i32 = 0 as i32;
    let mut hdr_len: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    mutex_lock((((&raw mut (*(ctx)).session_lock)) as *mut mutex));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(ctx)).port_num))) { break '__kf_loop_1; }
            if ((*(ctx)).reset_cnt) != 0 {
                break '__kf_loop_1;
            }
            if (!(((((*(notify_work)).port_mask) & ((((((1 as i32)) << ((i) as u32))) as u32)))) != 0)) {
                continue '__kf_loop_1;
            }
            len = dp_sideband_build_connection_notify_req(ctx, i);
            memcpy((((((((((&raw mut (*(ctx)).dpcd)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(msg)).msg)) as *mut u8)) as *const core::ffi::c_void), ((len) as u64));
            memset((((((&raw mut (hdr))) as *mut drm_dp_sideband_msg_hdr)) as *mut core::ffi::c_void), (0 as i32), (16u64));
            (hdr).broadcast = ((0 as i32)) != 0;
            (hdr).path_msg = ((0 as i32)) != 0;
            (hdr).lct = (((1 as i32)) as u8);
            (hdr).lcr = (0 as u8);
            (hdr).seqno = ((0 as i32)) != 0;
            (hdr).msg_len = ((((len).wrapping_add((1 as i32)))) as u8);
            (hdr).eomt = ((1 as i32)) != 0;
            (hdr).somt = ((1 as i32)) != 0;
            dp_mst_sim_encode_sideband_msg_hdr((((&raw mut (hdr))) as *mut drm_dp_sideband_msg_hdr), (((&raw mut (*(ctx)).dpcd)) as *mut u8), (((&raw mut (hdr_len))) as *mut i32));
            (*((((&raw mut (*(ctx)).dpcd)) as *mut u8)).wrapping_offset((((len).wrapping_add((3 as i32)))) as isize)) = dp_mst_sim_msg_data_crc4((((((((((&raw mut (*(ctx)).dpcd)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as *mut u8)) as *const u8), ((len) as u8));
            dp_sideband_update_esi(ctx, (((32 as i32)) as u8));
            mutex_unlock((((&raw mut (*(ctx)).session_lock)) as *mut mutex));
            (((*(ctx)).host_hpd_irq).unwrap_unchecked())((*(ctx)).host_dev);
            mutex_lock((((&raw mut (*(ctx)).session_lock)) as *mut mutex));
            '__kf_loop_2: while dp_sideband_pending_esi(ctx, (((32 as i32)) as u8)) {
                if ((*(ctx)).reset_cnt) != 0 {
                    break '__kf_loop_2;
                }
                mutex_unlock((((&raw mut (*(ctx)).session_lock)) as *mut mutex));
                wait_for_completion((((&raw mut (*(ctx)).session_comp)) as *mut completion));
                mutex_lock((((&raw mut (*(ctx)).session_lock)) as *mut mutex));
            }
        }
    }
    mutex_unlock((((&raw mut (*(ctx)).session_lock)) as *mut mutex));
    kfree(((notify_work) as *const core::ffi::c_void));
}

// source line 1047
unsafe extern "C" fn dp_mst_sim_notify(mut ctx: *mut dp_mst_sim_context, mut port_mask: u32) {
    let mut work: *mut dp_mst_notify_work = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mst_notify_work);
    work = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((48u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((48u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut dp_mst_notify_work);
    if (!(!(work).is_null())) {
        return;
    }
    (*(work)).ctx = ctx;
    (*(work)).port_mask = port_mask;
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        {
            __init_work((((&raw mut (*(work)).base)) as *mut work_struct), (0 as i32));
            (*((((&raw mut (*(work)).base)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(work)).base)) as *mut work_struct))).entry)) as *mut list_head));
            (*((((&raw mut (*(work)).base)) as *mut work_struct))).func = Some(dp_mst_sim_up_req_work);
        }
    }
    queue_work((*(ctx)).wq, (((&raw mut (*(work)).base)) as *mut work_struct));
}

// source line 1063
unsafe extern "C" fn dp_mst_sim_free_ports(mut ctx: *mut dp_mst_sim_context) {
    let mut i: u32 = 0 as u32;
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(ctx)).port_num))) { break '__kf_loop_1; }
            kfree(((((*((*(ctx)).ports).wrapping_offset((i) as isize))).edid) as *const core::ffi::c_void));
        }
    }
    kfree((((*(ctx)).ports) as *const core::ffi::c_void));
    (*(ctx)).ports = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mst_sim_port);
    (*(ctx)).port_num = (0 as u32);
}

// source line 1075
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mst_sim_update(mut mst_sim_context: *mut core::ffi::c_void, mut port_num: u32, mut ports: *mut dp_mst_sim_port) -> i32 {
    let mut ctx: *mut dp_mst_sim_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mst_sim_context);
    let mut edid: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut rc: i32 = 0 as i32;
    let mut update_mask: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_end: {
        '__lbl_fail: {
            ctx = ((mst_sim_context) as *mut dp_mst_sim_context);
            rc = (0 as i32);
            update_mask = (0 as u32);
            if (((((!(!(ctx).is_null()))) || (((port_num) >= ((((15 as i32)) as u32)))))) || ((!(!(ports).is_null())))) {
                return ((22 as i32)).wrapping_neg();
            }
            mutex_lock((((&raw mut (*(ctx)).session_lock)) as *mut mutex));
            if (((port_num) != 0) && ((((*(ctx)).port_num) == (port_num)))) {
                {
                    i = (0 as u32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < (port_num))) { break '__kf_loop_1; }
                        if ((((((((((((((*(ports).wrapping_offset((i) as isize))).pdt) as i32)) != (((((*((*(ctx)).ports).wrapping_offset((i) as isize))).pdt) as i32)))) || (((((((*(ports).wrapping_offset((i) as isize))).input) as i32)) != (((((*((*(ctx)).ports).wrapping_offset((i) as isize))).input) as i32)))))) || (((((((*(ports).wrapping_offset((i) as isize))).ldps) as i32)) != (((((*((*(ctx)).ports).wrapping_offset((i) as isize))).ldps) as i32)))))) || (((((((*(ports).wrapping_offset((i) as isize))).ddps) as i32)) != (((((*((*(ctx)).ports).wrapping_offset((i) as isize))).ddps) as i32)))))) || (((((((*(ports).wrapping_offset((i) as isize))).mcs) as i32)) != (((((*((*(ctx)).ports).wrapping_offset((i) as isize))).mcs) as i32))))) {
                            { let __old = update_mask; let __nv = (__old | ((((((1 as i32)) << ((i) as u32))) as u32))); update_mask = __nv; __nv };
                        }
                    }
                }
            }
            dp_mst_sim_free_ports(ctx);
            if (!((port_num) != 0)) {
                break '__lbl_end;
            }
            (*(ctx)).ports = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof(((port_num) as u64), (48u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof(((port_num) as u64), (48u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut dp_mst_sim_port);
            if (!(!((*(ctx)).ports).is_null())) {
                rc = ((12 as i32)).wrapping_neg();
                break '__lbl_fail;
            }
            (*(ctx)).port_num = port_num;
            {
                i = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (port_num))) { break '__kf_loop_2; }
                    (*((*(ctx)).ports).wrapping_offset((i) as isize)) = (*(ports).wrapping_offset((i) as isize));
                    if (((*(ports).wrapping_offset((i) as isize))).edid_size) != 0 {
                        if (!(!(((*(ports).wrapping_offset((i) as isize))).edid).is_null())) {
                            rc = ((22 as i32)).wrapping_neg();
                            break '__lbl_fail;
                        }
                        edid = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof(((((*(ports).wrapping_offset((i) as isize))).edid_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof(((((*(ports).wrapping_offset((i) as isize))).edid_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut u8);
                        if (!(!(edid).is_null())) {
                            rc = ((12 as i32)).wrapping_neg();
                            break '__lbl_fail;
                        }
                        memcpy(((edid) as *mut core::ffi::c_void), ((((*(ports).wrapping_offset((i) as isize))).edid) as *const core::ffi::c_void), ((((*(ports).wrapping_offset((i) as isize))).edid_size) as u64));
                        ((*((*(ctx)).ports).wrapping_offset((i) as isize))).edid = ((edid) as *const u8);
                    }
                }
            }
        } // label: fail
        if (rc) != 0 {
            dp_mst_sim_free_ports(ctx);
        }
    } // label: end
    mutex_unlock((((&raw mut (*(ctx)).session_lock)) as *mut mutex));
    if (update_mask) != 0 {
        dp_mst_sim_notify(ctx, update_mask);
    }
    return rc;
    0 as i32
}

// source line 1146
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mst_sim_create(mut cfg: *const dp_mst_sim_cfg, mut mst_sim_context: *mut *mut core::ffi::c_void) -> i32 {
    let mut ctx: *mut dp_mst_sim_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mst_sim_context);
    if (((!(!(cfg).is_null()))) || ((!(!(mst_sim_context).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    ctx = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((1816u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((1816u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut dp_mst_sim_context);
    if (!(!(ctx).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(ctx)).host_dev = (*(cfg)).host_dev;
    (*(ctx)).host_hpd_irq = (*(cfg)).host_hpd_irq;
    (*(ctx)).host_req = (*(cfg)).host_req;
    memcpy((((((&raw mut (*(ctx)).guid)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw const (*(cfg)).guid)) as *const u8)) as *const core::ffi::c_void), (((16 as i32)) as u64));
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(ctx)).session_lock)) as *mut mutex), ((b"&ctx->session_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    init_completion((((&raw mut (*(ctx)).session_comp)) as *mut completion));
    (*(ctx)).wq = { { let mut _res: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = alloc_workqueue_noprof(((b"%s\0".as_ptr()) as *const u8), (((393226 as i32)) as u32), (1 as i32), ((b"dp_mst_sim\0".as_ptr()) as *mut u8));
    {
    }
} else {
    _res = alloc_workqueue_noprof(((b"%s\0".as_ptr()) as *const u8), (((393226 as i32)) as u32), (1 as i32), ((b"dp_mst_sim\0".as_ptr()) as *mut u8));
}
_res } };
    if IS_ERR_OR_NULL((((*(ctx)).wq) as *const core::ffi::c_void)) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]Error creating wq\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Error creating wq\n\0".as_ptr()) as *const u8), ((b"dp_mst_sim_create\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        kfree(((ctx) as *const core::ffi::c_void));
        return ((1 as i32)).wrapping_neg();
    }
    (*(mst_sim_context)) = ((ctx) as *mut core::ffi::c_void);
    return (0 as i32);
}

// source line 1177
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mst_sim_destroy(mut mst_sim_context: *mut core::ffi::c_void) -> i32 {
    let mut ctx: *mut dp_mst_sim_context = ((mst_sim_context) as *mut dp_mst_sim_context);
    let mut i: u32 = 0 as u32;
    if (!(!(ctx).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(ctx)).port_num))) { break '__kf_loop_1; }
            kfree(((((*((*(ctx)).ports).wrapping_offset((i) as isize))).edid) as *const core::ffi::c_void));
        }
    }
    kfree((((*(ctx)).ports) as *const core::ffi::c_void));
    destroy_workqueue((*(ctx)).wq);
    return (0 as i32);
}

