// ===========================================================================
// LAYER 1: Module Core Logic — qmp_aggregator
// Source: qcom/opensource/audio-kernel/asoc/codecs/qmp1000/qmp-aggregator.c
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
    pub static mut num_chs: [i32; 8] = [0 as i32; 8];
    pub static mut channel_links_list: list_head = unsafe { { let mut __init: list_head = core::mem::zeroed();
__init.next = (((&raw mut (channel_links_list))) as *mut list_head);
__init.prev = (((&raw mut (channel_links_list))) as *mut list_head);
__init } };
    pub static mut agg_lock: mutex = unsafe { { let mut __init: mutex = core::mem::zeroed();
__init.owner.counter = (0 as i64);
__init.wait_lock.raw_lock.val.counter = (0 as i32);
__init.first_waiter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mutex_waiter);
__init } };
    pub static mut aggregator_: [stream_agg_instance; 8] = [unsafe { core::mem::zeroed() }; 8];
}
use __globals::num_chs;
use __globals::channel_links_list;
use __globals::agg_lock;
use __globals::aggregator_;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_update_ch_per_substream: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad update_ch_per_substream ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_stream_agg_add_channel: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad stream_agg_add_channel ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_stream_agg_prepare_channel: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad stream_agg_prepare_channel ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_stream_agg_remove_channel: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad stream_agg_remove_channel ; .previous");

// source line 58
unsafe extern "C" fn retrieve_agg_stream_instance_index(mut substream: *mut core::ffi::c_void) -> i32 {
    let mut i: i32 = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((i) < ((8 as i32)))) { break '__kf_loop_1; }
            if ((((*((((&raw mut (aggregator_))) as *mut stream_agg_instance)).wrapping_offset((i) as isize))).private_data) == (substream)) {
                return i;
            }
        }
    }
    return ((22 as i32)).wrapping_neg();
}

// source line 70
unsafe extern "C" fn get_matching_stream_index_or_first_available(mut substream: *mut core::ffi::c_void) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut first_available: i32 = ((1 as i32)).wrapping_neg();
    let mut sidx: i32 = 0 as i32;
    let mut found: bool = ((0 as i32)) != 0;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((i) < ((8 as i32)))) { break '__kf_loop_1; }
            if ((((((*((((&raw mut (aggregator_))) as *mut stream_agg_instance)).wrapping_offset((i) as isize))).private_data) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)))) && (((first_available) == (((1 as i32)).wrapping_neg())))) {
                first_available = i;
            }
            if ((((*((((&raw mut (aggregator_))) as *mut stream_agg_instance)).wrapping_offset((i) as isize))).private_data) == (substream)) {
                found = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    if (!(found)) {
        sidx = first_available;
    } else {
        sidx = i;
    }
    if ((((sidx) < ((0 as i32)))) || (((sidx) >= ((8 as i32))))) {
        return ((22 as i32)).wrapping_neg();
    }
    if (!(found)) {
        memset((((((((((&raw mut (aggregator_))) as *mut stream_agg_instance)).wrapping_offset((sidx) as isize))) as *mut stream_agg_instance)) as *mut core::ffi::c_void), (0 as i32), (536u64));
    }
    return sidx;
}

// source line 100
unsafe extern "C" fn get_master_port_info(mut mport_type: u8, mut m_dp: *mut u8, mut m_dp_ch: *mut u8) {
    if ((((((mport_type) as i32)) >= ((46 as i32)))) && (((((mport_type) as i32)) <= ((49 as i32))))) {
        (*(m_dp)) = (((2 as i32)) as u8);
        (*(m_dp_ch)) = ((((((mport_type) as i32)).wrapping_sub((46 as i32)))) as u8);
    } else {
        if ((((((mport_type) as i32)) >= ((50 as i32)))) && (((((mport_type) as i32)) <= ((53 as i32))))) {
            (*(m_dp)) = (((3 as i32)) as u8);
            (*(m_dp_ch)) = ((((((mport_type) as i32)).wrapping_sub((50 as i32)))) as u8);
        } else {
            if ((((((mport_type) as i32)) >= ((54 as i32)))) && (((((mport_type) as i32)) <= ((57 as i32))))) {
                (*(m_dp)) = (((4 as i32)) as u8);
                (*(m_dp_ch)) = ((((((mport_type) as i32)).wrapping_sub((54 as i32)))) as u8);
            }
        }
    }
}

// source line 114
unsafe extern "C" fn validate_ch_link(mut agg: *mut stream_agg_instance, mut m_dp: u8, mut m_dp_ch: u8) -> bool {
    let mut mask: u8 = 0 as u8;
    let mut num_set_bits: u8 = 0 as u8;
    let mut fs_bit: u8 = 0 as u8;
    let mut is_valid: bool = false;
    let mut found: bool = false;
    let mut m_dp_ch_acc: u8 = 0 as u8;
    let mut ch: *mut ch_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ch_link);
    let mut _link: *mut ch_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ch_link);
    '__lbl_exit: {
        mask = (0 as u8);
        num_set_bits = (0 as u8);
        is_valid = ((1 as i32)) != 0;
        found = ((0 as i32)) != 0;
        m_dp_ch_acc = (0 as u8);
        ch = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ch_link);
        {
            { { let __v: *mut ch_link = { {
}
((((((((*((((&raw mut (channel_links_list))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ch_link) }; ch = __v; __v }; { let __v: *mut ch_link = { {
}
(((((((((*(ch)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ch_link) }; _link = __v; __v } };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut ch_link = _link; ch = __v; __v }; { let __v: *mut ch_link = { {
}
(((((((((*(_link)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ch_link) }; _link = __v; __v } }; }
                if !((!((list_is_head((((((&raw mut (*(ch)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (channel_links_list))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                if (((((*(ch)).m_dp) as i32)) == (((m_dp) as i32))) {
                    { let __old = m_dp_ch_acc; let __nv = (__old | ((((((*(ch)).m_dp_ch) as i32)) as u8))); m_dp_ch_acc = __nv; __nv };
                    found = ((1 as i32)) != 0;
                }
            }
        }
        if (!(found)) {
            return ((1 as i32)) != 0;
        }
        { let __old = m_dp_ch_acc; let __nv = (__old | ((((((1 as u64)) << ((((m_dp_ch) as i32)) as u32))) as u8))); m_dp_ch_acc = __nv; __nv };
        num_set_bits = ((__arch_hweight8(((m_dp_ch_acc) as u32))) as u8);
        if ((((num_set_bits) as i32)) == ((0 as i32))) {
            is_valid = ((0 as i32)) != 0;
            break '__lbl_exit;
        }
        if ((((num_set_bits) as i32)) == ((1 as i32))) {
            break '__lbl_exit;
        }
        fs_bit = (({ let __v = (((m_dp_ch_acc) as i32)) as u32; if __v == 0 { 0i32 } else { (__v.trailing_zeros() + 1) as i32 } }) as u8);
        mask = (((((((((1 as i32)) << ((((num_set_bits) as i32)) as u32))).wrapping_sub((1 as i32)))) << ((((((fs_bit) as i32)).wrapping_sub((1 as i32)))) as u32))) as u8);
        if ((((((m_dp_ch_acc) as i32)) & ((!(((mask) as i32)))))) != ((0 as i32))) {
            is_valid = ((0 as i32)) != 0;
        }
    } // label: exit
    return is_valid;
    false
}

// source line 157
#[unsafe(no_mangle)]
pub unsafe extern "C" fn update_ch_per_substream(mut ch: i32, mut substream: *mut core::ffi::c_void) {
    let mut sidx: i32 = get_matching_stream_index_or_first_available(substream);
    if (ch) != 0 {
        { let __lp = ((((((&raw mut (num_chs))) as *mut i32)).wrapping_offset((sidx) as isize))) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        (0 as i32);
    } else {
        (*((((&raw mut (num_chs))) as *mut i32)).wrapping_offset((sidx) as isize)) = (0 as i32);
        (0 as i32);
    }
}

// source line 206
#[unsafe(no_mangle)]
pub unsafe extern "C" fn stream_agg_add_channel(mut substream: *mut core::ffi::c_void, mut channels: u32, mut channel_rate: u32, mut mport_type: u8, mut slv_port_id: u8, mut dev_num: u8, mut slave_priv_data: *mut core::ffi::c_void, mut peripheral: *mut swr_device, mut offset1_update: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u8, u8)>) -> i32 {
    let mut link: *mut ch_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ch_link);
    let mut found_link: *mut ch_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ch_link);
    let mut _link: *mut ch_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ch_link);
    let mut sidx: i32 = 0 as i32;
    let mut m_dp: u8 = (0 as u8);
    let mut m_dp_ch: u8 = (0 as u8);
    if (!(!(substream).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((channels) > ((((8 as i32)) as u32))) {
        { {
}
_printk(((b"\x013unsupported channels %d\n\0".as_ptr()) as *const u8), channels) };
        return ((22 as i32)).wrapping_neg();
    }
    get_master_port_info(mport_type, (((&raw mut (m_dp))) as *mut u8), (((&raw mut (m_dp_ch))) as *mut u8));
    if ((((m_dp) as i32)) == ((0 as i32))) {
        { {
}
_printk(((b"\x013unsupported master port type %d\n\0".as_ptr()) as *const u8), ((mport_type) as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (agg_lock))) as *mut mutex));
    sidx = get_matching_stream_index_or_first_available(substream);
    if ((sidx) < ((0 as i32))) {
        { {
}
_printk(((b"\x013matching stream %pK not found or max streams reached\n\0".as_ptr()) as *const u8), substream) };
        mutex_unlock((((&raw mut (agg_lock))) as *mut mutex));
        return ((22 as i32)).wrapping_neg();
    }
    ((*((((&raw mut (aggregator_))) as *mut stream_agg_instance)).wrapping_offset((sidx) as isize))).private_data = substream;
    ((*((((&raw mut (aggregator_))) as *mut stream_agg_instance)).wrapping_offset((sidx) as isize))).num_channels = (((*((((&raw mut (num_chs))) as *mut i32)).wrapping_offset((sidx) as isize))) as u32);
    ((*((((&raw mut (aggregator_))) as *mut stream_agg_instance)).wrapping_offset((sidx) as isize))).channel_rate = channel_rate;
    if (!(validate_ch_link((((((((&raw mut (aggregator_))) as *mut stream_agg_instance)).wrapping_offset((sidx) as isize))) as *mut stream_agg_instance), m_dp, m_dp_ch))) {
        { {
}
_printk(((b"\x013link: [stream:%pK, m_dp:%d, m_dp_ch:BIT(%d)] <--- [s_dev:%d s_dp:%d] add failed\n\0".as_ptr()) as *const u8), substream, ((m_dp) as i32), ((m_dp_ch) as i32), ((dev_num) as i32), ((slv_port_id) as i32)) };
        mutex_unlock((((&raw mut (agg_lock))) as *mut mutex));
        return ((22 as i32)).wrapping_neg();
    }
    {
        { { let __v: *mut ch_link = { {
}
((((((((*((((&raw mut (channel_links_list))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ch_link) }; link = __v; __v }; { let __v: *mut ch_link = { {
}
(((((((((*(link)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ch_link) }; _link = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut ch_link = _link; link = __v; __v }; { let __v: *mut ch_link = { {
}
(((((((((*(_link)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ch_link) }; _link = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(link)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (channel_links_list))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((((((((((*(link)).m_dp) as i32)) == (((m_dp) as i32)))) && ((((((*(link)).m_dp_ch) as u64)) == ((((1 as u64)) << ((((m_dp_ch) as i32)) as u32))))))) && ((((((*(link)).s_dp) as i32)) == (((slv_port_id) as i32)))))) && ((((((*(link)).s_dev_num) as i32)) == (((dev_num) as i32))))) {
                found_link = link;
                break '__kf_loop_1;
            }
        }
    }
    if ((found_link) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ch_link))) {
        link = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((64u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((64u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ch_link);
        if (!(!(link).is_null())) {
            mutex_unlock((((&raw mut (agg_lock))) as *mut mutex));
            return ((12 as i32)).wrapping_neg();
        }
        (*(link)).m_dp = m_dp;
        (*(link)).m_dp_ch = (((((1 as u64)) << ((((m_dp_ch) as i32)) as u32))) as u8);
        (*(link)).s_dev_num = dev_num;
        (*(link)).s_dp = slv_port_id;
        (*(link)).s_offset1 = (0 as u8);
        (*(link)).m_dp_ch_prepared = (0 as u8);
        (*(link)).update_offset1 = offset1_update;
        (*(link)).slave_priv_data = slave_priv_data;
        (*(link)).offset1_assigned = (0 as i32);
        (*(link)).peripheral = peripheral;
        (*(link)).sid = (0 as u8);
        found_link = link;
        list_add((((&raw mut (*(found_link)).list)) as *mut list_head), (((&raw mut (channel_links_list))) as *mut list_head));
    }
    { let __lp = ((&raw mut (*(found_link)).sid)) as *mut u8; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << ((sidx) as u32))) as u8))); *__lp = __nv; __nv };
    { let __lp = ((&raw mut ((*((((&raw mut (aggregator_))) as *mut stream_agg_instance)).wrapping_offset((sidx) as isize))).links)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
    (0 as i32);
    mutex_unlock((((&raw mut (agg_lock))) as *mut mutex));
    return (0 as i32);
}

// source line 303
unsafe extern "C" fn assign_offset1(mut sidx: i32) {
    let mut i: i32 = 0 as i32;
    let mut m_dp: u8 = (0 as u8);
    let mut base_offset1: u8 = (0 as u8);
    let mut bit: u8 = 0 as u8;
    let mut mask: u8 = 0 as u8;
    let mut max_offset1: u8 = 0 as u8;
    let mut min_offset1: u8 = 0 as u8;
    let mut acc_ch_masks: [u8; 10] = core::mem::zeroed::<[u8; 10]>();
    let mut temp_mask: u64 = (0 as u64);
    let mut ch: *mut ch_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ch_link);
    let mut _link: *mut ch_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ch_link);
    let mut agg: *mut stream_agg_instance = (core::ptr::null_mut::<core::ffi::c_void>() as *mut stream_agg_instance);
    max_offset1 = (0 as u8);
    min_offset1 = (0 as u8);
    agg = (((((((&raw mut (aggregator_))) as *mut stream_agg_instance)).wrapping_offset((sidx) as isize))) as *mut stream_agg_instance);
    {
        { { let __v: *mut ch_link = { {
}
((((((((*((((&raw mut (channel_links_list))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ch_link) }; ch = __v; __v }; { let __v: *mut ch_link = { {
}
(((((((((*(ch)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ch_link) }; _link = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut ch_link = _link; ch = __v; __v }; { let __v: *mut ch_link = { {
}
(((((((((*(_link)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ch_link) }; _link = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(ch)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (channel_links_list))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((*(ch)).offset1_assigned) != 0 {
                max_offset1 = (({ let mut __UNIQUE_ID_x__507: u8 = max_offset1;
let mut __UNIQUE_ID_y__508: u8 = (*(ch)).s_offset1;
{
    {
    }
}
(if ((((__UNIQUE_ID_x__507) as i32)) > (((__UNIQUE_ID_y__508) as i32))) { ((__UNIQUE_ID_x__507) as i32) } else { ((__UNIQUE_ID_y__508) as i32) }) }) as u8);
                if ((((min_offset1) as i32)) == ((0 as i32))) {
                    min_offset1 = (*(ch)).s_offset1;
                } else {
                    min_offset1 = (({ let mut __UNIQUE_ID_x__510: u8 = min_offset1;
let mut __UNIQUE_ID_y__511: u8 = (*(ch)).s_offset1;
{
    {
    }
}
(if ((((__UNIQUE_ID_x__510) as i32)) < (((__UNIQUE_ID_y__511) as i32))) { ((__UNIQUE_ID_x__510) as i32) } else { ((__UNIQUE_ID_y__511) as i32) }) }) as u8);
                }
            }
        }
    }
    if ((((((max_offset1) as i32)) == ((0 as i32)))) || (((((min_offset1) as u32)) > ((*(agg)).num_channels)))) {
        base_offset1 = (0 as u8);
    } else {
        base_offset1 = max_offset1;
    }
    memset((((((&raw mut (acc_ch_masks))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (10 as u64));
    {
        { { let __v: *mut ch_link = { {
}
((((((((*((((&raw mut (channel_links_list))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ch_link) }; ch = __v; __v }; { let __v: *mut ch_link = { {
}
(((((((((*(ch)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ch_link) }; _link = __v; __v } };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { { let __v: *mut ch_link = _link; ch = __v; __v }; { let __v: *mut ch_link = { {
}
(((((((((*(_link)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ch_link) }; _link = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(ch)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (channel_links_list))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
            if ((((((1 as u64)) << ((sidx) as u32))) & ((((*(ch)).sid) as u64)))) != 0 {
                m_dp = (*(ch)).m_dp;
                { let __lp = ((((((&raw mut (acc_ch_masks))) as *mut u8)).wrapping_offset((m_dp) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old | ((((((*(ch)).m_dp_ch) as i32)) as u8))); *__lp = __nv; __nv };
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((i) < ((10 as i32)))) { break '__kf_loop_3; }
            if (((((*((((&raw mut (acc_ch_masks))) as *mut u8)).wrapping_offset((i) as isize))) as i32)) == ((0 as i32))) {
                continue '__kf_loop_3;
            }
            m_dp = ((i) as u8);
            temp_mask = (((*((((&raw mut (acc_ch_masks))) as *mut u8)).wrapping_offset((i) as isize))) as u64);
            {
                bit = (0 as u8);
                let mut __kf_first_4: bool = true;
                '__kf_loop_4: loop {
                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = bit; let __nv = (__old).wrapping_add(1); bit = __nv; __old }; }
                    if !({ { let __v: u8 = ((find_next_bit((((((&raw mut (temp_mask))) as *mut u64)) as *const u64), (((8 as i32)) as u64), ((bit) as u64))) as u8); bit = __v; __v }; ((((bit) as i32)) < ((8 as i32))) }) { break '__kf_loop_4; }
                    mask = (((((1 as u64)) << ((((bit) as i32)) as u32))) as u8);
                    (0 as i32);
                    {
                        { { let __v: *mut ch_link = { {
}
((((((((*((((&raw mut (channel_links_list))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ch_link) }; ch = __v; __v }; { let __v: *mut ch_link = { {
}
(((((((((*(ch)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ch_link) }; _link = __v; __v } };
                        let mut __kf_first_5: bool = true;
                        '__kf_loop_5: loop {
                            if __kf_first_5 { __kf_first_5 = false; } else { { { let __v: *mut ch_link = _link; ch = __v; __v }; { let __v: *mut ch_link = { {
}
(((((((((*(_link)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ch_link) }; _link = __v; __v } }; }
                            if !((!((list_is_head((((((&raw mut (*(ch)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (channel_links_list))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_5; }
                            if ((((((1 as u64)) << ((sidx) as u32))) & ((((*(ch)).sid) as u64)))) != 0 {
                                if (((((((((*(ch)).m_dp) as i32)) == (((m_dp) as i32)))) && (((((temp_mask) & (((mask) as u64)))) == ((((*(ch)).m_dp_ch) as u64)))))) && ((((*(ch)).offset1_assigned) == ((0 as i32))))) {
                                    (*(ch)).s_offset1 = ((((((base_offset1) as i32)).wrapping_add((1 as i32)))) as u8);
                                    (*(ch)).offset1_assigned = (1 as i32);
                                    { let __old = base_offset1; let __nv = __old.wrapping_add((((1 as i32)) as u8)); base_offset1 = __nv; __nv };
                                    (0 as i32);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

// source line 383
unsafe extern "C" fn lookup_channel(mut sidx: i32, mut m_dp: u8, mut m_dp_ch: u8) -> *mut ch_link {
    let mut ch: *mut ch_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ch_link);
    let mut _link: *mut ch_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ch_link);
    {
        { { let __v: *mut ch_link = { {
}
((((((((*((((&raw mut (channel_links_list))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ch_link) }; ch = __v; __v }; { let __v: *mut ch_link = { {
}
(((((((((*(ch)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ch_link) }; _link = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut ch_link = _link; ch = __v; __v }; { let __v: *mut ch_link = { {
}
(((((((((*(_link)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ch_link) }; _link = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(ch)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (channel_links_list))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((((((1 as u64)) << ((sidx) as u32))) & ((((*(ch)).sid) as u64)))) != 0 {
                if (((((((*(ch)).m_dp) as i32)) == (((m_dp) as i32)))) && ((((((*(ch)).m_dp_ch) as u64)) == ((((1 as u64)) << ((((m_dp_ch) as i32)) as u32)))))) {
                    return ch;
                }
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut ch_link);
}

// source line 396
unsafe extern "C" fn get_ch_unprepare_count(mut sidx: i32) -> i32 {
    let mut unprepare_cnt: i32 = (0 as i32);
    let mut ch: *mut ch_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ch_link);
    let mut _link: *mut ch_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ch_link);
    {
        { { let __v: *mut ch_link = { {
}
((((((((*((((&raw mut (channel_links_list))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ch_link) }; ch = __v; __v }; { let __v: *mut ch_link = { {
}
(((((((((*(ch)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ch_link) }; _link = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut ch_link = _link; ch = __v; __v }; { let __v: *mut ch_link = { {
}
(((((((((*(_link)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ch_link) }; _link = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(ch)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (channel_links_list))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((((((1 as u64)) << ((sidx) as u32))) & ((((*(ch)).sid) as u64)))) != 0 {
                if (!(((((((*(ch)).m_dp_ch_prepared) as u64)) & ((((1 as u64)) << ((sidx) as u32))))) != 0)) {
                    { let __old = unprepare_cnt; let __nv = (__old).wrapping_add(1); unprepare_cnt = __nv; __nv };
                }
            }
        }
    }
    return unprepare_cnt;
}

// source line 410
unsafe extern "C" fn get_ch_prepare_count(mut sidx: i32) -> i32 {
    let mut prepare_cnt: i32 = (0 as i32);
    let mut ch: *mut ch_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ch_link);
    let mut _link: *mut ch_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ch_link);
    {
        { { let __v: *mut ch_link = { {
}
((((((((*((((&raw mut (channel_links_list))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ch_link) }; ch = __v; __v }; { let __v: *mut ch_link = { {
}
(((((((((*(ch)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ch_link) }; _link = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut ch_link = _link; ch = __v; __v }; { let __v: *mut ch_link = { {
}
(((((((((*(_link)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ch_link) }; _link = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(ch)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (channel_links_list))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((((((1 as u64)) << ((sidx) as u32))) & ((((*(ch)).sid) as u64)))) != 0 {
                if ((((((*(ch)).m_dp_ch_prepared) as u64)) & ((((1 as u64)) << ((sidx) as u32))))) != 0 {
                    { let __old = prepare_cnt; let __nv = (__old).wrapping_add(1); prepare_cnt = __nv; __nv };
                }
            }
        }
    }
    return prepare_cnt;
}

// source line 425
unsafe extern "C" fn get_ch_not_enabled(mut sidx: i32) -> *mut ch_link {
    let mut ch: *mut ch_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ch_link);
    let mut _link: *mut ch_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ch_link);
    {
        { { let __v: *mut ch_link = { {
}
((((((((*((((&raw mut (channel_links_list))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ch_link) }; ch = __v; __v }; { let __v: *mut ch_link = { {
}
(((((((((*(ch)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ch_link) }; _link = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut ch_link = _link; ch = __v; __v }; { let __v: *mut ch_link = { {
}
(((((((((*(_link)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ch_link) }; _link = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(ch)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (channel_links_list))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((((((1 as u64)) << ((sidx) as u32))) & ((((*(ch)).sid) as u64)))) != 0 {
                if (((((*(ch)).m_dp_ch_enabled) as i32)) == ((0 as i32))) {
                    return ch;
                }
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut ch_link);
}

// source line 439
unsafe extern "C" fn get_ch_not_disabled(mut sidx: i32) -> *mut ch_link {
    let mut ch: *mut ch_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ch_link);
    let mut _link: *mut ch_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ch_link);
    {
        { { let __v: *mut ch_link = { {
}
((((((((*((((&raw mut (channel_links_list))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ch_link) }; ch = __v; __v }; { let __v: *mut ch_link = { {
}
(((((((((*(ch)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ch_link) }; _link = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut ch_link = _link; ch = __v; __v }; { let __v: *mut ch_link = { {
}
(((((((((*(_link)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ch_link) }; _link = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(ch)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (channel_links_list))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((((((1 as u64)) << ((sidx) as u32))) & ((((*(ch)).sid) as u64)))) != 0 {
                if ((__arch_hweight8((((*(ch)).m_dp_ch_enabled) as u32))) == ((((1 as i32)) as u32))) {
                    return ch;
                }
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut ch_link);
}

// source line 452
#[unsafe(no_mangle)]
pub unsafe extern "C" fn stream_agg_prepare_channel(mut substream: *mut core::ffi::c_void, mut mport_type: u8, mut slv_port_id: u8, mut dev_num: u8) -> i32 {
    let mut agg: *mut stream_agg_instance = (core::ptr::null_mut::<core::ffi::c_void>() as *mut stream_agg_instance);
    let mut prepare_cnt: i32 = (0 as i32);
    let mut m_dp: u8 = (0 as u8);
    let mut m_dp_ch: u8 = (0 as u8);
    let mut rc: i32 = 0 as i32;
    let mut sidx: i32 = 0 as i32;
    let mut ch: *mut ch_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ch_link);
    let mut enable_pending_ch: *mut ch_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ch_link);
    let mut _link: *mut ch_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ch_link);
    let mut ch_mask: u8 = (((1 as i32)) as u8);
    let mut num_ch: u8 = (((1 as i32)) as u8);
    let mut port_type: u8 = mport_type;
    get_master_port_info(mport_type, (((&raw mut (m_dp))) as *mut u8), (((&raw mut (m_dp_ch))) as *mut u8));
    if ((((m_dp) as i32)) == ((0 as i32))) {
        (0 as i32);
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (agg_lock))) as *mut mutex));
    sidx = retrieve_agg_stream_instance_index(substream);
    if ((sidx) < ((0 as i32))) {
        { {
}
_printk(((b"\x013substream: %pK not found\n\0".as_ptr()) as *const u8), substream) };
        mutex_unlock((((&raw mut (agg_lock))) as *mut mutex));
        return ((22 as i32)).wrapping_neg();
    }
    ch = lookup_channel(sidx, m_dp, m_dp_ch);
    if (!(!(ch).is_null())) {
        { {
}
_printk(((b"\x013substream %pK port_type: %d,m_dp:%d,m_dp_ch:BIT(%d) not found, cannot prepare\n\0".as_ptr()) as *const u8), substream, ((mport_type) as i32), ((m_dp) as i32), ((m_dp_ch) as i32)) };
        mutex_unlock((((&raw mut (agg_lock))) as *mut mutex));
        return ((22 as i32)).wrapping_neg();
    }
    { let __lp = ((&raw mut (*(ch)).m_dp_ch_prepared)) as *mut u8; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << ((sidx) as u32))) as u8))); *__lp = __nv; __nv };
    agg = (((((((&raw mut (aggregator_))) as *mut stream_agg_instance)).wrapping_offset((sidx) as isize))) as *mut stream_agg_instance);
    if ((__arch_hweight8((((*(ch)).m_dp_ch_prepared) as u32))) > ((((1 as i32)) as u32))) {
        (0 as i32);
    } else {
        rc = swr_connect_port((*(ch)).peripheral, (((&raw mut (*(ch)).s_dp)) as *mut u8), (((1 as i32)) as u8), (((&raw mut (ch_mask))) as *mut u8), (((&raw mut (*(agg)).channel_rate)) as *mut u32), (((&raw mut (num_ch))) as *mut u8), (((&raw mut (port_type))) as *mut u8));
        (0 as i32);
    }
    rc = (0 as i32);
    prepare_cnt = get_ch_prepare_count(sidx);
    if ((((prepare_cnt) as u32)) == ((*(agg)).num_channels)) {
        (0 as i32);
        enable_pending_ch = get_ch_not_enabled(sidx);
        if !(enable_pending_ch).is_null() {
            assign_offset1(sidx);
            {
                { { let __v: *mut ch_link = { {
}
((((((((*((((&raw mut (channel_links_list))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ch_link) }; ch = __v; __v }; { let __v: *mut ch_link = { {
}
(((((((((*(ch)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ch_link) }; _link = __v; __v } };
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut ch_link = _link; ch = __v; __v }; { let __v: *mut ch_link = { {
}
(((((((((*(_link)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ch_link) }; _link = __v; __v } }; }
                    if !((!((list_is_head((((((&raw mut (*(ch)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (channel_links_list))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                    if ((((((1 as u64)) << ((sidx) as u32))) & ((((*(ch)).sid) as u64)))) != 0 {
                        if ((*(ch)).update_offset1).is_some() {
                            (((*(ch)).update_offset1).unwrap_unchecked())((*(ch)).slave_priv_data, (*(ch)).s_dp, (*(ch)).s_offset1);
                        }
                    }
                }
            }
            rc = swr_slvdev_datapath_control((*(enable_pending_ch)).peripheral, (*((*(enable_pending_ch)).peripheral)).dev_num, ((1 as i32)) != 0);
        }
        {
            { { let __v: *mut ch_link = { {
}
((((((((*((((&raw mut (channel_links_list))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ch_link) }; ch = __v; __v }; { let __v: *mut ch_link = { {
}
(((((((((*(ch)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ch_link) }; _link = __v; __v } };
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { { let __v: *mut ch_link = _link; ch = __v; __v }; { let __v: *mut ch_link = { {
}
(((((((((*(_link)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ch_link) }; _link = __v; __v } }; }
                if !((!((list_is_head((((((&raw mut (*(ch)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (channel_links_list))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                if ((((((1 as u64)) << ((sidx) as u32))) & ((((*(ch)).sid) as u64)))) != 0 {
                    { let __lp = ((&raw mut (*(ch)).m_dp_ch_enabled)) as *mut u8; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << ((sidx) as u32))) as u8))); *__lp = __nv; __nv };
                }
            }
        }
    }
    mutex_unlock((((&raw mut (agg_lock))) as *mut mutex));
    return rc;
}

// source line 534
#[unsafe(no_mangle)]
pub unsafe extern "C" fn stream_agg_remove_channel(mut substream: *mut core::ffi::c_void, mut mport_type: u8, mut slv_port_id: u8, mut dev_num: u8) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut sidx: i32 = 0 as i32;
    let mut unprepare_cnt: i32 = (0 as i32);
    let mut m_dp: u8 = (0 as u8);
    let mut m_dp_ch: u8 = (0 as u8);
    let mut agg: *mut stream_agg_instance = (core::ptr::null_mut::<core::ffi::c_void>() as *mut stream_agg_instance);
    let mut ch_mask: u8 = (((1 as i32)) as u8);
    let mut port_type: u8 = mport_type;
    let mut ch: *mut ch_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ch_link);
    let mut disable_pending_ch: *mut ch_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ch_link);
    let mut tmp: *mut ch_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ch_link);
    if (!(!(substream).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    get_master_port_info(mport_type, (((&raw mut (m_dp))) as *mut u8), (((&raw mut (m_dp_ch))) as *mut u8));
    if ((((m_dp) as i32)) == ((0 as i32))) {
        { {
}
_printk(((b"\x013channel not found, cannot remove, mport_type:%d, slv dev_num:%d, slv port:%d\n\0".as_ptr()) as *const u8), ((mport_type) as i32), ((dev_num) as i32), ((slv_port_id) as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (agg_lock))) as *mut mutex));
    sidx = retrieve_agg_stream_instance_index(substream);
    if ((sidx) < ((0 as i32))) {
        { {
}
_printk(((b"\x013substream: %pK not found\n\0".as_ptr()) as *const u8), substream) };
        mutex_unlock((((&raw mut (agg_lock))) as *mut mutex));
        return ((22 as i32)).wrapping_neg();
    }
    ch = lookup_channel(sidx, m_dp, m_dp_ch);
    if (!(!(ch).is_null())) {
        { {
}
_printk(((b"\x013substream %pK port_type: %d,m_dp:%d,m_dp_ch:BIT(%d) not found, cannot remove\n\0".as_ptr()) as *const u8), substream, ((mport_type) as i32), ((m_dp) as i32), ((m_dp_ch) as i32)) };
        mutex_unlock((((&raw mut (agg_lock))) as *mut mutex));
        return ((22 as i32)).wrapping_neg();
    }
    { let __lp = ((&raw mut (*(ch)).m_dp_ch_prepared)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((1 as u64)) << ((sidx) as u32))))) as u8))); *__lp = __nv; __nv };
    if ((__arch_hweight8((((*(ch)).m_dp_ch_prepared) as u32))) >= ((((1 as i32)) as u32))) {
        (0 as i32);
    } else {
        rc = swr_disconnect_port((*(ch)).peripheral, (((&raw mut (*(ch)).s_dp)) as *mut u8), (((1 as i32)) as u8), (((&raw mut (ch_mask))) as *mut u8), (((&raw mut (port_type))) as *mut u8));
        (0 as i32);
    }
    unprepare_cnt = get_ch_unprepare_count(sidx);
    agg = (((((((&raw mut (aggregator_))) as *mut stream_agg_instance)).wrapping_offset((sidx) as isize))) as *mut stream_agg_instance);
    if ((((unprepare_cnt) as u32)) == ((*(agg)).num_channels)) {
        (0 as i32);
        disable_pending_ch = get_ch_not_disabled(sidx);
        if !(disable_pending_ch).is_null() {
            rc = swr_slvdev_datapath_control((*(disable_pending_ch)).peripheral, (*((*(disable_pending_ch)).peripheral)).dev_num, ((0 as i32)) != 0);
        }
        {
            { { let __v: *mut ch_link = { {
}
((((((((*((((&raw mut (channel_links_list))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ch_link) }; ch = __v; __v }; { let __v: *mut ch_link = { {
}
(((((((((*(ch)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ch_link) }; tmp = __v; __v } };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut ch_link = tmp; ch = __v; __v }; { let __v: *mut ch_link = { {
}
(((((((((*(tmp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ch_link) }; tmp = __v; __v } }; }
                if !((!((list_is_head((((((&raw mut (*(ch)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (channel_links_list))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                if ((((((1 as u64)) << ((sidx) as u32))) & ((((*(ch)).sid) as u64)))) != 0 {
                    { let __lp = ((&raw mut (*(ch)).m_dp_ch_enabled)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((1 as u64)) << ((sidx) as u32))))) as u8))); *__lp = __nv; __nv };
                }
                { let __lp = ((&raw mut (*(ch)).sid)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((1 as u64)) << ((sidx) as u32))))) as u8))); *__lp = __nv; __nv };
                if (((((*(ch)).sid) as i32)) == ((0 as i32))) {
                    list_del((((&raw mut (*(ch)).list)) as *mut list_head));
                    kfree(((ch) as *const core::ffi::c_void));
                }
            }
        }
        (0 as i32);
        (*(agg)).private_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        (*(agg)).channel_rate = (0 as u32);
        (*(agg)).num_channels = (0 as u32);
        update_ch_per_substream((((*(agg)).num_channels) as i32), substream);
        (*(agg)).links = (0 as i32);
    }
    mutex_unlock((((&raw mut (agg_lock))) as *mut mutex));
    return rc;
}

