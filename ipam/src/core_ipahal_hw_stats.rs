// ===========================================================================
// LAYER 1: Module Core Logic — ipahal_hw_stats
// Source: qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_v3/ipahal/ipahal_hw_stats.c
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
    pub static mut ipahal_hw_stats_objs: [[ipahal_hw_stats_obj; 4]; 26] = unsafe { { let mut __init: [[ipahal_hw_stats_obj; 4]; 26] = core::mem::zeroed();
__init[14][0].generate_init_pyld = Some(ipahal_generate_init_pyld_quota);
__init[14][0].get_offset = Some(ipahal_get_offset_quota);
__init[14][0].parse_stats = Some(ipahal_parse_stats_quota);
__init[14][1].generate_init_pyld = Some(ipahal_generate_init_pyld_tethering);
__init[14][1].get_offset = Some(ipahal_get_offset_tethering);
__init[14][1].parse_stats = Some(ipahal_parse_stats_tethering);
__init[14][2].generate_init_pyld = Some(ipahal_generate_init_pyld_flt_rt);
__init[14][2].get_offset = Some(ipahal_get_offset_flt_rt);
__init[14][2].parse_stats = Some(ipahal_parse_stats_flt_rt);
__init[14][3].generate_init_pyld = Some(ipahal_generate_init_pyld_drop);
__init[14][3].get_offset = Some(ipahal_get_offset_drop);
__init[14][3].parse_stats = Some(ipahal_parse_stats_drop);
__init[17][0].generate_init_pyld = Some(ipahal_generate_init_pyld_quota);
__init[17][0].get_offset = Some(ipahal_get_offset_quota);
__init[17][0].parse_stats = Some(ipahal_parse_stats_quota);
__init[17][2].generate_init_pyld = Some(ipahal_generate_init_pyld_flt_rt_v4_5);
__init[17][2].get_offset = Some(ipahal_get_offset_flt_rt_v4_5);
__init[17][2].parse_stats = Some(ipahal_parse_stats_flt_rt_v4_5);
__init[17][1].generate_init_pyld = Some(ipahal_generate_init_pyld_tethering);
__init[17][1].get_offset = Some(ipahal_get_offset_tethering);
__init[17][1].parse_stats = Some(ipahal_parse_stats_tethering);
__init[17][3].generate_init_pyld = Some(ipahal_generate_init_pyld_drop);
__init[17][3].get_offset = Some(ipahal_get_offset_drop);
__init[17][3].parse_stats = Some(ipahal_parse_stats_drop);
__init[21][1].generate_init_pyld = Some(ipahal_generate_init_pyld_tethering_v5_0);
__init[21][1].get_offset = Some(ipahal_get_offset_tethering_v5_0);
__init[21][1].parse_stats = Some(ipahal_parse_stats_tethering_v5_0);
__init[21][0].generate_init_pyld = Some(ipahal_generate_init_pyld_quota_v5_0);
__init[21][0].get_offset = Some(ipahal_get_offset_quota_v5_0);
__init[21][0].parse_stats = Some(ipahal_parse_stats_quota_v5_0);
__init[21][3].generate_init_pyld = Some(ipahal_generate_init_pyld_drop_v5_0);
__init[21][3].get_offset = Some(ipahal_get_offset_drop_v5_0);
__init[21][3].parse_stats = Some(ipahal_parse_stats_drop_v5_0);
__init[23][1].generate_init_pyld = Some(ipahal_generate_init_pyld_tethering_v5_2);
__init[23][1].get_offset = Some(ipahal_get_offset_tethering_v5_0);
__init[23][1].parse_stats = Some(ipahal_parse_stats_tethering_v5_0);
__init[24][1].generate_init_pyld = Some(ipahal_generate_init_pyld_tethering_v5_0);
__init[24][1].get_offset = Some(ipahal_get_offset_tethering_v5_0);
__init[24][1].parse_stats = Some(ipahal_parse_stats_tethering_v5_0);
__init } };
}
use __globals::ipahal_hw_stats_objs;

// source line 20
unsafe extern "C" fn _count_ones(mut number: u32) -> i32 {
    let mut count: i32 = (0 as i32);
    '__kf_loop_1: while (number) != 0 {
        { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
        number = ((number) & (((number).wrapping_sub((((1 as i32)) as u32)))));
    }
    return count;
}

// source line 32
unsafe extern "C" fn ipahal_generate_init_pyld_quota(mut params: *mut core::ffi::c_void, mut is_atomic_ctx: bool) -> *mut ipahal_stats_init_pyld {
    let mut pyld: *mut ipahal_stats_init_pyld = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_stats_init_pyld);
    let mut r#in: *mut ipahal_stats_init_quota = ((params) as *mut ipahal_stats_init_quota);
    let mut entries: i32 = _count_ones((*((((&raw mut (*(r#in)).enabled_bitmask)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d entries = %d\n\0".as_ptr()) as *const u8), ((b"ipahal_generate_init_pyld_quota\0".as_ptr()) as *const u8), (40 as i32), entries);
            }
        }
    }
    pyld = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((4u64)).wrapping_add(((((entries) as u64)).wrapping_mul((24u64))))), (if (((is_atomic_ctx) as i32)) != 0 { (2080 as u32) } else { (3264 as u32) }), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((4u64)).wrapping_add(((((entries) as u64)).wrapping_mul((24u64))))), (if (((is_atomic_ctx) as i32)) != 0 { (2080 as u32) } else { (3264 as u32) }), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipahal_stats_init_pyld);
    if (!(!(pyld).is_null())) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d no mem\n\0".as_ptr()) as *const u8), ((b"ipahal_generate_init_pyld_quota\0".as_ptr()) as *const u8), (44 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d no mem\n\0".as_ptr()) as *const u8), ((b"ipahal_generate_init_pyld_quota\0".as_ptr()) as *const u8), (44 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d no mem\n\0".as_ptr()) as *const u8), ((b"ipahal_generate_init_pyld_quota\0".as_ptr()) as *const u8), (44 as i32));
                }
            }
        }
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_stats_init_pyld);
    }
    (*(pyld)).len = ((((((entries) as u64)).wrapping_mul((24u64)))) as u16);
    return pyld;
}

// source line 52
unsafe extern "C" fn ipahal_generate_init_pyld_quota_v5_0(mut params: *mut core::ffi::c_void, mut is_atomic_ctx: bool) -> *mut ipahal_stats_init_pyld {
    let mut pyld: *mut ipahal_stats_init_pyld = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_stats_init_pyld);
    let mut r#in: *mut ipahal_stats_init_quota = ((params) as *mut ipahal_stats_init_quota);
    let mut i: i32 = 0 as i32;
    let mut entries: i32 = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            { let __old = entries; let __nv = __old.wrapping_add(_count_ones((*((((&raw mut (*(r#in)).enabled_bitmask)) as *mut u32)).wrapping_offset((i) as isize)))); entries = __nv; __nv };
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d entries = %d\n\0".as_ptr()) as *const u8), ((b"ipahal_generate_init_pyld_quota_v5_0\0".as_ptr()) as *const u8), (64 as i32), entries);
            }
        }
    }
    pyld = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((4u64)).wrapping_add(((((entries) as u64)).wrapping_mul((24u64))))), (if (((is_atomic_ctx) as i32)) != 0 { (2080 as u32) } else { (3264 as u32) }), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((4u64)).wrapping_add(((((entries) as u64)).wrapping_mul((24u64))))), (if (((is_atomic_ctx) as i32)) != 0 { (2080 as u32) } else { (3264 as u32) }), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipahal_stats_init_pyld);
    if (!(!(pyld).is_null())) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d no mem\n\0".as_ptr()) as *const u8), ((b"ipahal_generate_init_pyld_quota_v5_0\0".as_ptr()) as *const u8), (68 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d no mem\n\0".as_ptr()) as *const u8), ((b"ipahal_generate_init_pyld_quota_v5_0\0".as_ptr()) as *const u8), (68 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d no mem\n\0".as_ptr()) as *const u8), ((b"ipahal_generate_init_pyld_quota_v5_0\0".as_ptr()) as *const u8), (68 as i32));
                }
            }
        }
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_stats_init_pyld);
    }
    (*(pyld)).len = ((((((entries) as u64)).wrapping_mul((24u64)))) as u16);
    return pyld;
}

// source line 76
unsafe extern "C" fn ipahal_get_offset_quota(mut params: *mut core::ffi::c_void, mut out: *mut ipahal_stats_offset) -> i32 {
    let mut r#in: *mut ipahal_stats_get_offset_quota = ((params) as *mut ipahal_stats_get_offset_quota);
    let mut entries: i32 = _count_ones((*((((&raw mut ((*(r#in)).init).enabled_bitmask)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d \n\0".as_ptr()) as *const u8), ((b"ipahal_get_offset_quota\0".as_ptr()) as *const u8), (83 as i32));
            }
        }
    }
    (*(out)).offset = (0 as u32);
    (*(out)).size = ((((((entries) as u64)).wrapping_mul((24u64)))) as u16);
    return (0 as i32);
}

// source line 90
unsafe extern "C" fn ipahal_get_offset_quota_v5_0(mut params: *mut core::ffi::c_void, mut out: *mut ipahal_stats_offset) -> i32 {
    let mut r#in: *mut ipahal_stats_get_offset_quota = ((params) as *mut ipahal_stats_get_offset_quota);
    let mut i: i32 = 0 as i32;
    let mut entries: i32 = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            { let __old = entries; let __nv = __old.wrapping_add(_count_ones((*((((&raw mut ((*(r#in)).init).enabled_bitmask)) as *mut u32)).wrapping_offset((i) as isize)))); entries = __nv; __nv };
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d \n\0".as_ptr()) as *const u8), ((b"ipahal_get_offset_quota_v5_0\0".as_ptr()) as *const u8), (100 as i32));
            }
        }
    }
    (*(out)).offset = (0 as u32);
    (*(out)).size = ((((((entries) as u64)).wrapping_mul((24u64)))) as u16);
    return (0 as i32);
}

// source line 107
unsafe extern "C" fn ipahal_parse_stats_quota(mut init_params: *mut core::ffi::c_void, mut raw_stats: *mut core::ffi::c_void, mut parsed_stats: *mut core::ffi::c_void) -> i32 {
    let mut init: *mut ipahal_stats_init_quota = ((init_params) as *mut ipahal_stats_init_quota);
    let mut raw_hw: *mut ipahal_stats_quota_hw = ((raw_stats) as *mut ipahal_stats_quota_hw);
    let mut out: *mut ipahal_stats_quota_all = ((parsed_stats) as *mut ipahal_stats_quota_all);
    let mut stat_idx: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    memset(((out) as *mut core::ffi::c_void), (0 as i32), (1152u64));
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d \n\0".as_ptr()) as *const u8), ((b"ipahal_parse_stats_quota\0".as_ptr()) as *const u8), (120 as i32));
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((32 as i32)))) { break '__kf_loop_1; }
            if ((((*((((&raw mut (*(init)).enabled_bitmask)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((((1 as i32)) << ((i) as u32))) as u32)))) != 0 {
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d pipe %d stat_idx %d\n\0".as_ptr()) as *const u8), ((b"ipahal_parse_stats_quota\0".as_ptr()) as *const u8), (123 as i32), i, stat_idx);
                        }
                    }
                }
                ((*((((&raw mut (*(out)).stats)) as *mut ipahal_stats_quota)).wrapping_offset((i) as isize))).num_ipv4_bytes = ((*(raw_hw).wrapping_offset((stat_idx) as isize))).num_ipv4_bytes;
                ((*((((&raw mut (*(out)).stats)) as *mut ipahal_stats_quota)).wrapping_offset((i) as isize))).num_ipv4_pkts = ipahal_stats_quota_hw::__bf_get_num_ipv4_pkts(((((raw_hw).wrapping_offset((stat_idx) as isize))) as *const ipahal_stats_quota_hw));
                ((*((((&raw mut (*(out)).stats)) as *mut ipahal_stats_quota)).wrapping_offset((i) as isize))).num_ipv6_pkts = ipahal_stats_quota_hw::__bf_get_num_ipv6_pkts(((((raw_hw).wrapping_offset((stat_idx) as isize))) as *const ipahal_stats_quota_hw));
                ((*((((&raw mut (*(out)).stats)) as *mut ipahal_stats_quota)).wrapping_offset((i) as isize))).num_ipv6_bytes = ((*(raw_hw).wrapping_offset((stat_idx) as isize))).num_ipv6_bytes;
                { let __old = stat_idx; let __nv = (__old).wrapping_add(1); stat_idx = __nv; __old };
            }
        }
    }
    return (0 as i32);
}

// source line 139
unsafe extern "C" fn ipahal_parse_stats_quota_v5_0(mut init_params: *mut core::ffi::c_void, mut raw_stats: *mut core::ffi::c_void, mut parsed_stats: *mut core::ffi::c_void) -> i32 {
    let mut init: *mut ipahal_stats_init_quota = ((init_params) as *mut ipahal_stats_init_quota);
    let mut raw_hw: *mut ipahal_stats_quota_hw = ((raw_stats) as *mut ipahal_stats_quota_hw);
    let mut out: *mut ipahal_stats_quota_all = ((parsed_stats) as *mut ipahal_stats_quota_all);
    let mut stat_idx: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut reg_idx: i32 = 0 as i32;
    memset(((out) as *mut core::ffi::c_void), (0 as i32), (1152u64));
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d \n\0".as_ptr()) as *const u8), ((b"ipahal_parse_stats_quota_v5_0\0".as_ptr()) as *const u8), (152 as i32));
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((36 as i32)))) { break '__kf_loop_1; }
            reg_idx = ((ipahal_get_ep_reg_idx(((i) as u32))) as i32);
            if ((((*((((&raw mut (*(init)).enabled_bitmask)) as *mut u32)).wrapping_offset((reg_idx) as isize))) & (ipahal_get_ep_bit(((i) as u32))))) != 0 {
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d pipe %d stat_idx %d\n\0".as_ptr()) as *const u8), ((b"ipahal_parse_stats_quota_v5_0\0".as_ptr()) as *const u8), (156 as i32), i, stat_idx);
                        }
                    }
                }
                ((*((((&raw mut (*(out)).stats)) as *mut ipahal_stats_quota)).wrapping_offset((i) as isize))).num_ipv4_bytes = ((*(raw_hw).wrapping_offset((stat_idx) as isize))).num_ipv4_bytes;
                ((*((((&raw mut (*(out)).stats)) as *mut ipahal_stats_quota)).wrapping_offset((i) as isize))).num_ipv4_pkts = ipahal_stats_quota_hw::__bf_get_num_ipv4_pkts(((((raw_hw).wrapping_offset((stat_idx) as isize))) as *const ipahal_stats_quota_hw));
                ((*((((&raw mut (*(out)).stats)) as *mut ipahal_stats_quota)).wrapping_offset((i) as isize))).num_ipv6_pkts = ipahal_stats_quota_hw::__bf_get_num_ipv6_pkts(((((raw_hw).wrapping_offset((stat_idx) as isize))) as *const ipahal_stats_quota_hw));
                ((*((((&raw mut (*(out)).stats)) as *mut ipahal_stats_quota)).wrapping_offset((i) as isize))).num_ipv6_bytes = ((*(raw_hw).wrapping_offset((stat_idx) as isize))).num_ipv6_bytes;
                { let __old = stat_idx; let __nv = (__old).wrapping_add(1); stat_idx = __nv; __old };
            }
        }
    }
    return (0 as i32);
}

// source line 172
unsafe extern "C" fn ipahal_generate_init_pyld_tethering(mut params: *mut core::ffi::c_void, mut is_atomic_ctx: bool) -> *mut ipahal_stats_init_pyld {
    let mut pyld: *mut ipahal_stats_init_pyld = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_stats_init_pyld);
    let mut r#in: *mut ipahal_stats_init_tethering = ((params) as *mut ipahal_stats_init_tethering);
    let mut hdr_entries: i32 = _count_ones((*((((&raw mut (*(r#in)).prod_bitmask)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
    let mut entries: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut pyld_ptr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut incremental_offset: u32 = 0 as u32;
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d prod entries = %d\n\0".as_ptr()) as *const u8), ((b"ipahal_generate_init_pyld_tethering\0".as_ptr()) as *const u8), (184 as i32), hdr_entries);
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((32 as u64)))) { break '__kf_loop_1; }
            if ((((*((((&raw mut (*(r#in)).prod_bitmask)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((((1 as i32)) << ((i) as u32))) as u32)))) != 0 {
                if (((*((((((((&raw mut (*(r#in)).cons_bitmask)) as *mut [u32; 2])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) == ((0 as u32))) {
                    {
                        { {
}
_printk(((b"\x013ipahal %s:%d no cons bitmask for prod %d\n\0".as_ptr()) as *const u8), ((b"ipahal_generate_init_pyld_tethering\0".as_ptr()) as *const u8), (188 as i32), i) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d no cons bitmask for prod %d\n\0".as_ptr()) as *const u8), ((b"ipahal_generate_init_pyld_tethering\0".as_ptr()) as *const u8), (188 as i32), i);
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d no cons bitmask for prod %d\n\0".as_ptr()) as *const u8), ((b"ipahal_generate_init_pyld_tethering\0".as_ptr()) as *const u8), (188 as i32), i);
                            }
                        }
                    }
                    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_stats_init_pyld);
                }
                { let __old = entries; let __nv = __old.wrapping_add(_count_ones((*((((((((&raw mut (*(r#in)).cons_bitmask)) as *mut [u32; 2])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)))); entries = __nv; __nv };
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d sum all entries = %d\n\0".as_ptr()) as *const u8), ((b"ipahal_generate_init_pyld_tethering\0".as_ptr()) as *const u8), (194 as i32), entries);
            }
        }
    }
    pyld = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((((4u64)).wrapping_add(((((hdr_entries) as u64)).wrapping_mul((8u64)))))).wrapping_add(((((entries) as u64)).wrapping_mul((24u64))))), (if (((is_atomic_ctx) as i32)) != 0 { (2080 as u32) } else { (3264 as u32) }), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((((4u64)).wrapping_add(((((hdr_entries) as u64)).wrapping_mul((8u64)))))).wrapping_add(((((entries) as u64)).wrapping_mul((24u64))))), (if (((is_atomic_ctx) as i32)) != 0 { (2080 as u32) } else { (3264 as u32) }), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipahal_stats_init_pyld);
    if (!(!(pyld).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_stats_init_pyld);
    }
    (*(pyld)).len = ((((((((hdr_entries) as u64)).wrapping_mul((8u64)))).wrapping_add(((((entries) as u64)).wrapping_mul((24u64)))))) as u16);
    pyld_ptr = (((((&raw mut (*(pyld)).data)) as *mut u8)) as *mut core::ffi::c_void);
    incremental_offset = (({ let __a: u64 = ((((hdr_entries) as u64)).wrapping_mul((8u64))); let __b: u64 = (((8 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((32 as u64)))) { break '__kf_loop_2; }
            if ((((*((((&raw mut (*(r#in)).prod_bitmask)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((((1 as i32)) << ((i) as u32))) as u32)))) != 0 {
                let mut hdr: *mut ipahal_stats_tethering_hdr_hw = ((pyld_ptr) as *mut ipahal_stats_tethering_hdr_hw);
                ipahal_stats_tethering_hdr_hw::__bf_set_dst_mask(((hdr) as *mut ipahal_stats_tethering_hdr_hw), (((*((((((((&raw mut (*(r#in)).cons_bitmask)) as *mut [u32; 2])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as u64));
                ipahal_stats_tethering_hdr_hw::__bf_set_offset(((hdr) as *mut ipahal_stats_tethering_hdr_hw), ((incremental_offset) as u64));
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d hdr->dst_mask=0x%x\n\0".as_ptr()) as *const u8), ((b"ipahal_generate_init_pyld_tethering\0".as_ptr()) as *const u8), (216 as i32), ((ipahal_stats_tethering_hdr_hw::__bf_get_dst_mask(((hdr) as *const ipahal_stats_tethering_hdr_hw))) as u32));
                        }
                    }
                }
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d hdr->offset=0x%x\n\0".as_ptr()) as *const u8), ((b"ipahal_generate_init_pyld_tethering\0".as_ptr()) as *const u8), (217 as i32), ((ipahal_stats_tethering_hdr_hw::__bf_get_offset(((hdr) as *const ipahal_stats_tethering_hdr_hw))) as u32));
                        }
                    }
                }
                { let __old = incremental_offset; let __nv = __old.wrapping_add((({ let __a: u64 = ((((_count_ones((*((((((((&raw mut (*(r#in)).cons_bitmask)) as *mut [u32; 2])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)))) as u64)).wrapping_mul((24u64))); let __b: u64 = (((8 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32)); incremental_offset = __nv; __nv };
                { let __old = pyld_ptr; let __nv = (((__old) as *mut u8).wrapping_offset(((8u64)) as isize) as *mut core::ffi::c_void); pyld_ptr = __nv; __nv };
            }
        }
    }
    return pyld;
}

// source line 229
unsafe extern "C" fn ipahal_generate_init_pyld_tethering_v5_0(mut params: *mut core::ffi::c_void, mut is_atomic_ctx: bool) -> *mut ipahal_stats_init_pyld {
    let mut pyld: *mut ipahal_stats_init_pyld = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_stats_init_pyld);
    let mut r#in: *mut ipahal_stats_init_tethering = ((params) as *mut ipahal_stats_init_tethering);
    let mut hdr_entries: i32 = (0 as i32);
    let mut entries: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut reg_idx: i32 = 0 as i32;
    let mut pyld_ptr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut incremental_offset: u32 = 0 as u32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            { let __old = hdr_entries; let __nv = __old.wrapping_add(_count_ones((*((((&raw mut (*(r#in)).prod_bitmask)) as *mut u32)).wrapping_offset((i) as isize)))); hdr_entries = __nv; __nv };
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d prod entries = %d\n\0".as_ptr()) as *const u8), ((b"ipahal_generate_init_pyld_tethering_v5_0\0".as_ptr()) as *const u8), (244 as i32), hdr_entries);
            }
        }
    }
    reg_idx = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((36 as i32)))) { break '__kf_loop_2; }
            if ((((i) > ((0 as i32)))) && ((!(({ let __a: i32 = i; let __b: i32 = (32 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) != 0)))) {
                { let __old = reg_idx; let __nv = (__old).wrapping_add(1); reg_idx = __nv; __old };
            }
            if ((((reg_idx) < ((2 as i32)))) && (((((*((((&raw mut (*(r#in)).prod_bitmask)) as *mut u32)).wrapping_offset((reg_idx) as isize))) & (ipahal_get_ep_bit(((i) as u32))))) != 0)) {
                let mut has_cons: bool = ((0 as i32)) != 0;
                {
                    j = (0 as i32);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((j) < ((2 as i32)))) { break '__kf_loop_3; }
                        if ((*((((((((&raw mut (*(r#in)).cons_bitmask)) as *mut [u32; 2])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset((j) as isize))) != 0 {
                            has_cons = ((1 as i32)) != 0;
                            { let __old = entries; let __nv = __old.wrapping_add(_count_ones((*((((((((&raw mut (*(r#in)).cons_bitmask)) as *mut [u32; 2])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset((j) as isize)))); entries = __nv; __nv };
                        }
                    }
                }
                if (!(has_cons)) {
                    {
                        { {
}
_printk(((b"\x013ipahal %s:%d no cons bitmask for prod %d\n\0".as_ptr()) as *const u8), ((b"ipahal_generate_init_pyld_tethering_v5_0\0".as_ptr()) as *const u8), (262 as i32), i) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d no cons bitmask for prod %d\n\0".as_ptr()) as *const u8), ((b"ipahal_generate_init_pyld_tethering_v5_0\0".as_ptr()) as *const u8), (262 as i32), i);
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d no cons bitmask for prod %d\n\0".as_ptr()) as *const u8), ((b"ipahal_generate_init_pyld_tethering_v5_0\0".as_ptr()) as *const u8), (262 as i32), i);
                            }
                        }
                    }
                    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_stats_init_pyld);
                }
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d sum all entries = %d\n\0".as_ptr()) as *const u8), ((b"ipahal_generate_init_pyld_tethering_v5_0\0".as_ptr()) as *const u8), (267 as i32), entries);
            }
        }
    }
    pyld = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((((4u64)).wrapping_add(((((hdr_entries) as u64)).wrapping_mul((24u64)))))).wrapping_add(((((entries) as u64)).wrapping_mul((24u64))))), (if (((is_atomic_ctx) as i32)) != 0 { (2080 as u32) } else { (3264 as u32) }), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((((4u64)).wrapping_add(((((hdr_entries) as u64)).wrapping_mul((24u64)))))).wrapping_add(((((entries) as u64)).wrapping_mul((24u64))))), (if (((is_atomic_ctx) as i32)) != 0 { (2080 as u32) } else { (3264 as u32) }), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipahal_stats_init_pyld);
    if (!(!(pyld).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_stats_init_pyld);
    }
    (*(pyld)).len = ((((((((hdr_entries) as u64)).wrapping_mul((24u64)))).wrapping_add(((((entries) as u64)).wrapping_mul((24u64)))))) as u16);
    pyld_ptr = (((((&raw mut (*(pyld)).data)) as *mut u8)) as *mut core::ffi::c_void);
    incremental_offset = (({ let __a: u64 = ((((hdr_entries) as u64)).wrapping_mul((24u64))); let __b: u64 = (((8 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
    reg_idx = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((36 as i32)))) { break '__kf_loop_4; }
            if ((((i) > ((0 as i32)))) && ((!(({ let __a: i32 = i; let __b: i32 = (32 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) != 0)))) {
                { let __old = reg_idx; let __nv = (__old).wrapping_add(1); reg_idx = __nv; __old };
            }
            if ((((reg_idx) < ((2 as i32)))) && (((((*((((&raw mut (*(r#in)).prod_bitmask)) as *mut u32)).wrapping_offset((reg_idx) as isize))) & (ipahal_get_ep_bit(((i) as u32))))) != 0)) {
                let mut hdr: *mut ipahal_stats_tethering_hdr_v5_0_hw = ((pyld_ptr) as *mut ipahal_stats_tethering_hdr_v5_0_hw);
                ipahal_stats_tethering_hdr_v5_0_hw::__bf_set_dst_mask_31_0(((hdr) as *mut ipahal_stats_tethering_hdr_v5_0_hw), (((((((*((((((((&raw mut (*(r#in)).cons_bitmask)) as *mut [u32; 2])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) >> (((16 as i32)) as u32))) | ((((*((((((((&raw mut (*(r#in)).cons_bitmask)) as *mut [u32; 2])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) << (((16 as i32)) as u32))))) as u64));
                ipahal_stats_tethering_hdr_v5_0_hw::__bf_set_dst_mask_63_32(((hdr) as *mut ipahal_stats_tethering_hdr_v5_0_hw), (((((*((((((((&raw mut (*(r#in)).cons_bitmask)) as *mut [u32; 2])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) >> (((16 as i32)) as u32))) as u64));
                ipahal_stats_tethering_hdr_v5_0_hw::__bf_set_dst_mask_95_64(((hdr) as *mut ipahal_stats_tethering_hdr_v5_0_hw), (0 as u64));
                ipahal_stats_tethering_hdr_v5_0_hw::__bf_set_dst_mask_127_96(((hdr) as *mut ipahal_stats_tethering_hdr_v5_0_hw), (0 as u64));
                ipahal_stats_tethering_hdr_v5_0_hw::__bf_set_offset(((hdr) as *mut ipahal_stats_tethering_hdr_v5_0_hw), ((incremental_offset) as u64));
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Pipe: %d\n\0".as_ptr()) as *const u8), ((b"ipahal_generate_init_pyld_tethering_v5_0\0".as_ptr()) as *const u8), (315 as i32), i);
                        }
                    }
                }
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d hdr->dst_mask_31_0=[0x%x], hdr->dst_mask_63_32=[0x%x]\n\0".as_ptr()) as *const u8), ((b"ipahal_generate_init_pyld_tethering_v5_0\0".as_ptr()) as *const u8), (317 as i32), ((ipahal_stats_tethering_hdr_v5_0_hw::__bf_get_dst_mask_31_0(((hdr) as *const ipahal_stats_tethering_hdr_v5_0_hw))) as u32), ((ipahal_stats_tethering_hdr_v5_0_hw::__bf_get_dst_mask_63_32(((hdr) as *const ipahal_stats_tethering_hdr_v5_0_hw))) as u32));
                        }
                    }
                }
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d hdr->dst_mask_95_64=[0x%x], hdr->dst_mask_127_96=[0x%x]\n\0".as_ptr()) as *const u8), ((b"ipahal_generate_init_pyld_tethering_v5_0\0".as_ptr()) as *const u8), (319 as i32), ((ipahal_stats_tethering_hdr_v5_0_hw::__bf_get_dst_mask_95_64(((hdr) as *const ipahal_stats_tethering_hdr_v5_0_hw))) as u32), ((ipahal_stats_tethering_hdr_v5_0_hw::__bf_get_dst_mask_127_96(((hdr) as *const ipahal_stats_tethering_hdr_v5_0_hw))) as u32));
                        }
                    }
                }
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d hdr->offset=0x%x\n\0".as_ptr()) as *const u8), ((b"ipahal_generate_init_pyld_tethering_v5_0\0".as_ptr()) as *const u8), (320 as i32), ((ipahal_stats_tethering_hdr_v5_0_hw::__bf_get_offset(((hdr) as *const ipahal_stats_tethering_hdr_v5_0_hw))) as u32));
                        }
                    }
                }
                { let __old = incremental_offset; let __nv = __old.wrapping_add((({ let __a: u64 = ((((((_count_ones((*((((((((&raw mut (*(r#in)).cons_bitmask)) as *mut [u32; 2])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)))).wrapping_add(_count_ones((*((((((((&raw mut (*(r#in)).cons_bitmask)) as *mut [u32; 2])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)))))) as u64)).wrapping_mul((24u64))); let __b: u64 = (((8 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32)); incremental_offset = __nv; __nv };
                { let __old = pyld_ptr; let __nv = (((__old) as *mut u8).wrapping_offset(((24u64)) as isize) as *mut core::ffi::c_void); pyld_ptr = __nv; __nv };
            }
        }
    }
    return pyld;
}

// source line 333
unsafe extern "C" fn ipahal_generate_init_pyld_tethering_v5_2(mut params: *mut core::ffi::c_void, mut is_atomic_ctx: bool) -> *mut ipahal_stats_init_pyld {
    let mut pyld: *mut ipahal_stats_init_pyld = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_stats_init_pyld);
    let mut r#in: *mut ipahal_stats_init_tethering = ((params) as *mut ipahal_stats_init_tethering);
    let mut hdr_entries: i32 = (0 as i32);
    let mut entries: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut reg_idx: i32 = 0 as i32;
    let mut pyld_ptr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut incremental_offset: u32 = 0 as u32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            { let __old = hdr_entries; let __nv = __old.wrapping_add(_count_ones((*((((&raw mut (*(r#in)).prod_bitmask)) as *mut u32)).wrapping_offset((i) as isize)))); hdr_entries = __nv; __nv };
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d prod entries = %d\n\0".as_ptr()) as *const u8), ((b"ipahal_generate_init_pyld_tethering_v5_2\0".as_ptr()) as *const u8), (348 as i32), hdr_entries);
            }
        }
    }
    reg_idx = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((36 as i32)))) { break '__kf_loop_2; }
            if ((((i) > ((0 as i32)))) && ((!(({ let __a: i32 = i; let __b: i32 = (32 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) != 0)))) {
                { let __old = reg_idx; let __nv = (__old).wrapping_add(1); reg_idx = __nv; __old };
            }
            if ((((reg_idx) < ((2 as i32)))) && (((((*((((&raw mut (*(r#in)).prod_bitmask)) as *mut u32)).wrapping_offset((reg_idx) as isize))) & (ipahal_get_ep_bit(((i) as u32))))) != 0)) {
                let mut has_cons: bool = ((0 as i32)) != 0;
                {
                    j = (0 as i32);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((j) < ((2 as i32)))) { break '__kf_loop_3; }
                        if ((*((((((((&raw mut (*(r#in)).cons_bitmask)) as *mut [u32; 2])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset((j) as isize))) != 0 {
                            has_cons = ((1 as i32)) != 0;
                            { let __old = entries; let __nv = __old.wrapping_add(_count_ones((*((((((((&raw mut (*(r#in)).cons_bitmask)) as *mut [u32; 2])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset((j) as isize)))); entries = __nv; __nv };
                        }
                    }
                }
                if (!(has_cons)) {
                    {
                        { {
}
_printk(((b"\x013ipahal %s:%d no cons bitmask for prod %d\n\0".as_ptr()) as *const u8), ((b"ipahal_generate_init_pyld_tethering_v5_2\0".as_ptr()) as *const u8), (365 as i32), i) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d no cons bitmask for prod %d\n\0".as_ptr()) as *const u8), ((b"ipahal_generate_init_pyld_tethering_v5_2\0".as_ptr()) as *const u8), (365 as i32), i);
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d no cons bitmask for prod %d\n\0".as_ptr()) as *const u8), ((b"ipahal_generate_init_pyld_tethering_v5_2\0".as_ptr()) as *const u8), (365 as i32), i);
                            }
                        }
                    }
                    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_stats_init_pyld);
                }
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d sum all entries = %d\n\0".as_ptr()) as *const u8), ((b"ipahal_generate_init_pyld_tethering_v5_2\0".as_ptr()) as *const u8), (370 as i32), entries);
            }
        }
    }
    pyld = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((((4u64)).wrapping_add(((((hdr_entries) as u64)).wrapping_mul((24u64)))))).wrapping_add(((((entries) as u64)).wrapping_mul((24u64))))), (if (((is_atomic_ctx) as i32)) != 0 { (2080 as u32) } else { (3264 as u32) }), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((((4u64)).wrapping_add(((((hdr_entries) as u64)).wrapping_mul((24u64)))))).wrapping_add(((((entries) as u64)).wrapping_mul((24u64))))), (if (((is_atomic_ctx) as i32)) != 0 { (2080 as u32) } else { (3264 as u32) }), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipahal_stats_init_pyld);
    if (!(!(pyld).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_stats_init_pyld);
    }
    (*(pyld)).len = ((((((((hdr_entries) as u64)).wrapping_mul((24u64)))).wrapping_add(((((entries) as u64)).wrapping_mul((24u64)))))) as u16);
    pyld_ptr = (((((&raw mut (*(pyld)).data)) as *mut u8)) as *mut core::ffi::c_void);
    incremental_offset = (({ let __a: u64 = ((((hdr_entries) as u64)).wrapping_mul((24u64))); let __b: u64 = (((8 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
    reg_idx = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((36 as i32)))) { break '__kf_loop_4; }
            if ((((i) > ((0 as i32)))) && ((!(({ let __a: i32 = i; let __b: i32 = (32 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) != 0)))) {
                { let __old = reg_idx; let __nv = (__old).wrapping_add(1); reg_idx = __nv; __old };
            }
            if ((((reg_idx) < ((2 as i32)))) && (((((*((((&raw mut (*(r#in)).prod_bitmask)) as *mut u32)).wrapping_offset((reg_idx) as isize))) & (ipahal_get_ep_bit(((i) as u32))))) != 0)) {
                let mut hdr: *mut ipahal_stats_tethering_hdr_v5_0_hw = ((pyld_ptr) as *mut ipahal_stats_tethering_hdr_v5_0_hw);
                ipahal_stats_tethering_hdr_v5_0_hw::__bf_set_dst_mask_31_0(((hdr) as *mut ipahal_stats_tethering_hdr_v5_0_hw), (((((((*((((((((&raw mut (*(r#in)).cons_bitmask)) as *mut [u32; 2])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) >> (((11 as i32)) as u32))) | ((((*((((((((&raw mut (*(r#in)).cons_bitmask)) as *mut [u32; 2])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) << (((21 as i32)) as u32))))) as u64));
                ipahal_stats_tethering_hdr_v5_0_hw::__bf_set_dst_mask_63_32(((hdr) as *mut ipahal_stats_tethering_hdr_v5_0_hw), (((((*((((((((&raw mut (*(r#in)).cons_bitmask)) as *mut [u32; 2])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) >> (((11 as i32)) as u32))) as u64));
                ipahal_stats_tethering_hdr_v5_0_hw::__bf_set_dst_mask_95_64(((hdr) as *mut ipahal_stats_tethering_hdr_v5_0_hw), (0 as u64));
                ipahal_stats_tethering_hdr_v5_0_hw::__bf_set_dst_mask_127_96(((hdr) as *mut ipahal_stats_tethering_hdr_v5_0_hw), (0 as u64));
                ipahal_stats_tethering_hdr_v5_0_hw::__bf_set_offset(((hdr) as *mut ipahal_stats_tethering_hdr_v5_0_hw), ((incremental_offset) as u64));
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Pipe: %d\n\0".as_ptr()) as *const u8), ((b"ipahal_generate_init_pyld_tethering_v5_2\0".as_ptr()) as *const u8), (418 as i32), i);
                        }
                    }
                }
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d hdr->dst_mask_31_0=[0x%x], hdr->dst_mask_63_32=[0x%x]\n\0".as_ptr()) as *const u8), ((b"ipahal_generate_init_pyld_tethering_v5_2\0".as_ptr()) as *const u8), (420 as i32), ((ipahal_stats_tethering_hdr_v5_0_hw::__bf_get_dst_mask_31_0(((hdr) as *const ipahal_stats_tethering_hdr_v5_0_hw))) as u32), ((ipahal_stats_tethering_hdr_v5_0_hw::__bf_get_dst_mask_63_32(((hdr) as *const ipahal_stats_tethering_hdr_v5_0_hw))) as u32));
                        }
                    }
                }
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d hdr->dst_mask_95_64=[0x%x], hdr->dst_mask_127_96=[0x%x]\n\0".as_ptr()) as *const u8), ((b"ipahal_generate_init_pyld_tethering_v5_2\0".as_ptr()) as *const u8), (422 as i32), ((ipahal_stats_tethering_hdr_v5_0_hw::__bf_get_dst_mask_95_64(((hdr) as *const ipahal_stats_tethering_hdr_v5_0_hw))) as u32), ((ipahal_stats_tethering_hdr_v5_0_hw::__bf_get_dst_mask_127_96(((hdr) as *const ipahal_stats_tethering_hdr_v5_0_hw))) as u32));
                        }
                    }
                }
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d hdr->offset=0x%x\n\0".as_ptr()) as *const u8), ((b"ipahal_generate_init_pyld_tethering_v5_2\0".as_ptr()) as *const u8), (423 as i32), ((ipahal_stats_tethering_hdr_v5_0_hw::__bf_get_offset(((hdr) as *const ipahal_stats_tethering_hdr_v5_0_hw))) as u32));
                        }
                    }
                }
                { let __old = incremental_offset; let __nv = __old.wrapping_add((({ let __a: u64 = ((((((_count_ones((*((((((((&raw mut (*(r#in)).cons_bitmask)) as *mut [u32; 2])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)))).wrapping_add(_count_ones((*((((((((&raw mut (*(r#in)).cons_bitmask)) as *mut [u32; 2])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)))))) as u64)).wrapping_mul((24u64))); let __b: u64 = (((8 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32)); incremental_offset = __nv; __nv };
                { let __old = pyld_ptr; let __nv = (((__old) as *mut u8).wrapping_offset(((24u64)) as isize) as *mut core::ffi::c_void); pyld_ptr = __nv; __nv };
            }
        }
    }
    return pyld;
}

// source line 436
unsafe extern "C" fn ipahal_get_offset_tethering(mut params: *mut core::ffi::c_void, mut out: *mut ipahal_stats_offset) -> i32 {
    let mut r#in: *mut ipahal_stats_get_offset_tethering = ((params) as *mut ipahal_stats_get_offset_tethering);
    let mut entries: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((32 as u64)))) { break '__kf_loop_1; }
            if ((((*((((&raw mut ((*(r#in)).init).prod_bitmask)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((((1 as i32)) << ((i) as u32))) as u32)))) != 0 {
                if (((*((((((((&raw mut ((*(r#in)).init).cons_bitmask)) as *mut [u32; 2])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) == ((0 as u32))) {
                    {
                        { {
}
_printk(((b"\x013ipahal %s:%d no cons bitmask for prod %d\n\0".as_ptr()) as *const u8), ((b"ipahal_get_offset_tethering\0".as_ptr()) as *const u8), (447 as i32), i) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d no cons bitmask for prod %d\n\0".as_ptr()) as *const u8), ((b"ipahal_get_offset_tethering\0".as_ptr()) as *const u8), (447 as i32), i);
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d no cons bitmask for prod %d\n\0".as_ptr()) as *const u8), ((b"ipahal_get_offset_tethering\0".as_ptr()) as *const u8), (447 as i32), i);
                            }
                        }
                    }
                    return ((1 as i32)).wrapping_neg();
                }
                { let __old = entries; let __nv = __old.wrapping_add(_count_ones((*((((((((&raw mut ((*(r#in)).init).cons_bitmask)) as *mut [u32; 2])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)))); entries = __nv; __nv };
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d sum all entries = %d\n\0".as_ptr()) as *const u8), ((b"ipahal_get_offset_tethering\0".as_ptr()) as *const u8), (453 as i32), entries);
            }
        }
    }
    (*(out)).offset = ((((((_count_ones((*((((&raw mut ((*(r#in)).init).prod_bitmask)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)))) as u64)).wrapping_mul((8u64)))) as u32);
    (*(out)).size = ((((((entries) as u64)).wrapping_mul((24u64)))) as u16);
    return (0 as i32);
}

// source line 463
unsafe extern "C" fn ipahal_get_offset_tethering_v5_0(mut params: *mut core::ffi::c_void, mut out: *mut ipahal_stats_offset) -> i32 {
    let mut r#in: *mut ipahal_stats_get_offset_tethering = ((params) as *mut ipahal_stats_get_offset_tethering);
    let mut entries: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut reg_idx: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((36 as i32)))) { break '__kf_loop_1; }
            reg_idx = ((ipahal_get_ep_reg_idx(((i) as u32))) as i32);
            if ((((*((((&raw mut ((*(r#in)).init).prod_bitmask)) as *mut u32)).wrapping_offset((reg_idx) as isize))) & (ipahal_get_ep_bit(((i) as u32))))) != 0 {
                let mut has_cons: bool = ((0 as i32)) != 0;
                {
                    j = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((j) < ((2 as i32)))) { break '__kf_loop_2; }
                        if ((*((((((((&raw mut ((*(r#in)).init).cons_bitmask)) as *mut [u32; 2])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset((j) as isize))) != 0 {
                            has_cons = ((1 as i32)) != 0;
                            { let __old = entries; let __nv = __old.wrapping_add(_count_ones((*((((((((&raw mut ((*(r#in)).init).cons_bitmask)) as *mut [u32; 2])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset((j) as isize)))); entries = __nv; __nv };
                        }
                    }
                }
                if (!(has_cons)) {
                    {
                        { {
}
_printk(((b"\x013ipahal %s:%d no cons bitmask for prod %d\n\0".as_ptr()) as *const u8), ((b"ipahal_get_offset_tethering_v5_0\0".as_ptr()) as *const u8), (485 as i32), i) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d no cons bitmask for prod %d\n\0".as_ptr()) as *const u8), ((b"ipahal_get_offset_tethering_v5_0\0".as_ptr()) as *const u8), (485 as i32), i);
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d no cons bitmask for prod %d\n\0".as_ptr()) as *const u8), ((b"ipahal_get_offset_tethering_v5_0\0".as_ptr()) as *const u8), (485 as i32), i);
                            }
                        }
                    }
                    return ((1 as i32)).wrapping_neg();
                }
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d sum all entries = %d\n\0".as_ptr()) as *const u8), ((b"ipahal_get_offset_tethering_v5_0\0".as_ptr()) as *const u8), (490 as i32), entries);
            }
        }
    }
    (*(out)).offset = (0 as u32);
    {
        j = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((j) < ((2 as i32)))) { break '__kf_loop_3; }
            { let __lp = ((&raw mut (*(out)).offset)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((((((_count_ones((*((((&raw mut ((*(r#in)).init).prod_bitmask)) as *mut u32)).wrapping_offset((j) as isize)))) as u64)).wrapping_mul((24u64)))) as u32)); *__lp = __nv; __nv };
        }
    }
    (*(out)).size = ((((((entries) as u64)).wrapping_mul((24u64)))) as u16);
    return (0 as i32);
}

// source line 503
unsafe extern "C" fn ipahal_parse_stats_tethering(mut init_params: *mut core::ffi::c_void, mut raw_stats: *mut core::ffi::c_void, mut parsed_stats: *mut core::ffi::c_void) -> i32 {
    let mut init: *mut ipahal_stats_init_tethering = ((init_params) as *mut ipahal_stats_init_tethering);
    let mut raw_hw: *mut ipahal_stats_tethering_hw = ((raw_stats) as *mut ipahal_stats_tethering_hw);
    let mut out: *mut ipahal_stats_tethering_all = ((parsed_stats) as *mut ipahal_stats_tethering_all);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut stat_idx: i32 = (0 as i32);
    memset(((out) as *mut core::ffi::c_void), (0 as i32), (41472u64));
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d \n\0".as_ptr()) as *const u8), ((b"ipahal_parse_stats_tethering\0".as_ptr()) as *const u8), (516 as i32));
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((32 as i32)))) { break '__kf_loop_1; }
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((32 as i32)))) { break '__kf_loop_2; }
                    if ((((((*((((&raw mut (*(init)).prod_bitmask)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((((1 as i32)) << ((i) as u32))) as u32)))) != 0) && (((((*((((((((&raw mut (*(init)).cons_bitmask)) as *mut [u32; 2])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((((1 as i32)) << ((j) as u32))) as u32)))) != 0)) {
                        {
                            (0 as i32);
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d prod %d cons %d\n\0".as_ptr()) as *const u8), ((b"ipahal_parse_stats_tethering\0".as_ptr()) as *const u8), (521 as i32), i, j);
                                }
                            }
                        }
                        {
                            (0 as i32);
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d stat_idx %d\n\0".as_ptr()) as *const u8), ((b"ipahal_parse_stats_tethering\0".as_ptr()) as *const u8), (522 as i32), stat_idx);
                                }
                            }
                        }
                        ((*((((((((&raw mut (*(out)).stats)) as *mut [ipahal_stats_tethering; 36])).wrapping_offset((i) as isize))) as *mut ipahal_stats_tethering)).wrapping_offset((j) as isize))).num_ipv4_bytes = ((*(raw_hw).wrapping_offset((stat_idx) as isize))).num_ipv4_bytes;
                        {
                            (0 as i32);
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d num_ipv4_bytes %lld\n\0".as_ptr()) as *const u8), ((b"ipahal_parse_stats_tethering\0".as_ptr()) as *const u8), (526 as i32), ((*((((((((&raw mut (*(out)).stats)) as *mut [ipahal_stats_tethering; 36])).wrapping_offset((i) as isize))) as *mut ipahal_stats_tethering)).wrapping_offset((j) as isize))).num_ipv4_bytes);
                                }
                            }
                        }
                        ((*((((((((&raw mut (*(out)).stats)) as *mut [ipahal_stats_tethering; 36])).wrapping_offset((i) as isize))) as *mut ipahal_stats_tethering)).wrapping_offset((j) as isize))).num_ipv4_pkts = ipahal_stats_tethering_hw::__bf_get_num_ipv4_pkts(((((raw_hw).wrapping_offset((stat_idx) as isize))) as *const ipahal_stats_tethering_hw));
                        {
                            (0 as i32);
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d num_ipv4_pkts %lld\n\0".as_ptr()) as *const u8), ((b"ipahal_parse_stats_tethering\0".as_ptr()) as *const u8), (530 as i32), ((*((((((((&raw mut (*(out)).stats)) as *mut [ipahal_stats_tethering; 36])).wrapping_offset((i) as isize))) as *mut ipahal_stats_tethering)).wrapping_offset((j) as isize))).num_ipv4_pkts);
                                }
                            }
                        }
                        ((*((((((((&raw mut (*(out)).stats)) as *mut [ipahal_stats_tethering; 36])).wrapping_offset((i) as isize))) as *mut ipahal_stats_tethering)).wrapping_offset((j) as isize))).num_ipv6_pkts = ipahal_stats_tethering_hw::__bf_get_num_ipv6_pkts(((((raw_hw).wrapping_offset((stat_idx) as isize))) as *const ipahal_stats_tethering_hw));
                        {
                            (0 as i32);
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d num_ipv6_pkts %lld\n\0".as_ptr()) as *const u8), ((b"ipahal_parse_stats_tethering\0".as_ptr()) as *const u8), (534 as i32), ((*((((((((&raw mut (*(out)).stats)) as *mut [ipahal_stats_tethering; 36])).wrapping_offset((i) as isize))) as *mut ipahal_stats_tethering)).wrapping_offset((j) as isize))).num_ipv6_pkts);
                                }
                            }
                        }
                        ((*((((((((&raw mut (*(out)).stats)) as *mut [ipahal_stats_tethering; 36])).wrapping_offset((i) as isize))) as *mut ipahal_stats_tethering)).wrapping_offset((j) as isize))).num_ipv6_bytes = ((*(raw_hw).wrapping_offset((stat_idx) as isize))).num_ipv6_bytes;
                        {
                            (0 as i32);
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d num_ipv6_bytes %lld\n\0".as_ptr()) as *const u8), ((b"ipahal_parse_stats_tethering\0".as_ptr()) as *const u8), (538 as i32), ((*((((((((&raw mut (*(out)).stats)) as *mut [ipahal_stats_tethering; 36])).wrapping_offset((i) as isize))) as *mut ipahal_stats_tethering)).wrapping_offset((j) as isize))).num_ipv6_bytes);
                                }
                            }
                        }
                        { let __old = stat_idx; let __nv = (__old).wrapping_add(1); stat_idx = __nv; __old };
                    }
                }
            }
        }
    }
    return (0 as i32);
}

// source line 547
unsafe extern "C" fn ipahal_parse_stats_tethering_v5_0(mut init_params: *mut core::ffi::c_void, mut raw_stats: *mut core::ffi::c_void, mut parsed_stats: *mut core::ffi::c_void) -> i32 {
    let mut init: *mut ipahal_stats_init_tethering = ((init_params) as *mut ipahal_stats_init_tethering);
    let mut raw_hw: *mut ipahal_stats_tethering_hw = ((raw_stats) as *mut ipahal_stats_tethering_hw);
    let mut out: *mut ipahal_stats_tethering_all = ((parsed_stats) as *mut ipahal_stats_tethering_all);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut stat_idx: i32 = (0 as i32);
    let mut prod_idx: i32 = 0 as i32;
    let mut cons_idx: i32 = 0 as i32;
    memset(((out) as *mut core::ffi::c_void), (0 as i32), (41472u64));
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d \n\0".as_ptr()) as *const u8), ((b"ipahal_parse_stats_tethering_v5_0\0".as_ptr()) as *const u8), (561 as i32));
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((36 as i32)))) { break '__kf_loop_1; }
            prod_idx = ((ipahal_get_ep_reg_idx(((i) as u32))) as i32);
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((36 as i32)))) { break '__kf_loop_2; }
                    cons_idx = ((ipahal_get_ep_reg_idx(((j) as u32))) as i32);
                    if ((((((*((((&raw mut (*(init)).prod_bitmask)) as *mut u32)).wrapping_offset((prod_idx) as isize))) & (ipahal_get_ep_bit(((i) as u32))))) != 0) && (((((*((((((((&raw mut (*(init)).cons_bitmask)) as *mut [u32; 2])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset((cons_idx) as isize))) & (ipahal_get_ep_bit(((j) as u32))))) != 0)) {
                        {
                            (0 as i32);
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d prod %d cons %d\n\0".as_ptr()) as *const u8), ((b"ipahal_parse_stats_tethering_v5_0\0".as_ptr()) as *const u8), (570 as i32), i, j);
                                }
                            }
                        }
                        {
                            (0 as i32);
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d stat_idx %d\n\0".as_ptr()) as *const u8), ((b"ipahal_parse_stats_tethering_v5_0\0".as_ptr()) as *const u8), (571 as i32), stat_idx);
                                }
                            }
                        }
                        ((*((((((((&raw mut (*(out)).stats)) as *mut [ipahal_stats_tethering; 36])).wrapping_offset((i) as isize))) as *mut ipahal_stats_tethering)).wrapping_offset((j) as isize))).num_ipv4_bytes = ((*(raw_hw).wrapping_offset((stat_idx) as isize))).num_ipv4_bytes;
                        {
                            (0 as i32);
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d num_ipv4_bytes %lld\n\0".as_ptr()) as *const u8), ((b"ipahal_parse_stats_tethering_v5_0\0".as_ptr()) as *const u8), (575 as i32), ((*((((((((&raw mut (*(out)).stats)) as *mut [ipahal_stats_tethering; 36])).wrapping_offset((i) as isize))) as *mut ipahal_stats_tethering)).wrapping_offset((j) as isize))).num_ipv4_bytes);
                                }
                            }
                        }
                        ((*((((((((&raw mut (*(out)).stats)) as *mut [ipahal_stats_tethering; 36])).wrapping_offset((i) as isize))) as *mut ipahal_stats_tethering)).wrapping_offset((j) as isize))).num_ipv4_pkts = ipahal_stats_tethering_hw::__bf_get_num_ipv4_pkts(((((raw_hw).wrapping_offset((stat_idx) as isize))) as *const ipahal_stats_tethering_hw));
                        {
                            (0 as i32);
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d num_ipv4_pkts %lld\n\0".as_ptr()) as *const u8), ((b"ipahal_parse_stats_tethering_v5_0\0".as_ptr()) as *const u8), (579 as i32), ((*((((((((&raw mut (*(out)).stats)) as *mut [ipahal_stats_tethering; 36])).wrapping_offset((i) as isize))) as *mut ipahal_stats_tethering)).wrapping_offset((j) as isize))).num_ipv4_pkts);
                                }
                            }
                        }
                        ((*((((((((&raw mut (*(out)).stats)) as *mut [ipahal_stats_tethering; 36])).wrapping_offset((i) as isize))) as *mut ipahal_stats_tethering)).wrapping_offset((j) as isize))).num_ipv6_pkts = ipahal_stats_tethering_hw::__bf_get_num_ipv6_pkts(((((raw_hw).wrapping_offset((stat_idx) as isize))) as *const ipahal_stats_tethering_hw));
                        {
                            (0 as i32);
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d num_ipv6_pkts %lld\n\0".as_ptr()) as *const u8), ((b"ipahal_parse_stats_tethering_v5_0\0".as_ptr()) as *const u8), (583 as i32), ((*((((((((&raw mut (*(out)).stats)) as *mut [ipahal_stats_tethering; 36])).wrapping_offset((i) as isize))) as *mut ipahal_stats_tethering)).wrapping_offset((j) as isize))).num_ipv6_pkts);
                                }
                            }
                        }
                        ((*((((((((&raw mut (*(out)).stats)) as *mut [ipahal_stats_tethering; 36])).wrapping_offset((i) as isize))) as *mut ipahal_stats_tethering)).wrapping_offset((j) as isize))).num_ipv6_bytes = ((*(raw_hw).wrapping_offset((stat_idx) as isize))).num_ipv6_bytes;
                        {
                            (0 as i32);
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d num_ipv6_bytes %lld\n\0".as_ptr()) as *const u8), ((b"ipahal_parse_stats_tethering_v5_0\0".as_ptr()) as *const u8), (587 as i32), ((*((((((((&raw mut (*(out)).stats)) as *mut [ipahal_stats_tethering; 36])).wrapping_offset((i) as isize))) as *mut ipahal_stats_tethering)).wrapping_offset((j) as isize))).num_ipv6_bytes);
                                }
                            }
                        }
                        { let __old = stat_idx; let __nv = (__old).wrapping_add(1); stat_idx = __nv; __old };
                    }
                }
            }
        }
    }
    return (0 as i32);
}

// source line 596
unsafe extern "C" fn ipahal_generate_init_pyld_flt_rt_v4_5(mut params: *mut core::ffi::c_void, mut is_atomic_ctx: bool) -> *mut ipahal_stats_init_pyld {
    let mut pyld: *mut ipahal_stats_init_pyld = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_stats_init_pyld);
    let mut num: i64 = ((params) as i64);
    if ((((num) > ((((128 as i32)) as i64)))) || (((num) <= ((0 as i64))))) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d num %ld not valid\n\0".as_ptr()) as *const u8), ((b"ipahal_generate_init_pyld_flt_rt_v4_5\0".as_ptr()) as *const u8), (604 as i32), num) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d num %ld not valid\n\0".as_ptr()) as *const u8), ((b"ipahal_generate_init_pyld_flt_rt_v4_5\0".as_ptr()) as *const u8), (604 as i32), num);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d num %ld not valid\n\0".as_ptr()) as *const u8), ((b"ipahal_generate_init_pyld_flt_rt_v4_5\0".as_ptr()) as *const u8), (604 as i32), num);
                }
            }
        }
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_stats_init_pyld);
    }
    pyld = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((4u64)).wrapping_add(((((num) as u64)).wrapping_mul((16u64))))), (if (((is_atomic_ctx) as i32)) != 0 { (2080 as u32) } else { (3264 as u32) }), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((4u64)).wrapping_add(((((num) as u64)).wrapping_mul((16u64))))), (if (((is_atomic_ctx) as i32)) != 0 { (2080 as u32) } else { (3264 as u32) }), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipahal_stats_init_pyld);
    if (!(!(pyld).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_stats_init_pyld);
    }
    (*(pyld)).len = ((((((num) as u64)).wrapping_mul((16u64)))) as u16);
    return pyld;
}

// source line 618
unsafe extern "C" fn ipahal_get_offset_flt_rt_v4_5(mut params: *mut core::ffi::c_void, mut out: *mut ipahal_stats_offset) -> i32 {
    let mut r#in: *mut ipahal_stats_get_offset_flt_rt_v4_5 = ((params) as *mut ipahal_stats_get_offset_flt_rt_v4_5);
    let mut num: i32 = 0 as i32;
    (*(out)).offset = (((((((((((*(r#in)).start_id) as i32)).wrapping_sub((1 as i32)))) as u64)).wrapping_mul((16u64)))) as u32);
    num = (((((((*(r#in)).end_id) as i32)).wrapping_sub((((*(r#in)).start_id) as i32)))).wrapping_add((1 as i32)));
    (*(out)).size = ((((((num) as u64)).wrapping_mul((16u64)))) as u16);
    return (0 as i32);
}

// source line 633
unsafe extern "C" fn ipahal_parse_stats_flt_rt_v4_5(mut init_params: *mut core::ffi::c_void, mut raw_stats: *mut core::ffi::c_void, mut parsed_stats: *mut core::ffi::c_void) -> i32 {
    let mut raw_hw: *mut ipahal_stats_flt_rt_v4_5_hw = ((raw_stats) as *mut ipahal_stats_flt_rt_v4_5_hw);
    let mut query: *mut ipa_ioc_flt_rt_query = ((parsed_stats) as *mut ipa_ioc_flt_rt_query);
    let mut num: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    num = (((((((*(query)).end_id) as i32)).wrapping_sub((((*(query)).start_id) as i32)))).wrapping_add((1 as i32)));
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d \n\0".as_ptr()) as *const u8), ((b"ipahal_parse_stats_flt_rt_v4_5\0".as_ptr()) as *const u8), (643 as i32));
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (num))) { break '__kf_loop_1; }
            ((*((((*(query)).stats) as *mut ipa_flt_rt_stats)).wrapping_offset((i) as isize))).num_bytes = ((*(raw_hw).wrapping_offset((i) as isize))).num_bytes;
            ((*((((*(query)).stats) as *mut ipa_flt_rt_stats)).wrapping_offset((i) as isize))).num_pkts_hash = ((ipahal_stats_flt_rt_v4_5_hw::__bf_get_num_packets_hash(((((raw_hw).wrapping_offset((i) as isize))) as *const ipahal_stats_flt_rt_v4_5_hw))) as u32);
            ((*((((*(query)).stats) as *mut ipa_flt_rt_stats)).wrapping_offset((i) as isize))).num_pkts = ((ipahal_stats_flt_rt_v4_5_hw::__bf_get_num_packets(((((raw_hw).wrapping_offset((i) as isize))) as *const ipahal_stats_flt_rt_v4_5_hw))) as u32);
        }
    }
    return (0 as i32);
}

// source line 660
unsafe extern "C" fn ipahal_generate_init_pyld_flt_rt(mut params: *mut core::ffi::c_void, mut is_atomic_ctx: bool) -> *mut ipahal_stats_init_pyld {
    let mut pyld: *mut ipahal_stats_init_pyld = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_stats_init_pyld);
    let mut r#in: *mut ipahal_stats_init_flt_rt = ((params) as *mut ipahal_stats_init_flt_rt);
    let mut hdr_entries: i32 = 0 as i32;
    let mut num_rules: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut start_entry: i32 = 0 as i32;
    let mut pyld_ptr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut incremental_offset: u32 = 0 as u32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((32 as i32)))) { break '__kf_loop_1; }
            { let __old = num_rules; let __nv = __old.wrapping_add(_count_ones((*((((&raw mut (*(r#in)).rule_id_bitmask)) as *mut u32)).wrapping_offset((i) as isize)))); num_rules = __nv; __nv };
        }
    }
    if ((num_rules) == ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d no rule ids provided\n\0".as_ptr()) as *const u8), ((b"ipahal_generate_init_pyld_flt_rt\0".as_ptr()) as *const u8), (676 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d no rule ids provided\n\0".as_ptr()) as *const u8), ((b"ipahal_generate_init_pyld_flt_rt\0".as_ptr()) as *const u8), (676 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d no rule ids provided\n\0".as_ptr()) as *const u8), ((b"ipahal_generate_init_pyld_flt_rt\0".as_ptr()) as *const u8), (676 as i32));
                }
            }
        }
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_stats_init_pyld);
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d num_rules = %d\n\0".as_ptr()) as *const u8), ((b"ipahal_generate_init_pyld_flt_rt\0".as_ptr()) as *const u8), (679 as i32), num_rules);
            }
        }
    }
    hdr_entries = (32 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((32 as i32)))) { break '__kf_loop_2; }
            if (((*((((&raw mut (*(r#in)).rule_id_bitmask)) as *mut u32)).wrapping_offset((i) as isize))) != ((0 as u32))) {
                break '__kf_loop_2;
            }
            { let __old = hdr_entries; let __nv = (__old).wrapping_sub(1); hdr_entries = __nv; __old };
        }
    }
    start_entry = i;
    {
        i = (31 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
            if !(((i) >= (start_entry))) { break '__kf_loop_3; }
            if (((*((((&raw mut (*(r#in)).rule_id_bitmask)) as *mut u32)).wrapping_offset((i) as isize))) != ((0 as u32))) {
                break '__kf_loop_3;
            }
            { let __old = hdr_entries; let __nv = (__old).wrapping_sub(1); hdr_entries = __nv; __old };
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d hdr_entries = %d\n\0".as_ptr()) as *const u8), ((b"ipahal_generate_init_pyld_flt_rt\0".as_ptr()) as *const u8), (694 as i32), hdr_entries);
            }
        }
    }
    pyld = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((((4u64)).wrapping_add(((((hdr_entries) as u64)).wrapping_mul((8u64)))))).wrapping_add(((((num_rules) as u64)).wrapping_mul((8u64))))), (if (((is_atomic_ctx) as i32)) != 0 { (2080 as u32) } else { (3264 as u32) }), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((((4u64)).wrapping_add(((((hdr_entries) as u64)).wrapping_mul((8u64)))))).wrapping_add(((((num_rules) as u64)).wrapping_mul((8u64))))), (if (((is_atomic_ctx) as i32)) != 0 { (2080 as u32) } else { (3264 as u32) }), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipahal_stats_init_pyld);
    if (!(!(pyld).is_null())) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d no mem\n\0".as_ptr()) as *const u8), ((b"ipahal_generate_init_pyld_flt_rt\0".as_ptr()) as *const u8), (701 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d no mem\n\0".as_ptr()) as *const u8), ((b"ipahal_generate_init_pyld_flt_rt\0".as_ptr()) as *const u8), (701 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d no mem\n\0".as_ptr()) as *const u8), ((b"ipahal_generate_init_pyld_flt_rt\0".as_ptr()) as *const u8), (701 as i32));
                }
            }
        }
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_stats_init_pyld);
    }
    (*(pyld)).len = ((((((((hdr_entries) as u64)).wrapping_mul((8u64)))).wrapping_add(((((num_rules) as u64)).wrapping_mul((8u64)))))) as u16);
    pyld_ptr = (((((&raw mut (*(pyld)).data)) as *mut u8)) as *mut core::ffi::c_void);
    incremental_offset = (({ let __a: u64 = ((((hdr_entries) as u64)).wrapping_mul((8u64))); let __b: u64 = (((8 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
    {
        i = start_entry;
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (hdr_entries))) { break '__kf_loop_4; }
            let mut hdr: *mut ipahal_stats_flt_rt_hdr_hw = ((pyld_ptr) as *mut ipahal_stats_flt_rt_hdr_hw);
            ipahal_stats_flt_rt_hdr_hw::__bf_set_en_mask(((hdr) as *mut ipahal_stats_flt_rt_hdr_hw), (((*((((&raw mut (*(r#in)).rule_id_bitmask)) as *mut u32)).wrapping_offset((i) as isize))) as u64));
            ipahal_stats_flt_rt_hdr_hw::__bf_set_cnt_offset(((hdr) as *mut ipahal_stats_flt_rt_hdr_hw), ((incremental_offset) as u64));
            { let __old = incremental_offset; let __nv = __old.wrapping_add((({ let __a: u64 = ((((_count_ones((*((((&raw mut (*(r#in)).rule_id_bitmask)) as *mut u32)).wrapping_offset((i) as isize)))) as u64)).wrapping_mul((8u64))); let __b: u64 = (((8 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32)); incremental_offset = __nv; __nv };
            { let __old = pyld_ptr; let __nv = (((__old) as *mut u8).wrapping_offset(((8u64)) as isize) as *mut core::ffi::c_void); pyld_ptr = __nv; __nv };
        }
    }
    return pyld;
}

// source line 726
unsafe extern "C" fn ipahal_get_offset_flt_rt(mut params: *mut core::ffi::c_void, mut out: *mut ipahal_stats_offset) -> i32 {
    let mut r#in: *mut ipahal_stats_get_offset_flt_rt = ((params) as *mut ipahal_stats_get_offset_flt_rt);
    let mut i: i32 = 0 as i32;
    let mut hdr_entries: i32 = 0 as i32;
    let mut skip_rules: i32 = (0 as i32);
    let mut start_entry: i32 = 0 as i32;
    let mut rule_bit: i32 = (({ let __a: u32 = (*(r#in)).rule_id; let __b: u32 = (((32 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as i32);
    let mut rule_idx: i32 = (({ let __a: u32 = (*(r#in)).rule_id; let __b: u32 = (((32 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
    if ((rule_idx) >= ((32 as i32))) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d invalid rule_id %d\n\0".as_ptr()) as *const u8), ((b"ipahal_get_offset_flt_rt\0".as_ptr()) as *const u8), (739 as i32), (*(r#in)).rule_id) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d invalid rule_id %d\n\0".as_ptr()) as *const u8), ((b"ipahal_get_offset_flt_rt\0".as_ptr()) as *const u8), (739 as i32), (*(r#in)).rule_id);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d invalid rule_id %d\n\0".as_ptr()) as *const u8), ((b"ipahal_get_offset_flt_rt\0".as_ptr()) as *const u8), (739 as i32), (*(r#in)).rule_id);
                }
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    hdr_entries = (32 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((32 as i32)))) { break '__kf_loop_1; }
            if (((*((((&raw mut ((*(r#in)).init).rule_id_bitmask)) as *mut u32)).wrapping_offset((i) as isize))) != ((0 as u32))) {
                break '__kf_loop_1;
            }
            { let __old = hdr_entries; let __nv = (__old).wrapping_sub(1); hdr_entries = __nv; __old };
        }
    }
    if ((hdr_entries) == ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d no rule ids provided\n\0".as_ptr()) as *const u8), ((b"ipahal_get_offset_flt_rt\0".as_ptr()) as *const u8), (751 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d no rule ids provided\n\0".as_ptr()) as *const u8), ((b"ipahal_get_offset_flt_rt\0".as_ptr()) as *const u8), (751 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d no rule ids provided\n\0".as_ptr()) as *const u8), ((b"ipahal_get_offset_flt_rt\0".as_ptr()) as *const u8), (751 as i32));
                }
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    start_entry = i;
    {
        i = (31 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
            if !(((i) >= ((0 as i32)))) { break '__kf_loop_2; }
            if (((*((((&raw mut ((*(r#in)).init).rule_id_bitmask)) as *mut u32)).wrapping_offset((i) as isize))) != ((0 as u32))) {
                break '__kf_loop_2;
            }
            { let __old = hdr_entries; let __nv = (__old).wrapping_sub(1); hdr_entries = __nv; __old };
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d hdr_entries = %d\n\0".as_ptr()) as *const u8), ((b"ipahal_get_offset_flt_rt\0".as_ptr()) as *const u8), (761 as i32), hdr_entries);
            }
        }
    }
    (*(out)).offset = ((((((hdr_entries) as u64)).wrapping_mul((8u64)))) as u32);
    {
        i = start_entry;
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (rule_idx))) { break '__kf_loop_3; }
            { let __old = skip_rules; let __nv = __old.wrapping_add(_count_ones((*((((&raw mut ((*(r#in)).init).rule_id_bitmask)) as *mut u32)).wrapping_offset((i) as isize)))); skip_rules = __nv; __nv };
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (rule_bit))) { break '__kf_loop_4; }
            if ((((*((((&raw mut ((*(r#in)).init).rule_id_bitmask)) as *mut u32)).wrapping_offset((rule_idx) as isize))) & ((((((1 as i32)) << ((i) as u32))) as u32)))) != 0 {
                { let __old = skip_rules; let __nv = (__old).wrapping_add(1); skip_rules = __nv; __old };
            }
        }
    }
    { let __lp = ((&raw mut (*(out)).offset)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((((((skip_rules) as u64)).wrapping_mul((8u64)))) as u32)); *__lp = __nv; __nv };
    (*(out)).size = (((8u64)) as u16);
    return (0 as i32);
}

// source line 780
unsafe extern "C" fn ipahal_parse_stats_flt_rt(mut init_params: *mut core::ffi::c_void, mut raw_stats: *mut core::ffi::c_void, mut parsed_stats: *mut core::ffi::c_void) -> i32 {
    let mut raw_hw: *mut ipahal_stats_flt_rt_hw = ((raw_stats) as *mut ipahal_stats_flt_rt_hw);
    let mut out: *mut ipahal_stats_flt_rt = ((parsed_stats) as *mut ipahal_stats_flt_rt);
    memset(((out) as *mut core::ffi::c_void), (0 as i32), (8u64));
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d \n\0".as_ptr()) as *const u8), ((b"ipahal_parse_stats_flt_rt\0".as_ptr()) as *const u8), (789 as i32));
            }
        }
    }
    (*(out)).num_packets = ((ipahal_stats_flt_rt_hw::__bf_get_num_packets(((raw_hw) as *const ipahal_stats_flt_rt_hw))) as u32);
    (*(out)).num_packets_hash = ((ipahal_stats_flt_rt_hw::__bf_get_num_packets_hash(((raw_hw) as *const ipahal_stats_flt_rt_hw))) as u32);
    return (0 as i32);
}

// source line 796
unsafe extern "C" fn ipahal_generate_init_pyld_drop(mut params: *mut core::ffi::c_void, mut is_atomic_ctx: bool) -> *mut ipahal_stats_init_pyld {
    let mut pyld: *mut ipahal_stats_init_pyld = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_stats_init_pyld);
    let mut r#in: *mut ipahal_stats_init_drop = ((params) as *mut ipahal_stats_init_drop);
    let mut entries: i32 = _count_ones((*((((&raw mut (*(r#in)).enabled_bitmask)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d entries = %d\n\0".as_ptr()) as *const u8), ((b"ipahal_generate_init_pyld_drop\0".as_ptr()) as *const u8), (804 as i32), entries);
            }
        }
    }
    pyld = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((4u64)).wrapping_add(((((entries) as u64)).wrapping_mul((8u64))))), (if (((is_atomic_ctx) as i32)) != 0 { (2080 as u32) } else { (3264 as u32) }), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((4u64)).wrapping_add(((((entries) as u64)).wrapping_mul((8u64))))), (if (((is_atomic_ctx) as i32)) != 0 { (2080 as u32) } else { (3264 as u32) }), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipahal_stats_init_pyld);
    if (!(!(pyld).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_stats_init_pyld);
    }
    (*(pyld)).len = ((((((entries) as u64)).wrapping_mul((8u64)))) as u16);
    return pyld;
}

// source line 815
unsafe extern "C" fn ipahal_generate_init_pyld_drop_v5_0(mut params: *mut core::ffi::c_void, mut is_atomic_ctx: bool) -> *mut ipahal_stats_init_pyld {
    let mut pyld: *mut ipahal_stats_init_pyld = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_stats_init_pyld);
    let mut r#in: *mut ipahal_stats_init_drop = ((params) as *mut ipahal_stats_init_drop);
    let mut entries: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            { let __old = entries; let __nv = __old.wrapping_add(_count_ones((*((((&raw mut (*(r#in)).enabled_bitmask)) as *mut u32)).wrapping_offset((i) as isize)))); entries = __nv; __nv };
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d entries = %d\n\0".as_ptr()) as *const u8), ((b"ipahal_generate_init_pyld_drop_v5_0\0".as_ptr()) as *const u8), (826 as i32), entries);
            }
        }
    }
    pyld = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((4u64)).wrapping_add(((((entries) as u64)).wrapping_mul((8u64))))), (if (((is_atomic_ctx) as i32)) != 0 { (2080 as u32) } else { (3264 as u32) }), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((4u64)).wrapping_add(((((entries) as u64)).wrapping_mul((8u64))))), (if (((is_atomic_ctx) as i32)) != 0 { (2080 as u32) } else { (3264 as u32) }), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipahal_stats_init_pyld);
    if (!(!(pyld).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_stats_init_pyld);
    }
    (*(pyld)).len = ((((((entries) as u64)).wrapping_mul((8u64)))) as u16);
    return pyld;
}

// source line 837
unsafe extern "C" fn ipahal_get_offset_drop(mut params: *mut core::ffi::c_void, mut out: *mut ipahal_stats_offset) -> i32 {
    let mut r#in: *mut ipahal_stats_get_offset_drop = ((params) as *mut ipahal_stats_get_offset_drop);
    let mut entries: i32 = _count_ones((*((((&raw mut ((*(r#in)).init).enabled_bitmask)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d \n\0".as_ptr()) as *const u8), ((b"ipahal_get_offset_drop\0".as_ptr()) as *const u8), (844 as i32));
            }
        }
    }
    (*(out)).offset = (0 as u32);
    (*(out)).size = ((((((entries) as u64)).wrapping_mul((8u64)))) as u16);
    return (0 as i32);
}

// source line 851
unsafe extern "C" fn ipahal_get_offset_drop_v5_0(mut params: *mut core::ffi::c_void, mut out: *mut ipahal_stats_offset) -> i32 {
    let mut r#in: *mut ipahal_stats_get_offset_drop = ((params) as *mut ipahal_stats_get_offset_drop);
    let mut entries: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            { let __old = entries; let __nv = __old.wrapping_add(_count_ones((*((((&raw mut ((*(r#in)).init).enabled_bitmask)) as *mut u32)).wrapping_offset((i) as isize)))); entries = __nv; __nv };
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d entries %d\n\0".as_ptr()) as *const u8), ((b"ipahal_get_offset_drop_v5_0\0".as_ptr()) as *const u8), (861 as i32), entries);
            }
        }
    }
    (*(out)).offset = (0 as u32);
    (*(out)).size = ((((((entries) as u64)).wrapping_mul((8u64)))) as u16);
    return (0 as i32);
}

// source line 869
unsafe extern "C" fn ipahal_parse_stats_drop(mut init_params: *mut core::ffi::c_void, mut raw_stats: *mut core::ffi::c_void, mut parsed_stats: *mut core::ffi::c_void) -> i32 {
    let mut init: *mut ipahal_stats_init_drop = ((init_params) as *mut ipahal_stats_init_drop);
    let mut raw_hw: *mut ipahal_stats_drop_hw = ((raw_stats) as *mut ipahal_stats_drop_hw);
    let mut out: *mut ipahal_stats_drop_all = ((parsed_stats) as *mut ipahal_stats_drop_all);
    let mut stat_idx: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    memset(((out) as *mut core::ffi::c_void), (0 as i32), (288u64));
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d \n\0".as_ptr()) as *const u8), ((b"ipahal_parse_stats_drop\0".as_ptr()) as *const u8), (882 as i32));
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((32 as i32)))) { break '__kf_loop_1; }
            if ((((*((((&raw mut (*(init)).enabled_bitmask)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((((1 as i32)) << ((i) as u32))) as u32)))) != 0 {
                ((*((((&raw mut (*(out)).stats)) as *mut ipahal_stats_drop)).wrapping_offset((i) as isize))).drop_byte_cnt = ((ipahal_stats_drop_hw::__bf_get_drop_byte_cnt(((((raw_hw).wrapping_offset((stat_idx) as isize))) as *const ipahal_stats_drop_hw))) as u32);
                ((*((((&raw mut (*(out)).stats)) as *mut ipahal_stats_drop)).wrapping_offset((i) as isize))).drop_packet_cnt = ((ipahal_stats_drop_hw::__bf_get_drop_packet_cnt(((((raw_hw).wrapping_offset((stat_idx) as isize))) as *const ipahal_stats_drop_hw))) as u32);
                { let __old = stat_idx; let __nv = (__old).wrapping_add(1); stat_idx = __nv; __old };
            }
        }
    }
    return (0 as i32);
}

// source line 896
unsafe extern "C" fn ipahal_parse_stats_drop_v5_0(mut init_params: *mut core::ffi::c_void, mut raw_stats: *mut core::ffi::c_void, mut parsed_stats: *mut core::ffi::c_void) -> i32 {
    let mut init: *mut ipahal_stats_init_drop = ((init_params) as *mut ipahal_stats_init_drop);
    let mut raw_hw: *mut ipahal_stats_drop_hw = ((raw_stats) as *mut ipahal_stats_drop_hw);
    let mut out: *mut ipahal_stats_drop_all = ((parsed_stats) as *mut ipahal_stats_drop_all);
    let mut stat_idx: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut reg_idx: i32 = 0 as i32;
    memset(((out) as *mut core::ffi::c_void), (0 as i32), (288u64));
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d \n\0".as_ptr()) as *const u8), ((b"ipahal_parse_stats_drop_v5_0\0".as_ptr()) as *const u8), (909 as i32));
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((36 as i32)))) { break '__kf_loop_1; }
            reg_idx = ((ipahal_get_ep_reg_idx(((i) as u32))) as i32);
            if ((((*((((&raw mut (*(init)).enabled_bitmask)) as *mut u32)).wrapping_offset((reg_idx) as isize))) & (ipahal_get_ep_bit(((i) as u32))))) != 0 {
                ((*((((&raw mut (*(out)).stats)) as *mut ipahal_stats_drop)).wrapping_offset((i) as isize))).drop_byte_cnt = ((ipahal_stats_drop_hw::__bf_get_drop_byte_cnt(((((raw_hw).wrapping_offset((stat_idx) as isize))) as *const ipahal_stats_drop_hw))) as u32);
                ((*((((&raw mut (*(out)).stats)) as *mut ipahal_stats_drop)).wrapping_offset((i) as isize))).drop_packet_cnt = ((ipahal_stats_drop_hw::__bf_get_drop_packet_cnt(((((raw_hw).wrapping_offset((stat_idx) as isize))) as *const ipahal_stats_drop_hw))) as u32);
                { let __old = stat_idx; let __nv = (__old).wrapping_add(1); stat_idx = __nv; __old };
            }
        }
    }
    return (0 as i32);
}

// source line 1002
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipahal_hw_stats_init(mut ipa_hw_type: u32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut zero_obj: ipahal_hw_stats_obj = core::mem::zeroed::<ipahal_hw_stats_obj>();
    let mut hw_stat_ptr: *mut ipahal_hw_stats_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_hw_stats_obj);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Entry - HW_TYPE=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_hw_stats_init\0".as_ptr()) as *const u8), (1009 as i32), ipa_hw_type);
            }
        }
    }
    if ((((ipa_hw_type) < ((0 as u32)))) || (((ipa_hw_type) >= ((((26 as i32)) as u32))))) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d invalid IPA HW type (%d)\n\0".as_ptr()) as *const u8), ((b"ipahal_hw_stats_init\0".as_ptr()) as *const u8), (1012 as i32), ipa_hw_type) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d invalid IPA HW type (%d)\n\0".as_ptr()) as *const u8), ((b"ipahal_hw_stats_init\0".as_ptr()) as *const u8), (1012 as i32), ipa_hw_type);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d invalid IPA HW type (%d)\n\0".as_ptr()) as *const u8), ((b"ipahal_hw_stats_init\0".as_ptr()) as *const u8), (1012 as i32), ipa_hw_type);
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    memset((((((&raw mut (zero_obj))) as *mut ipahal_hw_stats_obj)) as *mut core::ffi::c_void), (0 as i32), (24u64));
    {
        i = (14 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (ipa_hw_type))) { break '__kf_loop_1; }
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((4 as i32)))) { break '__kf_loop_2; }
                    if (!((memcmp((((((((((((((&raw mut (ipahal_hw_stats_objs))) as *mut [ipahal_hw_stats_obj; 4])).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize))) as *mut ipahal_hw_stats_obj)).wrapping_offset((j) as isize))) as *mut ipahal_hw_stats_obj)) as *const core::ffi::c_void), (((((&raw mut (zero_obj))) as *mut ipahal_hw_stats_obj)) as *const core::ffi::c_void), (24u64))) != 0)) {
                        memcpy((((((((((((((&raw mut (ipahal_hw_stats_objs))) as *mut [ipahal_hw_stats_obj; 4])).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize))) as *mut ipahal_hw_stats_obj)).wrapping_offset((j) as isize))) as *mut ipahal_hw_stats_obj)) as *mut core::ffi::c_void), (((((((((((((&raw mut (ipahal_hw_stats_objs))) as *mut [ipahal_hw_stats_obj; 4])).wrapping_offset((i) as isize))) as *mut ipahal_hw_stats_obj)).wrapping_offset((j) as isize))) as *mut ipahal_hw_stats_obj)) as *const core::ffi::c_void), (24u64));
                    } else {
                        hw_stat_ptr = (((((((((((&raw mut (ipahal_hw_stats_objs))) as *mut [ipahal_hw_stats_obj; 4])).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize))) as *mut ipahal_hw_stats_obj)).wrapping_offset((j) as isize))) as *mut ipahal_hw_stats_obj);
                        if (!(((*(hw_stat_ptr)).get_offset).is_some())) {
                            {
                                { {
}
_printk(((b"\x013ipahal %s:%d stat=%d get_offset null ver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_hw_stats_init\0".as_ptr()) as *const u8), (1033 as i32), j, ((i).wrapping_add((1 as i32)))) };
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d stat=%d get_offset null ver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_hw_stats_init\0".as_ptr()) as *const u8), (1033 as i32), j, ((i).wrapping_add((1 as i32))));
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d stat=%d get_offset null ver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_hw_stats_init\0".as_ptr()) as *const u8), (1033 as i32), j, ((i).wrapping_add((1 as i32))));
                                    }
                                }
                            }
                            { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipahal_hw_stats_187();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
                        }
                        if (!(((*(hw_stat_ptr)).parse_stats).is_some())) {
                            {
                                { {
}
_printk(((b"\x013ipahal %s:%d stat=%d parse_stats null ver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_hw_stats_init\0".as_ptr()) as *const u8), (1039 as i32), j, ((i).wrapping_add((1 as i32)))) };
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d stat=%d parse_stats null ver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_hw_stats_init\0".as_ptr()) as *const u8), (1039 as i32), j, ((i).wrapping_add((1 as i32))));
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d stat=%d parse_stats null ver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_hw_stats_init\0".as_ptr()) as *const u8), (1039 as i32), j, ((i).wrapping_add((1 as i32))));
                                    }
                                }
                            }
                            { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipahal_hw_stats_188();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
                        }
                    }
                }
            }
        }
    }
    return (0 as i32);
}

// source line 1049
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipahal_stats_get_offset(mut r#type: u32, mut params: *mut core::ffi::c_void, mut out: *mut ipahal_stats_offset) -> i32 {
    if ((((r#type) < ((0 as u32)))) || (((r#type) >= ((((4 as i32)) as u32))))) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d Invalid type stat=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_stats_get_offset\0".as_ptr()) as *const u8), (1053 as i32), r#type) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Invalid type stat=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_stats_get_offset\0".as_ptr()) as *const u8), (1053 as i32), r#type);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Invalid type stat=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_stats_get_offset\0".as_ptr()) as *const u8), (1053 as i32), r#type);
                }
            }
        }
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipahal_hw_stats_189();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        return ((14 as i32)).wrapping_neg();
    }
    if (((!(!(params).is_null()))) || ((!(!(out).is_null())))) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d Null arg\n\0".as_ptr()) as *const u8), ((b"ipahal_stats_get_offset\0".as_ptr()) as *const u8), (1059 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Null arg\n\0".as_ptr()) as *const u8), ((b"ipahal_stats_get_offset\0".as_ptr()) as *const u8), (1059 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Null arg\n\0".as_ptr()) as *const u8), ((b"ipahal_stats_get_offset\0".as_ptr()) as *const u8), (1059 as i32));
                }
            }
        }
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipahal_hw_stats_190();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        return ((14 as i32)).wrapping_neg();
    }
    return ((((*((((((((&raw mut (ipahal_hw_stats_objs))) as *mut [ipahal_hw_stats_obj; 4])).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))) as *mut ipahal_hw_stats_obj)).wrapping_offset((r#type) as isize))).get_offset).unwrap_unchecked())(params, out);
}

// source line 1068
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipahal_stats_generate_init_pyld(mut r#type: u32, mut params: *mut core::ffi::c_void, mut is_atomic_ctx: bool) -> *mut ipahal_stats_init_pyld {
    let mut hw_obj_ptr: *mut ipahal_hw_stats_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_hw_stats_obj);
    if ((((r#type) < ((0 as u32)))) || (((r#type) >= ((((4 as i32)) as u32))))) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d Invalid type stat=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_stats_generate_init_pyld\0".as_ptr()) as *const u8), (1074 as i32), r#type) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Invalid type stat=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_stats_generate_init_pyld\0".as_ptr()) as *const u8), (1074 as i32), r#type);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Invalid type stat=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_stats_generate_init_pyld\0".as_ptr()) as *const u8), (1074 as i32), r#type);
                }
            }
        }
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipahal_hw_stats_191();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_stats_init_pyld);
    }
    hw_obj_ptr = (((((((((((&raw mut (ipahal_hw_stats_objs))) as *mut [ipahal_hw_stats_obj; 4])).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))) as *mut ipahal_hw_stats_obj)).wrapping_offset((r#type) as isize))) as *mut ipahal_hw_stats_obj);
    return (((*(hw_obj_ptr)).generate_init_pyld).unwrap_unchecked())(params, is_atomic_ctx);
}

// source line 1083
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipahal_parse_stats(mut r#type: u32, mut init_params: *mut core::ffi::c_void, mut raw_stats: *mut core::ffi::c_void, mut parsed_stats: *mut core::ffi::c_void) -> i32 {
    if ({ let mut __ret_warn_on: i32 = (((!((!(((((r#type) < ((0 as u32)))) || (((r#type) >= ((((4 as i32)) as u32)))))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"Invalid type stat = %d\n\0".as_ptr()) as *const u8), r#type);
    __kabi_asm_ipam_ipahal_hw_stats_192();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return ((14 as i32)).wrapping_neg();
    }
    if ({ let mut __ret_warn_on: i32 = (((!((!((((!(!(raw_stats).is_null()))) || ((!(!(parsed_stats).is_null()))))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"Null arg\n\0".as_ptr()) as *const u8));
    __kabi_asm_ipam_ipahal_hw_stats_193();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return ((14 as i32)).wrapping_neg();
    }
    return ((((*((((((((&raw mut (ipahal_hw_stats_objs))) as *mut [ipahal_hw_stats_obj; 4])).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))) as *mut ipahal_hw_stats_obj)).wrapping_offset((r#type) as isize))).parse_stats).unwrap_unchecked())(init_params, raw_stats, parsed_stats);
}

// source line 1097
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipahal_set_flt_rt_sw_stats(mut raw_stats: *mut core::ffi::c_void, mut sw_stats: ipa_flt_rt_stats) {
    let mut raw_hw: *mut ipahal_stats_flt_rt_v4_5_hw = ((raw_stats) as *mut ipahal_stats_flt_rt_v4_5_hw);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d \n\0".as_ptr()) as *const u8), ((b"ipahal_set_flt_rt_sw_stats\0".as_ptr()) as *const u8), (1103 as i32));
            }
        }
    }
    (*(raw_hw)).num_bytes = (sw_stats).num_bytes;
    ipahal_stats_flt_rt_v4_5_hw::__bf_set_num_packets_hash(((raw_hw) as *mut ipahal_stats_flt_rt_v4_5_hw), (((sw_stats).num_pkts_hash) as u64));
    ipahal_stats_flt_rt_v4_5_hw::__bf_set_num_packets(((raw_hw) as *mut ipahal_stats_flt_rt_v4_5_hw), (((sw_stats).num_pkts) as u64));
}

