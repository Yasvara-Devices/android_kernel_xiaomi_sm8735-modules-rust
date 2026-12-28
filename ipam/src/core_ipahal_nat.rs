// ===========================================================================
// LAYER 1: Module Core Logic — ipahal_nat
// Source: qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_v3/ipahal/ipahal_nat.c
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
    pub static mut ipahal_nat_type_to_str: [*const u8; 4] = unsafe { { let mut __init: [*const u8; 4] = core::mem::zeroed();
__init[0] = ((b"IPAHAL_NAT_IPV4\0".as_ptr()) as *const u8);
__init[1] = ((b"IPAHAL_NAT_IPV4_INDEX\0".as_ptr()) as *const u8);
__init[2] = ((b"IPAHAL_NAT_IPV4_PDN\0".as_ptr()) as *const u8);
__init[3] = ((b"IPAHAL_NAT_IPV6CT\0".as_ptr()) as *const u8);
__init } };
    pub static mut ipahal_nat_objs: [[ipahal_nat_obj; 4]; 26] = unsafe { { let mut __init: [[ipahal_nat_obj; 4]; 26] = core::mem::zeroed();
__init[10][0].entry_size = Some(ipa_nat_ipv4_entry_size_v_3_0);
__init[10][0].is_entry_zeroed = Some(ipa_nat_ipv4_is_entry_zeroed_v_3_0);
__init[10][0].is_entry_valid = Some(ipa_nat_ipv4_is_entry_valid_v_3_0);
__init[10][0].stringify_entry = Some(ipa_nat_ipv4_stringify_entry_v_3_0);
__init[10][1].entry_size = Some(ipa_nat_ipv4_index_entry_size_v_3_0);
__init[10][1].is_entry_zeroed = Some(ipa_nat_ipv4_is_index_entry_zeroed_v_3_0);
__init[10][1].is_entry_valid = Some(ipa_nat_ipv4_is_index_entry_valid_v_3_0);
__init[10][1].stringify_entry = Some(ipa_nat_ipv4_index_stringify_entry_v_3_0);
__init[14][0].entry_size = Some(ipa_nat_ipv4_entry_size_v_3_0);
__init[14][0].is_entry_zeroed = Some(ipa_nat_ipv4_is_entry_zeroed_v_3_0);
__init[14][0].is_entry_valid = Some(ipa_nat_ipv4_is_entry_valid_v_3_0);
__init[14][0].stringify_entry = Some(ipa_nat_ipv4_stringify_entry_v_4_0);
__init[14][2].entry_size = Some(ipa_nat_ipv4_pdn_entry_size_v_4_0);
__init[14][2].is_entry_zeroed = Some(ipa_nat_ipv4_is_pdn_entry_zeroed_v_4_0);
__init[14][2].is_entry_valid = Some(ipa_nat_ipv4_is_pdn_entry_valid_v_4_0);
__init[14][2].stringify_entry = Some(ipa_nat_ipv4_pdn_stringify_entry_v_4_0);
__init[14][2].construct_entry = Some(ipa_nat_ipv4_pdn_construct_entry_v_4_0);
__init[14][2].parse_entry = Some(ipa_nat_ipv4_pdn_parse_entry_v_4_0);
__init[14][3].entry_size = Some(ipa_nat_ipv6ct_entry_size_v_4_0);
__init[14][3].is_entry_zeroed = Some(ipa_nat_ipv6ct_is_entry_zeroed_v_4_0);
__init[14][3].is_entry_valid = Some(ipa_nat_ipv6ct_is_entry_valid_v_4_0);
__init[14][3].stringify_entry = Some(ipa_nat_ipv6ct_stringify_entry_v_4_0);
__init[17][0].entry_size = Some(ipa_nat_ipv4_entry_size_v_3_0);
__init[17][0].is_entry_zeroed = Some(ipa_nat_ipv4_is_entry_zeroed_v_3_0);
__init[17][0].is_entry_valid = Some(ipa_nat_ipv4_is_entry_valid_v_3_0);
__init[17][0].stringify_entry = Some(ipa_nat_ipv4_stringify_entry_v_4_5);
__init[17][3].entry_size = Some(ipa_nat_ipv6ct_entry_size_v_4_0);
__init[17][3].is_entry_zeroed = Some(ipa_nat_ipv6ct_is_entry_zeroed_v_4_0);
__init[17][3].is_entry_valid = Some(ipa_nat_ipv6ct_is_entry_valid_v_4_0);
__init[17][3].stringify_entry = Some(ipa_nat_ipv6ct_stringify_entry_v_4_5);
__init } };
}
use __globals::ipahal_nat_type_to_str;
use __globals::ipahal_nat_objs;

// source line 21
unsafe extern "C" fn ipa_nat_ipv4_entry_size_v_3_0() -> u64 {
    return (32u64);
}

// source line 26
unsafe extern "C" fn ipa_nat_ipv4_index_entry_size_v_3_0() -> u64 {
    return (4u64);
}

// source line 31
unsafe extern "C" fn ipa_nat_ipv4_pdn_entry_size_v_4_0() -> u64 {
    return (16u64);
}

// source line 36
unsafe extern "C" fn ipa_nat_ipv6ct_entry_size_v_4_0() -> u64 {
    return (64u64);
}

// source line 41
unsafe extern "C" fn ipa_nat_ipv4_is_entry_zeroed_v_3_0(mut entry: *const core::ffi::c_void) -> bool {
    let mut zero_entry: ipa_nat_hw_ipv4_entry = { let mut __init: ipa_nat_hw_ipv4_entry = core::mem::zeroed();
__init.private_ip = (0 as u32);
__init };
    return ((if (memcmp((((((&raw mut (zero_entry))) as *mut ipa_nat_hw_ipv4_entry)) as *const core::ffi::c_void), entry, (32u64))) != 0 { (0 as i32) } else { (1 as i32) })) != 0;
}

// source line 48
unsafe extern "C" fn ipa_nat_ipv4_is_index_entry_zeroed_v_3_0(mut entry: *const core::ffi::c_void) -> bool {
    let mut zero_entry: ipa_nat_hw_indx_entry = { let mut __init: ipa_nat_hw_indx_entry = core::mem::zeroed();
__init.tbl_entry = (0 as u16);
__init };
    return ((if (memcmp((((((&raw mut (zero_entry))) as *mut ipa_nat_hw_indx_entry)) as *const core::ffi::c_void), entry, (4u64))) != 0 { (0 as i32) } else { (1 as i32) })) != 0;
}

// source line 55
unsafe extern "C" fn ipa_nat_ipv4_is_pdn_entry_zeroed_v_4_0(mut entry: *const core::ffi::c_void) -> bool {
    let mut zero_entry: ipa_nat_hw_pdn_entry = { let mut __init: ipa_nat_hw_pdn_entry = core::mem::zeroed();
__init.public_ip = (0 as u32);
__init };
    return ((if (memcmp((((((&raw mut (zero_entry))) as *mut ipa_nat_hw_pdn_entry)) as *const core::ffi::c_void), entry, (16u64))) != 0 { (0 as i32) } else { (1 as i32) })) != 0;
}

// source line 62
unsafe extern "C" fn ipa_nat_ipv6ct_is_entry_zeroed_v_4_0(mut entry: *const core::ffi::c_void) -> bool {
    let mut zero_entry: ipa_nat_hw_ipv6ct_entry = { let mut __init: ipa_nat_hw_ipv6ct_entry = core::mem::zeroed();
__init.src_ipv6_lsb = (0 as u64);
__init };
    return ((if (memcmp((((((&raw mut (zero_entry))) as *mut ipa_nat_hw_ipv6ct_entry)) as *const core::ffi::c_void), entry, (64u64))) != 0 { (0 as i32) } else { (1 as i32) })) != 0;
}

// source line 69
unsafe extern "C" fn ipa_nat_ipv4_is_entry_valid_v_3_0(mut entry: *const core::ffi::c_void) -> bool {
    let mut hw_entry: *mut ipa_nat_hw_ipv4_entry = ((entry) as *mut ipa_nat_hw_ipv4_entry);
    return (((((ipa_nat_hw_ipv4_entry::__bf_get_enable(((hw_entry) as *const ipa_nat_hw_ipv4_entry))) as i32)) != 0) && (((((ipa_nat_hw_ipv4_entry::__bf_get_protocol(((hw_entry) as *const ipa_nat_hw_ipv4_entry))) as i32)) != ((255 as i32)))));
}

// source line 78
unsafe extern "C" fn ipa_nat_ipv4_is_index_entry_valid_v_3_0(mut entry: *const core::ffi::c_void) -> bool {
    let mut hw_entry: *mut ipa_nat_hw_indx_entry = ((entry) as *mut ipa_nat_hw_indx_entry);
    return (((((*(hw_entry)).tbl_entry) as i32)) != ((0 as i32)));
}

// source line 86
unsafe extern "C" fn ipa_nat_ipv4_is_pdn_entry_valid_v_4_0(mut entry: *const core::ffi::c_void) -> bool {
    let mut hw_entry: *mut ipa_nat_hw_pdn_entry = ((entry) as *mut ipa_nat_hw_pdn_entry);
    return (((*(hw_entry)).public_ip) != ((0 as u32)));
}

// source line 94
unsafe extern "C" fn ipa_nat_ipv6ct_is_entry_valid_v_4_0(mut entry: *const core::ffi::c_void) -> bool {
    let mut hw_entry: *mut ipa_nat_hw_ipv6ct_entry = ((entry) as *mut ipa_nat_hw_ipv6ct_entry);
    return (((((ipa_nat_hw_ipv6ct_entry::__bf_get_enable(((hw_entry) as *const ipa_nat_hw_ipv6ct_entry))) as i32)) != 0) && (((((ipa_nat_hw_ipv6ct_entry::__bf_get_protocol(((hw_entry) as *const ipa_nat_hw_ipv6ct_entry))) as i32)) != ((255 as i32)))));
}

// source line 103
unsafe extern "C" fn ipa_nat_ipv4_stringify_entry_v_3_0(mut entry: *const core::ffi::c_void, mut buff: *mut u8, mut buff_size: u64) -> i32 {
    let mut nat_entry: *const ipa_nat_hw_ipv4_entry = ((entry) as *const ipa_nat_hw_ipv4_entry);
    return scnprintf(buff, buff_size, ((b"\t\tPrivate_IP=%pI4h  Target_IP=%pI4h\n\t\tNext_Index=%d  Public_Port=%d\n\t\tPrivate_Port=%d  Target_Port=%d\n\t\tIP_CKSM_delta=0x%x  Enable=%s  Redirect=%s\n\t\tTime_stamp=0x%x Proto=%d\n\t\tPrev_Index=%d  Indx_tbl_entry=%d\n\t\tTCP_UDP_cksum_delta=0x%x\n\0".as_ptr()) as *const u8), (((&raw const (*(nat_entry)).private_ip)) as *const u32), (((&raw const (*(nat_entry)).target_ip)) as *const u32), ((ipa_nat_hw_ipv4_entry::__bf_get_next_index(((nat_entry) as *const ipa_nat_hw_ipv4_entry))) as i32), ((ipa_nat_hw_ipv4_entry::__bf_get_public_port(((nat_entry) as *const ipa_nat_hw_ipv4_entry))) as i32), ((ipa_nat_hw_ipv4_entry::__bf_get_private_port(((nat_entry) as *const ipa_nat_hw_ipv4_entry))) as i32), ((ipa_nat_hw_ipv4_entry::__bf_get_target_port(((nat_entry) as *const ipa_nat_hw_ipv4_entry))) as i32), ((ipa_nat_hw_ipv4_entry::__bf_get_ip_chksum(((nat_entry) as *const ipa_nat_hw_ipv4_entry))) as i32), (if (((ipa_nat_hw_ipv4_entry::__bf_get_enable(((nat_entry) as *const ipa_nat_hw_ipv4_entry))) as i32)) != 0 { ((b"true\0".as_ptr()) as *mut u8) } else { ((b"false\0".as_ptr()) as *mut u8) }), (if (((ipa_nat_hw_ipv4_entry::__bf_get_redirect(((nat_entry) as *const ipa_nat_hw_ipv4_entry))) as i32)) != 0 { ((b"Direct_To_APPS\0".as_ptr()) as *mut u8) } else { ((b"Fwd_to_route\0".as_ptr()) as *mut u8) }), ((ipa_nat_hw_ipv4_entry::__bf_get_time_stamp(((nat_entry) as *const ipa_nat_hw_ipv4_entry))) as i32), ((ipa_nat_hw_ipv4_entry::__bf_get_protocol(((nat_entry) as *const ipa_nat_hw_ipv4_entry))) as i32), ((ipa_nat_hw_ipv4_entry::__bf_get_prev_index(((nat_entry) as *const ipa_nat_hw_ipv4_entry))) as i32), ((ipa_nat_hw_ipv4_entry::__bf_get_indx_tbl_entry(((nat_entry) as *const ipa_nat_hw_ipv4_entry))) as i32), ((ipa_nat_hw_ipv4_entry::__bf_get_tcp_udp_chksum(((nat_entry) as *const ipa_nat_hw_ipv4_entry))) as i32));
}

// source line 128
unsafe extern "C" fn ipa_nat_ipv4_stringify_entry_v_4_0(mut entry: *const core::ffi::c_void, mut buff: *mut u8, mut buff_size: u64) -> i32 {
    let mut length: i32 = 0 as i32;
    let mut nat_entry: *const ipa_nat_hw_ipv4_entry = ((entry) as *const ipa_nat_hw_ipv4_entry);
    length = ipa_nat_ipv4_stringify_entry_v_3_0(entry, buff, buff_size);
    { let __old = length; let __nv = __old.wrapping_add(scnprintf((buff).wrapping_offset((length) as isize), ((buff_size).wrapping_sub(((length) as u64))), ((b"\t\tPDN_Index=%d\n\0".as_ptr()) as *const u8), ((ipa_nat_hw_ipv4_entry::__bf_get_pdn_index(((nat_entry) as *const ipa_nat_hw_ipv4_entry))) as i32))); length = __nv; __nv };
    return length;
}

// source line 145
unsafe extern "C" fn ipa_nat_ipv4_stringify_entry_v_4_5(mut entry: *const core::ffi::c_void, mut buff: *mut u8, mut buff_size: u64) -> i32 {
    let mut length: i32 = 0 as i32;
    let mut nat_entry: *const ipa_nat_hw_ipv4_entry = ((entry) as *const ipa_nat_hw_ipv4_entry);
    length = ipa_nat_ipv4_stringify_entry_v_4_0(entry, buff, buff_size);
    { let __old = length; let __nv = __old.wrapping_add(scnprintf((buff).wrapping_offset((length) as isize), ((buff_size).wrapping_sub(((length) as u64))), ((b"\t\tucp=%s address=%s uc_activation_index=%d\n\0".as_ptr()) as *const u8), (if (((ipa_nat_hw_ipv4_entry::__bf_get_ucp(((nat_entry) as *const ipa_nat_hw_ipv4_entry))) as i32)) != 0 { ((b"Enabled\0".as_ptr()) as *mut u8) } else { ((b"Disabled\0".as_ptr()) as *mut u8) }), (if (((ipa_nat_hw_ipv4_entry::__bf_get_s(((nat_entry) as *const ipa_nat_hw_ipv4_entry))) as i32)) != 0 { ((b"System\0".as_ptr()) as *mut u8) } else { ((b"Local\0".as_ptr()) as *mut u8) }), ((ipa_nat_hw_ipv4_entry::__bf_get_uc_activation_index(((nat_entry) as *const ipa_nat_hw_ipv4_entry))) as i32))); length = __nv; __nv };
    return length;
}

// source line 164
unsafe extern "C" fn ipa_nat_ipv4_index_stringify_entry_v_3_0(mut entry: *const core::ffi::c_void, mut buff: *mut u8, mut buff_size: u64) -> i32 {
    let mut index_entry: *const ipa_nat_hw_indx_entry = ((entry) as *const ipa_nat_hw_indx_entry);
    return scnprintf(buff, buff_size, ((b"\t\tTable_Entry=%d  Next_Index=%d\n\0".as_ptr()) as *const u8), (((*(index_entry)).tbl_entry) as i32), (((*(index_entry)).next_index) as i32));
}

// source line 175
unsafe extern "C" fn ipa_nat_ipv4_pdn_stringify_entry_v_4_0(mut entry: *const core::ffi::c_void, mut buff: *mut u8, mut buff_size: u64) -> i32 {
    let mut pdn_entry: *const ipa_nat_hw_pdn_entry = ((entry) as *const ipa_nat_hw_pdn_entry);
    return scnprintf(buff, buff_size, ((b"ip=%pI4h src_metadata=0x%X, dst_metadata=0x%X\n\0".as_ptr()) as *const u8), (((&raw const (*(pdn_entry)).public_ip)) as *const u32), (*(pdn_entry)).src_metadata, (*(pdn_entry)).dst_metadata);
}

// source line 187
#[inline(always)]
unsafe extern "C" fn ipa_nat_ipv6_stringify_addr(mut buff: *mut u8, mut buff_size: u64, mut msg: *const u8, mut lsb: u64, mut msb: u64) -> i32 {
    let mut addr: in6_addr = core::mem::zeroed::<in6_addr>();
    (*((((&raw mut ((addr).in6_u).u6_addr32)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = __fswab32(((((((msb) & ((18446744069414584320 as u64)))) >> (((32 as i32)) as u32))) as u32));
    (*((((&raw mut ((addr).in6_u).u6_addr32)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = __fswab32(((((msb) & ((((4294967295 as u32)) as u64)))) as u32));
    (*((((&raw mut ((addr).in6_u).u6_addr32)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = __fswab32(((((((lsb) & ((18446744069414584320 as u64)))) >> (((32 as i32)) as u32))) as u32));
    (*((((&raw mut ((addr).in6_u).u6_addr32)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)) = __fswab32(((((lsb) & ((((4294967295 as u32)) as u64)))) as u32));
    return scnprintf(buff, buff_size, ((b"\t\t%s_IPv6_Addr=%pI6c\n\0".as_ptr()) as *const u8), msg, (((&raw mut (addr))) as *mut in6_addr));
}

// source line 201
unsafe extern "C" fn ipa_nat_ipv6ct_stringify_entry_v_4_0(mut entry: *const core::ffi::c_void, mut buff: *mut u8, mut buff_size: u64) -> i32 {
    let mut length: i32 = (0 as i32);
    let mut ipv6ct_entry: *const ipa_nat_hw_ipv6ct_entry = ((entry) as *const ipa_nat_hw_ipv6ct_entry);
    { let __old = length; let __nv = __old.wrapping_add(ipa_nat_ipv6_stringify_addr((buff).wrapping_offset((length) as isize), ((buff_size).wrapping_sub(((length) as u64))), ((b"Src\0".as_ptr()) as *const u8), (*(ipv6ct_entry)).src_ipv6_lsb, (*(ipv6ct_entry)).src_ipv6_msb)); length = __nv; __nv };
    { let __old = length; let __nv = __old.wrapping_add(ipa_nat_ipv6_stringify_addr((buff).wrapping_offset((length) as isize), ((buff_size).wrapping_sub(((length) as u64))), ((b"Dest\0".as_ptr()) as *const u8), (*(ipv6ct_entry)).dest_ipv6_lsb, (*(ipv6ct_entry)).dest_ipv6_msb)); length = __nv; __nv };
    { let __old = length; let __nv = __old.wrapping_add(scnprintf((buff).wrapping_offset((length) as isize), ((buff_size).wrapping_sub(((length) as u64))), ((b"\t\tEnable=%s Redirect=%s Time_Stamp=0x%x Proto=%d\n\t\tNext_Index=%d Dest_Port=%d Src_Port=%d\n\t\tDirection Settings: Out=%s In=%s\n\t\tPrev_Index=%d\n\0".as_ptr()) as *const u8), (if (((ipa_nat_hw_ipv6ct_entry::__bf_get_enable(((ipv6ct_entry) as *const ipa_nat_hw_ipv6ct_entry))) as i32)) != 0 { ((b"true\0".as_ptr()) as *mut u8) } else { ((b"false\0".as_ptr()) as *mut u8) }), (if (((ipa_nat_hw_ipv6ct_entry::__bf_get_redirect(((ipv6ct_entry) as *const ipa_nat_hw_ipv6ct_entry))) as i32)) != 0 { ((b"Direct_To_APPS\0".as_ptr()) as *mut u8) } else { ((b"Fwd_to_route\0".as_ptr()) as *mut u8) }), ((ipa_nat_hw_ipv6ct_entry::__bf_get_time_stamp(((ipv6ct_entry) as *const ipa_nat_hw_ipv6ct_entry))) as i32), ((ipa_nat_hw_ipv6ct_entry::__bf_get_protocol(((ipv6ct_entry) as *const ipa_nat_hw_ipv6ct_entry))) as i32), ((ipa_nat_hw_ipv6ct_entry::__bf_get_next_index(((ipv6ct_entry) as *const ipa_nat_hw_ipv6ct_entry))) as i32), ((ipa_nat_hw_ipv6ct_entry::__bf_get_dest_port(((ipv6ct_entry) as *const ipa_nat_hw_ipv6ct_entry))) as i32), ((ipa_nat_hw_ipv6ct_entry::__bf_get_src_port(((ipv6ct_entry) as *const ipa_nat_hw_ipv6ct_entry))) as i32), (if (((ipa_nat_hw_ipv6ct_entry::__bf_get_out_allowed(((ipv6ct_entry) as *const ipa_nat_hw_ipv6ct_entry))) as i32)) != 0 { ((b"Allow\0".as_ptr()) as *mut u8) } else { ((b"Deny\0".as_ptr()) as *mut u8) }), (if (((ipa_nat_hw_ipv6ct_entry::__bf_get_in_allowed(((ipv6ct_entry) as *const ipa_nat_hw_ipv6ct_entry))) as i32)) != 0 { ((b"Allow\0".as_ptr()) as *mut u8) } else { ((b"Deny\0".as_ptr()) as *mut u8) }), ((ipa_nat_hw_ipv6ct_entry::__bf_get_prev_index(((ipv6ct_entry) as *const ipa_nat_hw_ipv6ct_entry))) as i32))); length = __nv; __nv };
    return length;
}

// source line 241
unsafe extern "C" fn ipa_nat_ipv6ct_stringify_entry_v_4_5(mut entry: *const core::ffi::c_void, mut buff: *mut u8, mut buff_size: u64) -> i32 {
    let mut length: i32 = 0 as i32;
    let mut ipv6ct_entry: *const ipa_nat_hw_ipv6ct_entry = ((entry) as *const ipa_nat_hw_ipv6ct_entry);
    length = ipa_nat_ipv6ct_stringify_entry_v_4_0(entry, buff, buff_size);
    { let __old = length; let __nv = __old.wrapping_add(scnprintf((buff).wrapping_offset((length) as isize), ((buff_size).wrapping_sub(((length) as u64))), ((b"\t\tucp=%s address=%s uc_activation_index=%d\n\0".as_ptr()) as *const u8), (if (((ipa_nat_hw_ipv6ct_entry::__bf_get_ucp(((ipv6ct_entry) as *const ipa_nat_hw_ipv6ct_entry))) as i32)) != 0 { ((b"Enabled\0".as_ptr()) as *mut u8) } else { ((b"Disabled\0".as_ptr()) as *mut u8) }), (if (((ipa_nat_hw_ipv6ct_entry::__bf_get_s(((ipv6ct_entry) as *const ipa_nat_hw_ipv6ct_entry))) as i32)) != 0 { ((b"System\0".as_ptr()) as *mut u8) } else { ((b"Local\0".as_ptr()) as *mut u8) }), ((ipa_nat_hw_ipv6ct_entry::__bf_get_uc_activation_index(((ipv6ct_entry) as *const ipa_nat_hw_ipv6ct_entry))) as i32))); length = __nv; __nv };
    return length;
}

// source line 259
unsafe extern "C" fn ipa_nat_ipv4_pdn_construct_entry_v_4_0(mut fields: *const core::ffi::c_void, mut address: *mut u32) {
    let mut pdn_entry: *const ipahal_nat_pdn_entry = ((fields) as *const ipahal_nat_pdn_entry);
    let mut pdn_entry_address: *mut ipa_nat_hw_pdn_entry = ((address) as *mut ipa_nat_hw_pdn_entry);
    memset(((pdn_entry_address) as *mut core::ffi::c_void), (0 as i32), (16u64));
    (*(pdn_entry_address)).public_ip = (*(pdn_entry)).public_ip;
    (*(pdn_entry_address)).src_metadata = (*(pdn_entry)).src_metadata;
    (*(pdn_entry_address)).dst_metadata = (*(pdn_entry)).dst_metadata;
}

// source line 275
unsafe extern "C" fn ipa_nat_ipv4_pdn_parse_entry_v_4_0(mut fields: *mut core::ffi::c_void, mut address: *const u32) {
    let mut pdn_entry: *mut ipahal_nat_pdn_entry = ((fields) as *mut ipahal_nat_pdn_entry);
    let mut pdn_entry_address: *const ipa_nat_hw_pdn_entry = ((address) as *const ipa_nat_hw_pdn_entry);
    (*(pdn_entry)).public_ip = (*(pdn_entry_address)).public_ip;
    (*(pdn_entry)).src_metadata = (*(pdn_entry_address)).src_metadata;
    (*(pdn_entry)).dst_metadata = (*(pdn_entry_address)).dst_metadata;
}

// source line 370
unsafe extern "C" fn ipahal_nat_check_obj(mut obj: *mut ipahal_nat_obj, mut nat_type: i32, mut ver: i32) {
    { let mut __ret_warn_on: i32 = (((!((!(((((match ((*(obj)).entry_size) { Some(__f) => __f as usize, None => 0usize }) as u64)) == ((0 as u64)))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"%s missing entry_size for version %d\n\0".as_ptr()) as *const u8), ipahal_nat_type_str(((nat_type) as u32)), ver);
    __kabi_asm_ipam_ipahal_nat_194();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    { let mut __ret_warn_on: i32 = (((!((!(((((match ((*(obj)).is_entry_zeroed) { Some(__f) => __f as usize, None => 0usize }) as u64)) == ((0 as u64)))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"%s missing is_entry_zeroed for version %d\n\0".as_ptr()) as *const u8), ipahal_nat_type_str(((nat_type) as u32)), ver);
    __kabi_asm_ipam_ipahal_nat_195();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    { let mut __ret_warn_on: i32 = (((!((!(((((match ((*(obj)).stringify_entry) { Some(__f) => __f as usize, None => 0usize }) as u64)) == ((0 as u64)))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"%s missing stringify_entry for version %d\n\0".as_ptr()) as *const u8), ipahal_nat_type_str(((nat_type) as u32)), ver);
    __kabi_asm_ipam_ipahal_nat_196();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
}

// source line 387
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipahal_nat_init(mut ipa_hw_type: u32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut zero_obj: ipahal_nat_obj = core::mem::zeroed::<ipahal_nat_obj>();
    let mut next_obj: *mut ipahal_nat_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_nat_obj);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Entry - HW_TYPE=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_nat_init\0".as_ptr()) as *const u8), (393 as i32), ipa_hw_type);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Entry - HW_TYPE=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_nat_init\0".as_ptr()) as *const u8), (393 as i32), ipa_hw_type);
            }
        }
    }
    memset((((((&raw mut (zero_obj))) as *mut ipahal_nat_obj)) as *mut core::ffi::c_void), (0 as i32), (48u64));
    if ((((ipa_hw_type) < ((0 as u32)))) || (((ipa_hw_type) >= ((((26 as i32)) as u32))))) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d invalid IPA HW type (%d)\n\0".as_ptr()) as *const u8), ((b"ipahal_nat_init\0".as_ptr()) as *const u8), (398 as i32), ipa_hw_type) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d invalid IPA HW type (%d)\n\0".as_ptr()) as *const u8), ((b"ipahal_nat_init\0".as_ptr()) as *const u8), (398 as i32), ipa_hw_type);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d invalid IPA HW type (%d)\n\0".as_ptr()) as *const u8), ((b"ipahal_nat_init\0".as_ptr()) as *const u8), (398 as i32), ipa_hw_type);
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (10 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((((i) as u32)) < (ipa_hw_type))) { break '__kf_loop_1; }
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __nv }; }
                    if !(((j) < ((4 as i32)))) { break '__kf_loop_2; }
                    next_obj = (((((((((((&raw mut (ipahal_nat_objs))) as *mut [ipahal_nat_obj; 4])).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize))) as *mut ipahal_nat_obj)).wrapping_offset((j) as isize))) as *mut ipahal_nat_obj);
                    if (!((memcmp(((next_obj) as *const core::ffi::c_void), (((((&raw mut (zero_obj))) as *mut ipahal_nat_obj)) as *const core::ffi::c_void), (48u64))) != 0)) {
                        memcpy(((next_obj) as *mut core::ffi::c_void), (((((((((((((&raw mut (ipahal_nat_objs))) as *mut [ipahal_nat_obj; 4])).wrapping_offset((i) as isize))) as *mut ipahal_nat_obj)).wrapping_offset((j) as isize))) as *mut ipahal_nat_obj)) as *const core::ffi::c_void), (48u64));
                    } else {
                        ipahal_nat_check_obj(next_obj, j, ((i).wrapping_add((1 as i32))));
                    }
                }
            }
        }
    }
    return (0 as i32);
}

// source line 417
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipahal_nat_type_str(mut nat_type: u32) -> *const u8 {
    if ((((nat_type) < ((0 as u32)))) || (((nat_type) >= ((((4 as i32)) as u32))))) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d requested NAT type %d is invalid\n\0".as_ptr()) as *const u8), ((b"ipahal_nat_type_str\0".as_ptr()) as *const u8), (420 as i32), nat_type) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d requested NAT type %d is invalid\n\0".as_ptr()) as *const u8), ((b"ipahal_nat_type_str\0".as_ptr()) as *const u8), (420 as i32), nat_type);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d requested NAT type %d is invalid\n\0".as_ptr()) as *const u8), ((b"ipahal_nat_type_str\0".as_ptr()) as *const u8), (420 as i32), nat_type);
                }
            }
        }
        return ((b"Invalid NAT type\0".as_ptr()) as *const u8);
    }
    return (*((((&raw mut (ipahal_nat_type_to_str))) as *mut *const u8)).wrapping_offset((nat_type) as isize));
}

// source line 427
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipahal_nat_entry_size(mut nat_type: u32, mut entry_size: *mut u64) -> i32 {
    if ({ let mut __ret_warn_on: i32 = (((!((!(((entry_size) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u64)))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"entry_size is NULL\n\0".as_ptr()) as *const u8));
    __kabi_asm_ipam_ipahal_nat_197();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    if ({ let mut __ret_warn_on: i32 = (((!((!(((((nat_type) < ((0 as u32)))) || (((nat_type) >= ((((4 as i32)) as u32)))))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"requested NAT type %d is invalid\n\0".as_ptr()) as *const u8), nat_type);
    __kabi_asm_ipam_ipahal_nat_198();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Get the entry size for NAT type=%s\n\0".as_ptr()) as *const u8), ((b"ipahal_nat_entry_size\0".as_ptr()) as *const u8), (436 as i32), ipahal_nat_type_str(nat_type));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Get the entry size for NAT type=%s\n\0".as_ptr()) as *const u8), ((b"ipahal_nat_entry_size\0".as_ptr()) as *const u8), (436 as i32), ipahal_nat_type_str(nat_type));
            }
        }
    }
    (*(entry_size)) = ((((*((((((((&raw mut (ipahal_nat_objs))) as *mut [ipahal_nat_obj; 4])).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))) as *mut ipahal_nat_obj)).wrapping_offset((nat_type) as isize))).entry_size).unwrap_unchecked())();
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d The entry size is %zu\n\0".as_ptr()) as *const u8), ((b"ipahal_nat_entry_size\0".as_ptr()) as *const u8), (441 as i32), (*(entry_size)));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d The entry size is %zu\n\0".as_ptr()) as *const u8), ((b"ipahal_nat_entry_size\0".as_ptr()) as *const u8), (441 as i32), (*(entry_size)));
            }
        }
    }
    return (0 as i32);
}

// source line 446
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipahal_nat_is_entry_zeroed(mut nat_type: u32, mut entry: *mut core::ffi::c_void, mut entry_zeroed: *mut bool) -> i32 {
    let mut nat_ptr: *mut ipahal_nat_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_nat_obj);
    if ({ let mut __ret_warn_on: i32 = (((!((!(((((entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)))) || (((entry_zeroed) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut bool)))))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"NULL pointer received\n\0".as_ptr()) as *const u8));
    __kabi_asm_ipam_ipahal_nat_199();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    if ({ let mut __ret_warn_on: i32 = (((!((!(((((nat_type) < ((0 as u32)))) || (((nat_type) >= ((((4 as i32)) as u32)))))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"requested NAT type %d is invalid\n\0".as_ptr()) as *const u8), nat_type);
    __kabi_asm_ipam_ipahal_nat_200();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Determine whether the entry is zeroed for NAT type=%s\n\0".as_ptr()) as *const u8), ((b"ipahal_nat_is_entry_zeroed\0".as_ptr()) as *const u8), (459 as i32), ipahal_nat_type_str(nat_type));
            }
        }
    }
    nat_ptr = (((((((((((&raw mut (ipahal_nat_objs))) as *mut [ipahal_nat_obj; 4])).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))) as *mut ipahal_nat_obj)).wrapping_offset((nat_type) as isize))) as *mut ipahal_nat_obj);
    (*(entry_zeroed)) = (((*(nat_ptr)).is_entry_zeroed).unwrap_unchecked())(((entry) as *const core::ffi::c_void));
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d The entry is %szeroed\n\0".as_ptr()) as *const u8), ((b"ipahal_nat_is_entry_zeroed\0".as_ptr()) as *const u8), (466 as i32), (if ((((*(entry_zeroed))) as i32)) != 0 { ((b"\0".as_ptr()) as *mut u8) } else { ((b"not \0".as_ptr()) as *mut u8) }));
            }
        }
    }
    return (0 as i32);
}

// source line 471
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipahal_nat_is_entry_valid(mut nat_type: u32, mut entry: *mut core::ffi::c_void, mut entry_valid: *mut bool) -> i32 {
    let mut nat_obj: *mut ipahal_nat_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_nat_obj);
    if ({ let mut __ret_warn_on: i32 = (((!((!(((((entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)))) || (((entry_valid) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut bool)))))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"NULL pointer received\n\0".as_ptr()) as *const u8));
    __kabi_asm_ipam_ipahal_nat_201();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    if ({ let mut __ret_warn_on: i32 = (((!((!(((((nat_type) < ((0 as u32)))) || (((nat_type) >= ((((4 as i32)) as u32)))))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"requested NAT type %d is invalid\n\0".as_ptr()) as *const u8), nat_type);
    __kabi_asm_ipam_ipahal_nat_202();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Determine whether the entry is valid for NAT type=%s\n\0".as_ptr()) as *const u8), ((b"ipahal_nat_is_entry_valid\0".as_ptr()) as *const u8), (484 as i32), ipahal_nat_type_str(nat_type));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Determine whether the entry is valid for NAT type=%s\n\0".as_ptr()) as *const u8), ((b"ipahal_nat_is_entry_valid\0".as_ptr()) as *const u8), (484 as i32), ipahal_nat_type_str(nat_type));
            }
        }
    }
    nat_obj = (((((((((((&raw mut (ipahal_nat_objs))) as *mut [ipahal_nat_obj; 4])).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))) as *mut ipahal_nat_obj)).wrapping_offset((nat_type) as isize))) as *mut ipahal_nat_obj);
    (*(entry_valid)) = (((*(nat_obj)).is_entry_valid).unwrap_unchecked())(((entry) as *const core::ffi::c_void));
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d The entry is %svalid\n\0".as_ptr()) as *const u8), ((b"ipahal_nat_is_entry_valid\0".as_ptr()) as *const u8), (487 as i32), (if ((((*(entry_valid))) as i32)) != 0 { ((b"\0".as_ptr()) as *mut u8) } else { ((b"not \0".as_ptr()) as *mut u8) }));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d The entry is %svalid\n\0".as_ptr()) as *const u8), ((b"ipahal_nat_is_entry_valid\0".as_ptr()) as *const u8), (487 as i32), (if ((((*(entry_valid))) as i32)) != 0 { ((b"\0".as_ptr()) as *mut u8) } else { ((b"not \0".as_ptr()) as *mut u8) }));
            }
        }
    }
    return (0 as i32);
}

// source line 492
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipahal_nat_stringify_entry(mut nat_type: u32, mut entry: *mut core::ffi::c_void, mut buff: *mut u8, mut buff_size: u64) -> i32 {
    let mut result: i32 = 0 as i32;
    let mut nat_obj_ptr: *mut ipahal_nat_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_nat_obj);
    if ({ let mut __ret_warn_on: i32 = (((!((!(((((entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)))) || (((buff) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)))))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"NULL pointer received\n\0".as_ptr()) as *const u8));
    __kabi_asm_ipam_ipahal_nat_203();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    if ({ let mut __ret_warn_on: i32 = (((!((!((!((buff_size) != 0))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"The output buff size is zero\n\0".as_ptr()) as *const u8));
    __kabi_asm_ipam_ipahal_nat_204();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    if ({ let mut __ret_warn_on: i32 = (((!((!(((((nat_type) < ((0 as u32)))) || (((nat_type) >= ((((4 as i32)) as u32)))))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"requested NAT type %d is invalid\n\0".as_ptr()) as *const u8), nat_type);
    __kabi_asm_ipam_ipahal_nat_205();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    nat_obj_ptr = (((((((((((&raw mut (ipahal_nat_objs))) as *mut [ipahal_nat_obj; 4])).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))) as *mut ipahal_nat_obj)).wrapping_offset((nat_type) as isize))) as *mut ipahal_nat_obj);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Create the string for the entry of NAT type=%s\n\0".as_ptr()) as *const u8), ((b"ipahal_nat_stringify_entry\0".as_ptr()) as *const u8), (510 as i32), ipahal_nat_type_str(nat_type));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Create the string for the entry of NAT type=%s\n\0".as_ptr()) as *const u8), ((b"ipahal_nat_stringify_entry\0".as_ptr()) as *const u8), (510 as i32), ipahal_nat_type_str(nat_type));
            }
        }
    }
    result = (((*(nat_obj_ptr)).stringify_entry).unwrap_unchecked())(((entry) as *const core::ffi::c_void), buff, buff_size);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d The string successfully created with length %d\n\0".as_ptr()) as *const u8), ((b"ipahal_nat_stringify_entry\0".as_ptr()) as *const u8), (515 as i32), result);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d The string successfully created with length %d\n\0".as_ptr()) as *const u8), ((b"ipahal_nat_stringify_entry\0".as_ptr()) as *const u8), (515 as i32), result);
            }
        }
    }
    return result;
}

// source line 520
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipahal_nat_construct_entry(mut nat_type: u32, mut fields: *const core::ffi::c_void, mut address: *mut core::ffi::c_void) -> i32 {
    let mut nat_obj_ptr: *mut ipahal_nat_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_nat_obj);
    if ({ let mut __ret_warn_on: i32 = (((!((!(((((address) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)))) || (((fields) == ((core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void)))))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"NULL pointer received\n\0".as_ptr()) as *const u8));
    __kabi_asm_ipam_ipahal_nat_206();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    if ({ let mut __ret_warn_on: i32 = (((!((!(((((nat_type) < ((0 as u32)))) || (((nat_type) >= ((((4 as i32)) as u32)))))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"requested NAT type %d is invalid\n\0".as_ptr()) as *const u8), nat_type);
    __kabi_asm_ipam_ipahal_nat_207();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Create %s entry using given fields\n\0".as_ptr()) as *const u8), ((b"ipahal_nat_construct_entry\0".as_ptr()) as *const u8), (533 as i32), ipahal_nat_type_str(nat_type));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Create %s entry using given fields\n\0".as_ptr()) as *const u8), ((b"ipahal_nat_construct_entry\0".as_ptr()) as *const u8), (533 as i32), ipahal_nat_type_str(nat_type));
            }
        }
    }
    nat_obj_ptr = (((((((((((&raw mut (ipahal_nat_objs))) as *mut [ipahal_nat_obj; 4])).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))) as *mut ipahal_nat_obj)).wrapping_offset((nat_type) as isize))) as *mut ipahal_nat_obj);
    (((*(nat_obj_ptr)).construct_entry).unwrap_unchecked())(fields, ((address) as *mut u32));
    return (0 as i32);
}

// source line 543
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipahal_nat_parse_entry(mut nat_type: u32, mut fields: *mut core::ffi::c_void, mut address: *const core::ffi::c_void) -> i32 {
    let mut nat_obj_ptr: *mut ipahal_nat_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_nat_obj);
    if ({ let mut __ret_warn_on: i32 = (((!((!(((((address) == ((core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void)))) || (((fields) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)))))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"NULL pointer received\n\0".as_ptr()) as *const u8));
    __kabi_asm_ipam_ipahal_nat_208();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    if ({ let mut __ret_warn_on: i32 = (((!((!(((((nat_type) < ((0 as u32)))) || (((nat_type) >= ((((4 as i32)) as u32)))))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"requested NAT type %d is invalid\n\0".as_ptr()) as *const u8), nat_type);
    __kabi_asm_ipam_ipahal_nat_209();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Get the parsed values for NAT type=%s\n\0".as_ptr()) as *const u8), ((b"ipahal_nat_parse_entry\0".as_ptr()) as *const u8), (555 as i32), ipahal_nat_type_str(nat_type));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Get the parsed values for NAT type=%s\n\0".as_ptr()) as *const u8), ((b"ipahal_nat_parse_entry\0".as_ptr()) as *const u8), (555 as i32), ipahal_nat_type_str(nat_type));
            }
        }
    }
    nat_obj_ptr = (((((((((((&raw mut (ipahal_nat_objs))) as *mut [ipahal_nat_obj; 4])).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))) as *mut ipahal_nat_obj)).wrapping_offset((nat_type) as isize))) as *mut ipahal_nat_obj);
    (((*(nat_obj_ptr)).parse_entry).unwrap_unchecked())(fields, ((address) as *const u32));
    return (0 as i32);
}

