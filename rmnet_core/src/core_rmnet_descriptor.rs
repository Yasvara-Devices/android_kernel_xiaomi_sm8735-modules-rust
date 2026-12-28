// ===========================================================================
// LAYER 1: Module Core Logic — rmnet_descriptor
// Source: qcom/opensource/datarmnet/core/rmnet_descriptor.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_rmnet_core_t2_trace_print_pfn"]
    fn trace_print_pfn(skb: *mut sk_buff, pfn_list: *mut u64, num_elements: i32);
    #[link_name = "__kabi_wrap_rmnet_core_t2_trace_print_pfn_enabled"]
    fn trace_print_pfn_enabled() -> bool;
    #[link_name = "__kabi_wrap_rmnet_core_t2_trace_print_tcp_rx"]
    fn trace_print_tcp_rx(skb: *mut sk_buff, saddr: *const u8, daddr: *const u8, tp: *mut tcphdr);
    #[link_name = "__kabi_wrap_rmnet_core_t2_trace_print_tcp_rx_enabled"]
    fn trace_print_tcp_rx_enabled() -> bool;
    #[link_name = "__kabi_wrap_rmnet_core_t2_trace_print_udp_rx"]
    fn trace_print_udp_rx(skb: *mut sk_buff, saddr: *const u8, daddr: *const u8, uh: *mut udphdr, ip_id: u16);
    #[link_name = "__kabi_wrap_rmnet_core_t2_trace_print_udp_rx_enabled"]
    fn trace_print_udp_rx_enabled() -> bool;
}

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_get_frag_descriptor: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_get_frag_descriptor ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_recycle_frag_descriptor: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_recycle_frag_descriptor ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_frag_pull: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_frag_pull ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_frag_trim: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_frag_trim ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_frag_header_ptr: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_frag_header_ptr ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_frag_descriptor_add_frag: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_frag_descriptor_add_frag ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_frag_descriptor_add_frags_from: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_frag_descriptor_add_frags_from ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_frag_ipv6_skip_exthdr: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_frag_ipv6_skip_exthdr ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_frag_flow_command: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_frag_flow_command ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_frag_deliver: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_frag_deliver ; .previous");

// source line 52
unsafe extern "C" fn rmnet_common_coal_stat(mut mux_id: u8, mut r#type: u32) {
    rmnet_module_hook_perf_coal_common_stat(mux_id, r#type);
}

// source line 57
unsafe extern "C" fn rmnet_coal_stat(mut mux_id: u8, mut veid: u8, mut len: u64, mut r#type: u32) {
    rmnet_module_hook_perf_coal_stat(mux_id, veid, len, r#type);
}

// source line 64
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_get_frag_descriptor(mut port: *mut rmnet_port) -> *mut rmnet_frag_descriptor {
    let mut pool: *mut rmnet_frag_descriptor_pool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_frag_descriptor_pool);
    let mut frag_desc: *mut rmnet_frag_descriptor = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_frag_descriptor);
    let mut flags: u64 = 0 as u64;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        pool = (*(port)).frag_desc_pool;
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(port)).desc_pool_lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        if (!((list_empty((((((&raw mut (*(pool)).free_list)) as *mut list_head)) as *const list_head))) != 0)) {
            frag_desc = { {
}
((((((((*((((&raw mut (*(pool)).free_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_frag_descriptor) };
            list_del_init((((&raw mut (*(frag_desc)).list)) as *mut list_head));
        } else {
            frag_desc = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((88u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((88u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut rmnet_frag_descriptor);
            if (!(!(frag_desc).is_null())) {
                break '__lbl_out;
            }
            INIT_LIST_HEAD((((&raw mut (*(frag_desc)).list)) as *mut list_head));
            INIT_LIST_HEAD((((&raw mut (*(frag_desc)).frags)) as *mut list_head));
            { let __lp = ((&raw mut (*(pool)).pool_size)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        }
    } // label: out
    spin_unlock_irqrestore((((&raw mut (*(port)).desc_pool_lock)) as *mut spinlock), flags);
    return frag_desc;
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_frag_descriptor)
}

// source line 92
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_recycle_frag_descriptor(mut frag_desc: *mut rmnet_frag_descriptor, mut port: *mut rmnet_port) {
    let mut pool: *mut rmnet_frag_descriptor_pool = (*(port)).frag_desc_pool;
    let mut frag: *mut rmnet_fragment = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_fragment);
    let mut tmp: *mut rmnet_fragment = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_fragment);
    let mut flags: u64 = 0 as u64;
    list_del((((&raw mut (*(frag_desc)).list)) as *mut list_head));
    {
        { { let __v: *mut rmnet_fragment = { {
}
((((((((*((((&raw mut (*(frag_desc)).frags)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_fragment) }; frag = __v; __v }; { let __v: *mut rmnet_fragment = { {
}
(((((((((*(frag)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_fragment) }; tmp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut rmnet_fragment = tmp; frag = __v; __v }; { let __v: *mut rmnet_fragment = { {
}
(((((((((*(tmp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_fragment) }; tmp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(frag)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(frag_desc)).frags)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            let mut page: *mut page = skb_frag_page((((((&raw mut (*(frag)).frag)) as *mut skb_frag)) as *const skb_frag));
            if !(page).is_null() {
                put_page(page);
            }
            list_del((((&raw mut (*(frag)).list)) as *mut list_head));
            kfree(((frag) as *const core::ffi::c_void));
        }
    }
    memset(((frag_desc) as *mut core::ffi::c_void), (0 as i32), (88u64));
    INIT_LIST_HEAD((((&raw mut (*(frag_desc)).list)) as *mut list_head));
    INIT_LIST_HEAD((((&raw mut (*(frag_desc)).frags)) as *mut list_head));
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(port)).desc_pool_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    list_add_tail((((&raw mut (*(frag_desc)).list)) as *mut list_head), (((&raw mut (*(pool)).free_list)) as *mut list_head));
    spin_unlock_irqrestore((((&raw mut (*(port)).desc_pool_lock)) as *mut spinlock), flags);
}

// source line 120
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_frag_pull(mut frag_desc: *mut rmnet_frag_descriptor, mut port: *mut rmnet_port, mut size: u32) -> *mut core::ffi::c_void {
    let mut frag: *mut rmnet_fragment = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_fragment);
    let mut tmp: *mut rmnet_fragment = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_fragment);
    if ((size) >= ((*(frag_desc)).len)) {
        { {
}
_printk(((b"\x016%s(): Pulling %u bytes from %u byte pkt. Dropping\n\0".as_ptr()) as *const u8), ((b"rmnet_frag_pull\0".as_ptr()) as *const u8), size, (*(frag_desc)).len) };
        rmnet_recycle_frag_descriptor(frag_desc, port);
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    {
        { { let __v: *mut rmnet_fragment = { {
}
((((((((*((((&raw mut (*(frag_desc)).frags)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_fragment) }; frag = __v; __v }; { let __v: *mut rmnet_fragment = { {
}
(((((((((*(frag)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_fragment) }; tmp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut rmnet_fragment = tmp; frag = __v; __v }; { let __v: *mut rmnet_fragment = { {
}
(((((((((*(tmp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_fragment) }; tmp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(frag)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(frag_desc)).frags)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            let mut frag_size: u32 = skb_frag_size((((((&raw mut (*(frag)).frag)) as *mut skb_frag)) as *const skb_frag));
            if (!((size) != 0)) {
                break '__kf_loop_1;
            }
            if ((size) >= (frag_size)) {
                let mut page: *mut page = skb_frag_page((((((&raw mut (*(frag)).frag)) as *mut skb_frag)) as *const skb_frag));
                if !(page).is_null() {
                    put_page(page);
                }
                list_del((((&raw mut (*(frag)).list)) as *mut list_head));
                { let __old = size; let __nv = __old.wrapping_sub(frag_size); size = __nv; __nv };
                { let __lp = ((&raw mut (*(frag_desc)).len)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_sub(frag_size); *__lp = __nv; __nv };
                kfree(((frag) as *const core::ffi::c_void));
                continue '__kf_loop_1;
            }
            skb_frag_off_add((((&raw mut (*(frag)).frag)) as *mut skb_frag), ((size) as i32));
            skb_frag_size_sub((((&raw mut (*(frag)).frag)) as *mut skb_frag), ((size) as i32));
            { let __lp = ((&raw mut (*(frag_desc)).len)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_sub(size); *__lp = __nv; __nv };
            break '__kf_loop_1;
        }
    }
    return rmnet_frag_data_ptr(frag_desc);
}

// source line 163
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_frag_trim(mut frag_desc: *mut rmnet_frag_descriptor, mut port: *mut rmnet_port, mut size: u32) -> *mut core::ffi::c_void {
    let mut frag: *mut rmnet_fragment = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_fragment);
    let mut tmp: *mut rmnet_fragment = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_fragment);
    let mut eat: u32 = 0 as u32;
    let mut frag_size: u32 = 0 as u32;
    let mut page: *mut page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut page);
    '__lbl_out: {
        if (!((size) != 0)) {
            { {
}
_printk(((b"\x016%s(): Trimming %u byte pkt to 0. Dropping\n\0".as_ptr()) as *const u8), ((b"rmnet_frag_trim\0".as_ptr()) as *const u8), (*(frag_desc)).len) };
            rmnet_recycle_frag_descriptor(frag_desc, port);
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        }
        if ((size) >= ((*(frag_desc)).len)) {
            break '__lbl_out;
        }
        eat = (((*(frag_desc)).len).wrapping_sub(size));
        {
            { { let __v: *mut rmnet_fragment = { {
}
((((((((*((((&raw mut (*(frag_desc)).frags)) as *mut list_head))).prev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_fragment) }; frag = __v; __v }; { let __v: *mut rmnet_fragment = { {
}
(((((((((*(frag)).list).prev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_fragment) }; tmp = __v; __v } };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut rmnet_fragment = tmp; frag = __v; __v }; { let __v: *mut rmnet_fragment = { {
}
(((((((((*(tmp)).list).prev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_fragment) }; tmp = __v; __v } }; }
                if !((!((list_is_head((((((&raw mut (*(frag)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(frag_desc)).frags)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                frag_size = skb_frag_size((((((&raw mut (*(frag)).frag)) as *mut skb_frag)) as *const skb_frag));
                if (!((eat) != 0)) {
                    break '__lbl_out;
                }
                if ((eat) >= (frag_size)) {
                    page = skb_frag_page((((((&raw mut (*(frag)).frag)) as *mut skb_frag)) as *const skb_frag));
                    if !(page).is_null() {
                        put_page(page);
                    }
                    list_del((((&raw mut (*(frag)).list)) as *mut list_head));
                    { let __old = eat; let __nv = __old.wrapping_sub(frag_size); eat = __nv; __nv };
                    { let __lp = ((&raw mut (*(frag_desc)).len)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_sub(frag_size); *__lp = __nv; __nv };
                    kfree(((frag) as *const core::ffi::c_void));
                    continue '__kf_loop_1;
                }
                skb_frag_size_sub((((&raw mut (*(frag)).frag)) as *mut skb_frag), ((eat) as i32));
                { let __lp = ((&raw mut (*(frag_desc)).len)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_sub(eat); *__lp = __nv; __nv };
                break '__lbl_out;
            }
        }
    } // label: out
    return rmnet_frag_data_ptr(frag_desc);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)
}

// source line 213
unsafe extern "C" fn rmnet_frag_copy_data(mut frag_desc: *mut rmnet_frag_descriptor, mut off: u32, mut len: u32, mut buf: *mut core::ffi::c_void) -> i32 {
    let mut frag: *mut rmnet_fragment = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_fragment);
    let mut frag_size: u32 = 0 as u32;
    let mut copy_len: u32 = 0 as u32;
    let mut buf_offset: u32 = (0 as u32);
    if ((((((off) > ((*(frag_desc)).len))) || (((len) > ((*(frag_desc)).len))))) || (((((off).wrapping_add(len))) > ((*(frag_desc)).len)))) {
        return ((22 as i32)).wrapping_neg();
    }
    {
        frag = { {
}
((((((((*((((&raw mut (*(frag_desc)).frags)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_fragment) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut rmnet_fragment = { {
}
(((((((((*(frag)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_fragment) }; frag = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(frag)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(frag_desc)).frags)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (!((len) != 0)) {
                break '__kf_loop_1;
            }
            frag_size = skb_frag_size((((((&raw mut (*(frag)).frag)) as *mut skb_frag)) as *const skb_frag));
            if ((off) < (frag_size)) {
                copy_len = { let mut __UNIQUE_ID_x__1021: u32 = len;
let mut __UNIQUE_ID_y__1022: u32 = ((frag_size).wrapping_sub(off));
(if ((__UNIQUE_ID_x__1021) < (__UNIQUE_ID_y__1022)) { __UNIQUE_ID_x__1021 } else { __UNIQUE_ID_y__1022 }) };
                memcpy((((buf) as *mut u8).wrapping_offset((buf_offset) as isize) as *mut core::ffi::c_void), (((((skb_frag_address((((((&raw mut (*(frag)).frag)) as *mut skb_frag)) as *const skb_frag))) as *mut u8).wrapping_offset((off) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void), ((copy_len) as u64));
                { let __old = buf_offset; let __nv = __old.wrapping_add(copy_len); buf_offset = __nv; __nv };
                { let __old = len; let __nv = __old.wrapping_sub(copy_len); len = __nv; __nv };
                off = (0 as u32);
            } else {
                { let __old = off; let __nv = __old.wrapping_sub(frag_size); off = __nv; __nv };
            }
        }
    }
    return (0 as i32);
}

// source line 247
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_frag_header_ptr(mut frag_desc: *mut rmnet_frag_descriptor, mut off: u32, mut len: u32, mut buf: *mut core::ffi::c_void) -> *mut core::ffi::c_void {
    let mut frag: *mut rmnet_fragment = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_fragment);
    let mut start: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut frag_size: u32 = 0 as u32;
    let mut offset: u32 = 0 as u32;
    if ((((((off) > ((*(frag_desc)).len))) || (((len) > ((*(frag_desc)).len))))) || (((((off).wrapping_add(len))) > ((*(frag_desc)).len)))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    offset = off;
    {
        frag = { {
}
((((((((*((((&raw mut (*(frag_desc)).frags)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_fragment) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut rmnet_fragment = { {
}
(((((((((*(frag)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_fragment) }; frag = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(frag)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(frag_desc)).frags)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            frag_size = skb_frag_size((((((&raw mut (*(frag)).frag)) as *mut skb_frag)) as *const skb_frag));
            if ((off) < (frag_size)) {
                start = (((((skb_frag_address((((((&raw mut (*(frag)).frag)) as *mut skb_frag)) as *const skb_frag))) as *mut u8).wrapping_offset((off) as isize) as *mut core::ffi::c_void)) as *mut u8);
                if ((((off).wrapping_add(len))) <= (frag_size)) {
                    return ((start) as *mut core::ffi::c_void);
                }
                break '__kf_loop_1;
            }
            { let __old = off; let __nv = __old.wrapping_sub(frag_size); off = __nv; __nv };
        }
    }
    if ((rmnet_frag_copy_data(frag_desc, offset, len, buf)) < ((0 as i32))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    return buf;
}

// source line 287
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_frag_descriptor_add_frag(mut frag_desc: *mut rmnet_frag_descriptor, mut p: *mut page, mut page_offset: u32, mut len: u32) -> i32 {
    let mut frag: *mut rmnet_fragment = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_fragment);
    frag = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((32u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((32u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut rmnet_fragment);
    if (!(!(frag).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    INIT_LIST_HEAD((((&raw mut (*(frag)).list)) as *mut list_head));
    get_page(p);
    skb_frag_fill_page_desc((((&raw mut (*(frag)).frag)) as *mut skb_frag), p, ((page_offset) as i32), ((len) as i32));
    list_add_tail((((&raw mut (*(frag)).list)) as *mut list_head), (((&raw mut (*(frag_desc)).frags)) as *mut list_head));
    { let __lp = ((&raw mut (*(frag_desc)).len)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(len); *__lp = __nv; __nv };
    return (0 as i32);
}

// source line 312
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_frag_descriptor_add_frags_from(mut to: *mut rmnet_frag_descriptor, mut from: *mut rmnet_frag_descriptor, mut off: u32, mut len: u32) -> i32 {
    let mut frag: *mut rmnet_fragment = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_fragment);
    let mut rc: i32 = 0 as i32;
    if ((((((off) > ((*(from)).len))) || (((len) > ((*(from)).len))))) || (((((off).wrapping_add(len))) > ((*(from)).len)))) {
        return ((22 as i32)).wrapping_neg();
    }
    {
        frag = { {
}
((((((((*((((&raw mut (*(from)).frags)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_fragment) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut rmnet_fragment = { {
}
(((((((((*(frag)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_fragment) }; frag = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(frag)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(from)).frags)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            let mut frag_size: u32 = 0 as u32;
            if (!((len) != 0)) {
                break '__kf_loop_1;
            }
            frag_size = skb_frag_size((((((&raw mut (*(frag)).frag)) as *mut skb_frag)) as *const skb_frag));
            if ((off) < (frag_size)) {
                let mut p: *mut page = skb_frag_page((((((&raw mut (*(frag)).frag)) as *mut skb_frag)) as *const skb_frag));
                let mut page_off: u32 = skb_frag_off((((((&raw mut (*(frag)).frag)) as *mut skb_frag)) as *const skb_frag));
                let mut copy_len: u32 = { let mut __UNIQUE_ID_x__1025: u32 = len;
let mut __UNIQUE_ID_y__1026: u32 = ((frag_size).wrapping_sub(off));
(if ((__UNIQUE_ID_x__1025) < (__UNIQUE_ID_y__1026)) { __UNIQUE_ID_x__1025 } else { __UNIQUE_ID_y__1026 }) };
                rc = rmnet_frag_descriptor_add_frag(to, p, ((page_off).wrapping_add(off)), copy_len);
                if ((rc) < ((0 as i32))) {
                    return rc;
                }
                { let __old = len; let __nv = __old.wrapping_sub(copy_len); len = __nv; __nv };
                off = (0 as u32);
            } else {
                { let __old = off; let __nv = __old.wrapping_sub(frag_size); off = __nv; __nv };
            }
        }
    }
    return (0 as i32);
}

// source line 352
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_frag_ipv6_skip_exthdr(mut frag_desc: *mut rmnet_frag_descriptor, mut start: i32, mut nexthdrp: *mut u8, mut frag_offp: *mut u16, mut frag_hdrp: *mut bool) -> i32 {
    let mut nexthdr: u8 = (*(nexthdrp));
    (*(frag_offp)) = (0 as u16);
    (*(frag_hdrp)) = ((0 as i32)) != 0;
    '__kf_loop_1: while ipv6_ext_hdr(nexthdr) {
        let mut hp: *mut ipv6_opt_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipv6_opt_hdr);
        let mut __hp: ipv6_opt_hdr = core::mem::zeroed::<ipv6_opt_hdr>();
        let mut hdrlen: i32 = 0 as i32;
        if ((((nexthdr) as i32)) == ((59 as i32))) {
            return ((22 as i32)).wrapping_neg();
        }
        hp = ((rmnet_frag_header_ptr(frag_desc, ((start) as u32), (((2u64)) as u32), (((((&raw mut (__hp))) as *mut ipv6_opt_hdr)) as *mut core::ffi::c_void))) as *mut ipv6_opt_hdr);
        if (!(!(hp).is_null())) {
            return ((22 as i32)).wrapping_neg();
        }
        if ((((nexthdr) as i32)) == ((44 as i32))) {
            let mut off: u32 = (((2 as u64)) as u32);
            let mut fp: *mut u16 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16);
            let mut __fp: u16 = 0 as u16;
            fp = ((rmnet_frag_header_ptr(frag_desc, ((((start) as u32)).wrapping_add(off)), (((2u64)) as u32), (((((&raw mut (__fp))) as *mut u16)) as *mut core::ffi::c_void))) as *mut u16);
            if (!(!(fp).is_null())) {
                return ((22 as i32)).wrapping_neg();
            }
            (*(frag_offp)) = (*(fp));
            (*(frag_hdrp)) = ((1 as i32)) != 0;
            if (((((((((__fswab16((*(frag_offp)))) as i32)) as u16)) as i32)) & ((!((7 as i32)))))) != 0 {
                break '__kf_loop_1;
            }
            hdrlen = (8 as i32);
        } else {
            if ((((nexthdr) as i32)) == ((51 as i32))) {
                hdrlen = ((((((core::ptr::read_unaligned(((&raw mut (*(hp)).hdrlen)) as *const u8)) as i32)).wrapping_add((2 as i32)))) << (((2 as i32)) as u32));
            } else {
                hdrlen = ((((((core::ptr::read_unaligned(((&raw mut (*(hp)).hdrlen)) as *const u8)) as i32)).wrapping_add((1 as i32)))) << (((3 as i32)) as u32));
            }
        }
        nexthdr = core::ptr::read_unaligned(((&raw mut (*(hp)).nexthdr)) as *const u8);
        { let __old = start; let __nv = __old.wrapping_add(hdrlen); start = __nv; __nv };
    }
    (*(nexthdrp)) = nexthdr;
    return start;
}

// source line 401
unsafe extern "C" fn rmnet_frag_do_flow_control(mut qmap: *mut rmnet_map_header, mut cmd: *mut rmnet_map_control_command, mut port: *mut rmnet_port, mut enable: i32) -> u8 {
    let mut ep: *mut rmnet_endpoint = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_endpoint);
    let mut vnd: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    let mut ip_family: u16 = 0 as u16;
    let mut fc_seq: u16 = 0 as u16;
    let mut qos_id: u32 = 0 as u32;
    let mut mux_id: u8 = 0 as u8;
    let mut r: i32 = 0 as i32;
    mux_id = (*(qmap)).mux_id;
    if ((((mux_id) as i32)) >= ((255 as i32))) {
        return (0 as u8);
    }
    ep = rmnet_get_endpoint(port, mux_id);
    if (!(!(ep).is_null())) {
        return (0 as u8);
    }
    vnd = (*(ep)).egress_dev;
    ip_family = __anon_rec_edcbbbfdc353::__bf_get_ip_family((((&raw mut (*(cmd)).flow_control)) as *const __anon_rec_edcbbbfdc353));
    fc_seq = ((((__fswab16(((*(cmd)).flow_control).flow_control_seq_num)) as i32)) as u16);
    qos_id = __fswab32(((*(cmd)).flow_control).qos_id);
    r = rmnet_vnd_do_flow_control(vnd, enable);
    if (r) != 0 {
        return (((2 as i32)) as u8);
    } else {
        return (((1 as i32)) as u8);
    }
    0 as u8
}

// source line 439
unsafe extern "C" fn rmnet_frag_send_ack(mut qmap: *mut rmnet_map_header, mut r#type: u8, mut cmd: *mut rmnet_map_control_command, mut port: *mut rmnet_port) {
    let mut _cmd: *mut rmnet_map_control_command = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_map_control_command);
    let mut dev: *mut net_device = (*(port)).dev;
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut alloc_len: u16 = ((((((((((__fswab16((*(qmap)).pkt_len)) as i32)) as u16)) as i32)).wrapping_add((64 as i32)))) as u16);
    skb = alloc_skb(((alloc_len) as u32), (2080 as u32));
    if (!(!(skb).is_null())) {
        return;
    }
    skb_reserve(skb, (32 as i32));
    skb_put(skb, ((((((__fswab16((*(qmap)).pkt_len)) as i32)) as u16)) as u32));
    memcpy((((*(skb)).data) as *mut core::ffi::c_void), ((cmd) as *const core::ffi::c_void), ((((((__fswab16((*(qmap)).pkt_len)) as i32)) as u16)) as u64));
    skb_push(skb, (((4u64)) as u32));
    memcpy((((*(skb)).data) as *mut core::ffi::c_void), ((qmap) as *const core::ffi::c_void), (4u64));
    (*(skb)).protocol = (((((((63744 as i32)) as u16)) as i32)) as u16);
    (*(skb)).dev = dev;
    _cmd = rmnet_map_get_cmd_start(skb);
    rmnet_map_control_command::__bf_set_cmd_type(((_cmd) as *mut rmnet_map_control_command), ((((((r#type) as i32)) & ((3 as i32)))) as u8));
    netif_tx_lock(dev);
    (((*((*(dev)).netdev_ops)).ndo_start_xmit).unwrap_unchecked())(skb, dev);
    netif_tx_unlock(dev);
}

// source line 473
unsafe extern "C" fn rmnet_frag_process_pb_ind(mut frag_desc: *mut rmnet_frag_descriptor, mut cmd: *mut rmnet_map_control_command_header, mut port: *mut rmnet_port, mut cmd_len: u16) {
    let mut pbhdr: *mut rmnet_map_pb_ind_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_map_pb_ind_hdr);
    let mut __pbhdr: rmnet_map_pb_ind_hdr = core::mem::zeroed::<rmnet_map_pb_ind_hdr>();
    let mut offset: u32 = (((4u64)) as u32);
    let mut data_format: u32 = 0 as u32;
    let mut is_dl_mark_v2: bool = false;
    if ((((((((cmd_len) as u32)).wrapping_add(offset))) as u64)) < ((28 as u64))) {
        return;
    }
    data_format = (*(port)).data_format;
    is_dl_mark_v2 = (((((data_format) as u64)) & ((536870912 as u64)))) != 0;
    pbhdr = ((rmnet_frag_header_ptr(frag_desc, ((((((offset) as u64)).wrapping_add((8u64)))) as u32), (((16u64)) as u32), (((((&raw mut (__pbhdr))) as *mut rmnet_map_pb_ind_hdr)) as *mut core::ffi::c_void))) as *mut rmnet_map_pb_ind_hdr);
    if (!(!(pbhdr).is_null())) {
        return;
    }
    { let __lp = ((&raw mut ((*(port)).stats).pb_marker_count)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    if is_dl_mark_v2 {
        rmnet_map_pb_ind_notify(port, pbhdr);
        rmnet_mem_pb_ind();
    }
}

// source line 505
unsafe extern "C" fn rmnet_frag_process_flow_start(mut frag_desc: *mut rmnet_frag_descriptor, mut cmd: *mut rmnet_map_control_command_header, mut port: *mut rmnet_port, mut cmd_len: u16) {
    let mut dlhdr: *mut rmnet_map_dl_ind_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_map_dl_ind_hdr);
    let mut __dlhdr: rmnet_map_dl_ind_hdr = core::mem::zeroed::<rmnet_map_dl_ind_hdr>();
    let mut offset: u32 = (((4u64)) as u32);
    let mut data_format: u32 = 0 as u32;
    let mut is_dl_mark_v2: bool = false;
    if ((((((((cmd_len) as u32)).wrapping_add(offset))) as u64)) < ((28 as u64))) {
        return;
    }
    data_format = (*(port)).data_format;
    is_dl_mark_v2 = (((((data_format) as u64)) & ((536870912 as u64)))) != 0;
    dlhdr = ((rmnet_frag_header_ptr(frag_desc, ((((((offset) as u64)).wrapping_add((8u64)))) as u32), (((16u64)) as u32), (((((&raw mut (__dlhdr))) as *mut rmnet_map_dl_ind_hdr)) as *mut core::ffi::c_void))) as *mut rmnet_map_dl_ind_hdr);
    if (!(!(dlhdr).is_null())) {
        return;
    }
    ((*(port)).stats).dl_hdr_last_ep_id = ((rmnet_map_control_command_header::__bf_get_source_id(((cmd) as *const rmnet_map_control_command_header))) as u64);
    ((*(port)).stats).dl_hdr_last_qmap_vers = ((rmnet_map_control_command_header::__bf_get_reserved(((cmd) as *const rmnet_map_control_command_header))) as u64);
    ((*(port)).stats).dl_hdr_last_trans_id = (((*(cmd)).transaction_id) as u64);
    ((*(port)).stats).dl_hdr_last_seq = ((((*(dlhdr)).le).seq) as u64);
    ((*(port)).stats).dl_hdr_last_bytes = ((((*(dlhdr)).le).bytes) as u64);
    ((*(port)).stats).dl_hdr_last_pkts = ((((*(dlhdr)).le).pkts) as u64);
    ((*(port)).stats).dl_hdr_last_flows = ((((*(dlhdr)).le).flows) as u64);
    { let __lp = ((&raw mut ((*(port)).stats).dl_hdr_total_bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*(port)).stats).dl_hdr_last_bytes); *__lp = __nv; __nv };
    { let __lp = ((&raw mut ((*(port)).stats).dl_hdr_total_pkts)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*(port)).stats).dl_hdr_last_pkts); *__lp = __nv; __nv };
    { let __lp = ((&raw mut ((*(port)).stats).dl_hdr_count)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    if is_dl_mark_v2 {
        rmnet_map_dl_hdr_notify_v2(port, dlhdr, cmd);
    }
}

// source line 544
unsafe extern "C" fn rmnet_frag_process_flow_end(mut frag_desc: *mut rmnet_frag_descriptor, mut cmd: *mut rmnet_map_control_command_header, mut port: *mut rmnet_port, mut cmd_len: u16) {
    let mut dltrl: *mut rmnet_map_dl_ind_trl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_map_dl_ind_trl);
    let mut __dltrl: rmnet_map_dl_ind_trl = core::mem::zeroed::<rmnet_map_dl_ind_trl>();
    let mut offset: u32 = (((4u64)) as u32);
    let mut data_format: u32 = 0 as u32;
    let mut is_dl_mark_v2: bool = false;
    if ((((((((cmd_len) as u32)).wrapping_add(offset))) as u64)) < ((16 as u64))) {
        return;
    }
    data_format = (*(port)).data_format;
    is_dl_mark_v2 = (((((data_format) as u64)) & ((536870912 as u64)))) != 0;
    dltrl = ((rmnet_frag_header_ptr(frag_desc, ((((((offset) as u64)).wrapping_add((8u64)))) as u32), (((4u64)) as u32), (((((&raw mut (__dltrl))) as *mut rmnet_map_dl_ind_trl)) as *mut core::ffi::c_void))) as *mut rmnet_map_dl_ind_trl);
    if (!(!(dltrl).is_null())) {
        return;
    }
    ((*(port)).stats).dl_trl_last_seq = (((*(dltrl)).seq_le) as u64);
    { let __lp = ((&raw mut ((*(port)).stats).dl_trl_count)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    if is_dl_mark_v2 {
        rmnet_map_dl_trl_notify_v2(port, dltrl, cmd);
    }
}

// source line 577
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_frag_command(mut frag_desc: *mut rmnet_frag_descriptor, mut qmap: *mut rmnet_map_header, mut port: *mut rmnet_port) {
    let mut cmd: *mut rmnet_map_control_command = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_map_control_command);
    let mut __cmd: rmnet_map_control_command = core::mem::zeroed::<rmnet_map_control_command>();
    let mut rc: u8 = (0 as u8);
    cmd = ((rmnet_frag_header_ptr(frag_desc, (((4u64)) as u32), (((16u64)) as u32), (((((&raw mut (__cmd))) as *mut rmnet_map_control_command)) as *mut core::ffi::c_void))) as *mut rmnet_map_control_command);
    if (!(!(cmd).is_null())) {
        return;
    }
    match (((((*(cmd)).command_name) as i32)) as i128) {
        2 => '__kf_sw_1: {
            rc = rmnet_frag_do_flow_control(qmap, cmd, port, (1 as i32));
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            rc = rmnet_frag_do_flow_control(qmap, cmd, port, (0 as i32));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            rc = (((2 as i32)) as u8);
            break '__kf_sw_1;
        },
    }
    if ((((rc) as i32)) == ((1 as i32))) {
        rmnet_frag_send_ack(qmap, rc, cmd, port);
    }
}

// source line 605
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_frag_flow_command(mut frag_desc: *mut rmnet_frag_descriptor, mut port: *mut rmnet_port, mut pkt_len: u16) -> i32 {
    let mut cmd: *mut rmnet_map_control_command_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_map_control_command_header);
    let mut __cmd: rmnet_map_control_command_header = core::mem::zeroed::<rmnet_map_control_command_header>();
    cmd = ((rmnet_frag_header_ptr(frag_desc, (((4u64)) as u32), (((8u64)) as u32), (((((&raw mut (__cmd))) as *mut rmnet_map_control_command_header)) as *mut core::ffi::c_void))) as *mut rmnet_map_control_command_header);
    if (!(!(cmd).is_null())) {
        return ((1 as i32)).wrapping_neg();
    }
    if (((((*(frag_desc)).priority) == ((((55834 as i32)) as u32)))) && ((((((((*(cmd)).command_name) as i32)) == ((7 as i32)))) || ((((((*(cmd)).command_name) as i32)) == ((8 as i32))))))) {
        return (0 as i32);
    }
    match (((((*(cmd)).command_name) as i32)) as i128) {
        7 => '__kf_sw_1: {
            rmnet_frag_process_flow_start(frag_desc, cmd, port, pkt_len);
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            rmnet_frag_process_flow_end(frag_desc, cmd, port, pkt_len);
            break '__kf_sw_1;
        },
        35 => '__kf_sw_1: {
            rmnet_frag_process_pb_ind(frag_desc, cmd, port, pkt_len);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return (1 as i32);
        },
    }
    return (0 as i32);
}

// source line 641
unsafe extern "C" fn rmnet_frag_deaggregate_one(mut skb: *mut sk_buff, mut port: *mut rmnet_port, mut list: *mut list_head, mut start: u32, mut priority: u32) -> i32 {
    let mut shinfo: *mut skb_shared_info = ((skb_end_pointer(((skb) as *const sk_buff))) as *mut skb_shared_info);
    let mut frag_desc: *mut rmnet_frag_descriptor = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_frag_descriptor);
    let mut maph: *mut rmnet_map_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_map_header);
    let mut __maph: rmnet_map_header = core::mem::zeroed::<rmnet_map_header>();
    let mut frag: *mut skb_frag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut skb_frag);
    let mut start_frag: u32 = 0 as u32;
    let mut offset: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut start_frag_size: u32 = 0 as u32;
    let mut start_frag_off: u32 = 0 as u32;
    let mut pkt_len: u32 = 0 as u32;
    let mut copy_len: u32 = (0 as u32);
    let mut rc: i32 = 0 as i32;
    {
        { { let __v: u32 = (0 as u32); start_frag = __v; __v }; { let __v: u32 = (0 as u32); offset = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = start_frag; let __nv = (__old).wrapping_add(1); start_frag = __nv; __old }; }
            if !(((start_frag) < ((((*(shinfo)).nr_frags) as u32)))) { break '__kf_loop_1; }
            frag = (((((((&raw mut (*(shinfo)).frags)) as *mut skb_frag)).wrapping_offset((start_frag) as isize))) as *mut skb_frag);
            if ((start) < (((skb_frag_size(((frag) as *const skb_frag))).wrapping_add(offset)))) {
                break '__kf_loop_1;
            }
            { let __old = offset; let __nv = __old.wrapping_add(skb_frag_size(((frag) as *const skb_frag))); offset = __nv; __nv };
        }
    }
    if ((start_frag) == ((((*(shinfo)).nr_frags) as u32))) {
        return ((1 as i32)).wrapping_neg();
    }
    start_frag_size = ((skb_frag_size(((frag) as *const skb_frag))).wrapping_sub(((start).wrapping_sub(offset))));
    start_frag_off = ((skb_frag_off(((frag) as *const skb_frag))).wrapping_add(((start).wrapping_sub(offset))));
    if core::hint::likely(((((start_frag_size) as u64)) >= ((4u64)))) {
        maph = (((((skb_frag_address(((frag) as *const skb_frag))) as *mut u8).wrapping_offset((((start).wrapping_sub(offset))) as isize) as *mut core::ffi::c_void)) as *mut rmnet_map_header);
    } else {
        if ((skb_copy_bits(((skb) as *const sk_buff), ((start) as i32), (((((&raw mut (__maph))) as *mut rmnet_map_header)) as *mut core::ffi::c_void), (((4u64)) as i32))) < ((0 as i32))) {
            return ((1 as i32)).wrapping_neg();
        }
        maph = (((&raw mut (__maph))) as *mut rmnet_map_header);
    }
    pkt_len = ((((((__fswab16((*(maph)).pkt_len)) as i32)) as u16)) as u32);
    if (!((pkt_len) != 0)) {
        return ((1 as i32)).wrapping_neg();
    }
    frag_desc = rmnet_get_frag_descriptor(port);
    if (!(!(frag_desc).is_null())) {
        return ((1 as i32)).wrapping_neg();
    }
    (*(frag_desc)).priority = priority;
    { let __old = pkt_len; let __nv = __old.wrapping_add((((4u64)) as u32)); pkt_len = __nv; __nv };
    if ((((*(port)).data_format) & ((4 as u32)))) != 0 {
        { let __old = pkt_len; let __nv = __old.wrapping_add((((8u64)) as u32)); pkt_len = __nv; __nv };
    } else {
        if ((((((((*(port)).data_format) as u64)) & ((48 as u64)))) != 0) && ((!((rmnet_map_header::__bf_get_cd_bit(((maph) as *const rmnet_map_header))) != 0)))) {
            let mut hsize: u32 = (0 as u32);
            let mut r#type: u8 = 0 as u8;
            if core::hint::likely(((((start_frag_size) as u64)) >= ((5 as u64)))) {
                r#type = (*((((maph) as *mut u8)).wrapping_offset(((4u64)) as isize)));
            } else {
                if ((skb_copy_bits(((skb) as *const sk_buff), ((((((start) as u64)).wrapping_add((4u64)))) as i32), (((((&raw mut (r#type))) as *mut u8)) as *mut core::ffi::c_void), (((1u64)) as i32))) < ((0 as i32))) {
                    return ((1 as i32)).wrapping_neg();
                }
            }
            match ((((((((r#type) as i32)) & ((254 as i32)))) >> (((1 as i32)) as u32))) as i128) {
                1 => '__kf_sw_2: {
                    hsize = (((28u64)) as u32);
                    break '__kf_sw_2;
                },
                2 => '__kf_sw_2: {
                    hsize = (((4u64)) as u32);
                    break '__kf_sw_2;
                },
                _ => {}
            }
            { let __old = pkt_len; let __nv = __old.wrapping_add(hsize); pkt_len = __nv; __nv };
        }
    }
    {
        i = start_frag;
        '__kf_loop_3: while ((((pkt_len) > ((0 as u32)))) && (((i) < ((((*(shinfo)).nr_frags) as u32))))) {
            let mut size: u32 = 0 as u32;
            let mut off: u32 = 0 as u32;
            let mut copy: u32 = 0 as u32;
            frag = (((((((&raw mut (*(shinfo)).frags)) as *mut skb_frag)).wrapping_offset((i) as isize))) as *mut skb_frag);
            size = skb_frag_size(((frag) as *const skb_frag));
            off = skb_frag_off(((frag) as *const skb_frag));
            if ((i) == (start_frag)) {
                size = start_frag_size;
                off = start_frag_off;
            }
            copy = { let mut __UNIQUE_ID_x__1030: u32 = size;
let mut __UNIQUE_ID_y__1031: u32 = pkt_len;
(if ((__UNIQUE_ID_x__1030) < (__UNIQUE_ID_y__1031)) { __UNIQUE_ID_x__1030 } else { __UNIQUE_ID_y__1031 }) };
            rc = rmnet_frag_descriptor_add_frag(frag_desc, skb_frag_page(((frag) as *const skb_frag)), off, copy);
            if ((rc) < ((0 as i32))) {
                rmnet_recycle_frag_descriptor(frag_desc, port);
                return ((1 as i32)).wrapping_neg();
            }
            { let __old = pkt_len; let __nv = __old.wrapping_sub(copy); pkt_len = __nv; __nv };
            { let __old = copy_len; let __nv = __old.wrapping_add(copy); copy_len = __nv; __nv };
            if (!((((size).wrapping_sub(copy_len))) != 0)) {
                { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
                copy_len = (0 as u32);
            }
        }
    }
    if (pkt_len) != 0 {
        rmnet_recycle_frag_descriptor(frag_desc, port);
        return ((1 as i32)).wrapping_neg();
    }
    list_add_tail((((&raw mut (*(frag_desc)).list)) as *mut list_head), list);
    return (((*(frag_desc)).len) as i32);
}

// source line 776
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_frag_deaggregate(mut skb: *mut sk_buff, mut port: *mut rmnet_port, mut list: *mut list_head, mut priority: u32) {
    let mut start: u32 = (0 as u32);
    let mut rc: i32 = 0 as i32;
    '__kf_loop_1: while ((start) < ((*(skb)).len)) {
        rc = rmnet_frag_deaggregate_one(skb, port, list, start, priority);
        if ((rc) < ((0 as i32))) {
            return;
        }
        { let __old = start; let __nv = __old.wrapping_add(((rc) as u32)); start = __nv; __nv };
    }
}

// source line 795
unsafe extern "C" fn rmnet_frag_gso_stamp(mut skb: *mut sk_buff, mut frag_desc: *mut rmnet_frag_descriptor) {
    let mut shinfo: *mut skb_shared_info = ((skb_end_pointer(((skb) as *const sk_buff))) as *mut skb_shared_info);
    if (((((*(frag_desc)).trans_proto) as i32)) == ((6 as i32))) {
        (*(shinfo)).gso_type = (((if (((((*(frag_desc)).ip_proto) as i32)) == ((4 as i32))) { (1 as i32) } else { (16 as i32) })) as u32);
    } else {
        (*(shinfo)).gso_type = (((131072 as i32)) as u32);
    }
    (*(shinfo)).gso_size = (*(frag_desc)).gso_size;
    (*(shinfo)).gso_segs = (*(frag_desc)).gso_segs;
}

// source line 813
unsafe extern "C" fn rmnet_frag_partial_csum(mut skb: *mut sk_buff, mut frag_desc: *mut rmnet_frag_descriptor) {
    let mut iph: *mut iphdr = (((*(skb)).data) as *mut iphdr);
    let mut pseudo: u16 = 0 as u16;
    let mut pkt_len: u16 = (((((*(skb)).len).wrapping_sub((((*(frag_desc)).ip_len) as u32)))) as u16);
    if (((((*(frag_desc)).ip_proto) as i32)) == ((4 as i32))) {
        (*(iph)).tot_len = ((((__fswab16((((*(skb)).len) as u16))) as i32)) as u16);
        (*(iph)).check = (0 as u16);
        (*(iph)).check = ip_fast_csum(((iph) as *const core::ffi::c_void), ((iphdr::__bf_get_ihl(((iph) as *const iphdr))) as u32));
        pseudo = (((!(((csum_tcpudp_magic((*(iph)).saddr, (*(iph)).daddr, ((pkt_len) as u32), (*(frag_desc)).trans_proto, (0 as u32))) as i32)))) as u16);
    } else {
        let mut ip6h: *mut ipv6hdr = ((iph) as *mut ipv6hdr);
        (*(ip6h)).payload_len = ((((__fswab16((((((((*(skb)).len) as u64)).wrapping_sub((40u64)))) as u16))) as i32)) as u16);
        pseudo = (((!(((csum_ipv6_magic((((((&raw mut (*(ip6h)).saddr)) as *mut in6_addr)) as *const in6_addr), (((((&raw mut (*(ip6h)).daddr)) as *mut in6_addr)) as *const in6_addr), ((pkt_len) as u32), (*(frag_desc)).trans_proto, (0 as u32))) as i32)))) as u16);
    }
    if (((((*(frag_desc)).trans_proto) as i32)) == ((6 as i32))) {
        let mut tp: *mut tcphdr = (((((iph) as *mut u8)).wrapping_offset(((((*(frag_desc)).ip_len) as i32)) as isize)) as *mut tcphdr);
        (*(tp)).check = pseudo;
        (*(skb)).csum_offset = (((16 as u64)) as u16);
        rmnet_module_hook_perf_tether_ingress(tp, skb);
    } else {
        let mut up: *mut udphdr = (((((iph) as *mut u8)).wrapping_offset(((((*(frag_desc)).ip_len) as i32)) as isize)) as *mut udphdr);
        (*(up)).len = ((((__fswab16(pkt_len)) as i32)) as u16);
        (*(up)).check = pseudo;
        (*(skb)).csum_offset = (((6 as u64)) as u16);
    }
    sk_buff::__bf_set_ip_summed(((skb) as *mut sk_buff), (((3 as i32)) as u8));
    (*(skb)).csum_start = (((((((((((iph) as *mut u8)).wrapping_offset(((((*(frag_desc)).ip_len) as i32)) as isize)) as usize as isize).wrapping_sub(((*(skb)).head) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u16);
}

// source line 859
unsafe extern "C" fn rmnet_descriptor_trace_pfn(mut skb: *mut sk_buff) {
    let mut shinfo: *mut skb_shared_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut skb_shared_info);
    let mut frag_iter: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut rpfn: [u64; 128] = core::mem::zeroed::<[u64; 128]>();
    let mut i: i32 = 0 as i32;
    let mut count: i32 = 0 as i32;
    if (!(trace_print_pfn_enabled())) {
        return;
    }
    shinfo = ((skb_end_pointer(((skb) as *const sk_buff))) as *mut skb_shared_info);
    memset((((((&raw mut (rpfn))) as *mut u64)) as *mut core::ffi::c_void), (0 as i32), (1024u64));
    count = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(shinfo)).nr_frags) as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut (rpfn))) as *mut u64)).wrapping_offset(({ let __a: i32 = { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }; let __b: i32 = (128 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize)) = ((((((((skb_frag_page((((((((((&raw mut (*(shinfo)).frags)) as *mut skb_frag)).wrapping_offset((i) as isize))) as *mut skb_frag)) as *const skb_frag))) as usize as isize).wrapping_sub((((((18446744068340842496 as u64)) as *mut page)).wrapping_offset(((((memstart_addr) >> (((12 as i32)) as u32))) as isize).wrapping_neg())) as usize as isize)) / (core::mem::size_of::<page>().max(1) as isize))) as i64)) as u64);
        }
    }
    {
        frag_iter = (*(((skb_end_pointer(((skb) as *const sk_buff))) as *mut skb_shared_info))).frag_list;
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut sk_buff = (*(frag_iter)).next; frag_iter = __v; __v }; }
            if !(!(frag_iter).is_null()) { break '__kf_loop_2; }
            shinfo = ((skb_end_pointer(((frag_iter) as *const sk_buff))) as *mut skb_shared_info);
            {
                i = (0 as i32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((((*(shinfo)).nr_frags) as i32)))) { break '__kf_loop_3; }
                    (*((((&raw mut (rpfn))) as *mut u64)).wrapping_offset(({ let __a: i32 = { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }; let __b: i32 = (128 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize)) = ((((((((skb_frag_page((((((((((&raw mut (*(shinfo)).frags)) as *mut skb_frag)).wrapping_offset((i) as isize))) as *mut skb_frag)) as *const skb_frag))) as usize as isize).wrapping_sub((((((18446744068340842496 as u64)) as *mut page)).wrapping_offset(((((memstart_addr) >> (((12 as i32)) as u32))) as isize).wrapping_neg())) as usize as isize)) / (core::mem::size_of::<page>().max(1) as isize))) as i64)) as u64);
                }
            }
        }
    }
    trace_print_pfn(skb, (((&raw mut (rpfn))) as *mut u64), count);
}

// source line 889
unsafe extern "C" fn rmnet_alloc_skb(mut frag_desc: *mut rmnet_frag_descriptor, mut port: *mut rmnet_port) -> *mut sk_buff {
    let mut head_skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut current_skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut shinfo: *mut skb_shared_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut skb_shared_info);
    let mut frag: *mut rmnet_fragment = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_fragment);
    let mut tmp: *mut rmnet_fragment = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_fragment);
    let mut cb: *mut rmnet_skb_cb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_skb_cb);
    let mut hdr_len: u16 = 0 as u16;
    let mut p: *mut page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut page);
    let mut frag_size: u32 = 0 as u32;
    let mut iph: *mut iphdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iphdr);
    let mut th: *mut tcphdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tcphdr);
    let mut th__1: *mut tcphdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tcphdr);
    let mut flags: *mut u16 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16);
    let mut check: *mut u16 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16);
    let mut csum: u32 = 0 as u32;
    let mut offset: u32 = 0 as u32;
    let mut pseudo: u16 = 0 as u16;
    let mut iph__2: *mut iphdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iphdr);
    let mut tot_len: u16 = 0 as u16;
    let mut ip6h: *mut ipv6hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipv6hdr);
    let mut saddr: [u8; 48] = core::mem::zeroed::<[u8; 48]>();
    let mut daddr: [u8; 48] = core::mem::zeroed::<[u8; 48]>();
    let mut saddr__3: [u8; 48] = core::mem::zeroed::<[u8; 48]>();
    let mut daddr__4: [u8; 48] = core::mem::zeroed::<[u8; 48]>();
    let mut ip_id: u16 = 0 as u16;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                if (rmnet_frag_descriptor::__bf_get_hdrs_valid(((frag_desc) as *const rmnet_frag_descriptor))) != 0 {
                    hdr_len = (((((((*(frag_desc)).ip_len) as i32)).wrapping_add((((*(frag_desc)).trans_len) as i32)))) as u16);
                    head_skb = alloc_skb(((((((hdr_len) as i32)).wrapping_add((32 as i32)))) as u32), (2080 as u32));
                    if (!(!(head_skb).is_null())) {
                        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
                    }
                    skb_reserve(head_skb, (32 as i32));
                    rmnet_frag_copy_data(frag_desc, (0 as u32), ((hdr_len) as u32), skb_put(head_skb, ((hdr_len) as u32)));
                    skb_reset_network_header(head_skb);
                    if ((*(frag_desc)).trans_len) != 0 {
                        skb_set_transport_header(head_skb, (((*(frag_desc)).ip_len) as i32));
                    }
                    if ((((hdr_len) as u32)) == ((*(frag_desc)).len)) {
                        __kforge_lbl = 5; continue '__kforge_sm;
                    }
                    if (!(!(rmnet_frag_pull(frag_desc, port, ((hdr_len) as u32))).is_null())) {
                        kfree(((head_skb) as *const core::ffi::c_void));
                        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
                    }
                } else {
                    head_skb = alloc_skb((((288 as i32)) as u32), (2080 as u32));
                    if (!(!(head_skb).is_null())) {
                        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
                    }
                    skb_reserve(head_skb, (32 as i32));
                }
                shinfo = ((skb_end_pointer(((head_skb) as *const sk_buff))) as *mut skb_shared_info);
                current_skb = head_skb;
                { { let __v: *mut rmnet_fragment = { {
}
((((((((*((((&raw mut (*(frag_desc)).frags)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_fragment) }; frag = __v; __v }; { let __v: *mut rmnet_fragment = { {
}
(((((((((*(frag)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_fragment) }; tmp = __v; __v } };
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_fcond_0
            1 => {
                if (!((!((list_is_head((((((&raw mut (*(frag)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(frag_desc)).frags)) as *mut list_head)) as *const list_head))) != 0)))) {
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                p = skb_frag_page((((((&raw mut (*(frag)).frag)) as *mut skb_frag)) as *const skb_frag));
                frag_size = skb_frag_size((((((&raw mut (*(frag)).frag)) as *mut skb_frag)) as *const skb_frag));
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: add_frag
            2 => {
                if (((((*(shinfo)).nr_frags) as i32)) < ((17 as i32))) {
                    get_page(p);
                    skb_add_rx_frag(current_skb, (((*(shinfo)).nr_frags) as i32), p, ((skb_frag_off((((((&raw mut (*(frag)).frag)) as *mut skb_frag)) as *const skb_frag))) as i32), ((frag_size) as i32), frag_size);
                    if ((current_skb) != (head_skb)) {
                        { let __lp = ((&raw mut (*(head_skb)).len)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(frag_size); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut (*(head_skb)).data_len)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(frag_size); *__lp = __nv; __nv };
                    }
                } else {
                    skb = alloc_skb((0 as u32), (2080 as u32));
                    if (!(!(skb).is_null())) {
                        __kforge_lbl = 4; continue '__kforge_sm;
                    }
                    if ((current_skb) == (head_skb)) {
                        (*(shinfo)).frag_list = skb;
                    } else {
                        (*(current_skb)).next = skb;
                    }
                    current_skb = skb;
                    shinfo = ((skb_end_pointer(((current_skb) as *const sk_buff))) as *mut skb_shared_info);
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: __kf_fstep_0
            3 => {
                { { let __v: *mut rmnet_fragment = tmp; frag = __v; __v }; { let __v: *mut rmnet_fragment = { {
}
(((((((((*(tmp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_fragment) }; tmp = __v; __v } };
                __kforge_lbl = 1; continue '__kforge_sm;
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: __kf_fend_0
            4 => {
                __kforge_lbl = 5;
                continue '__kforge_sm;
            }
            // label: skip_frags
            5 => {
                (*(head_skb)).dev = (*(frag_desc)).dev;
                rmnet_set_skb_proto(head_skb);
                cb = (((((&raw mut (*(head_skb)).cb)) as *mut u8)) as *mut rmnet_skb_cb);
                (*(cb)).coal_bytes = (*(frag_desc)).coal_bytes;
                (*(cb)).coal_bufsize = (*(frag_desc)).coal_bufsize;
                if (rmnet_frag_descriptor::__bf_get_ip_id_set(((frag_desc) as *const rmnet_frag_descriptor))) != 0 {
                    iph = ((rmnet_map_data_ptr(head_skb)) as *mut iphdr);
                    csum_replace2((((&raw mut (*(iph)).check)) as *mut u16), (*(iph)).id, (*(frag_desc)).ip_id);
                    (*(iph)).id = (*(frag_desc)).ip_id;
                }
                if (rmnet_frag_descriptor::__bf_get_tcp_seq_set(((frag_desc) as *const rmnet_frag_descriptor))) != 0 {
                    th = (((rmnet_map_data_ptr(head_skb)).wrapping_offset(((((*(frag_desc)).ip_len) as i32)) as isize)) as *mut tcphdr);
                    (*(th)).seq = (*(frag_desc)).tcp_seq;
                }
                if (rmnet_frag_descriptor::__bf_get_tcp_flags_set(((frag_desc) as *const rmnet_frag_descriptor))) != 0 {
                    th__1 = (((rmnet_map_data_ptr(head_skb)).wrapping_offset(((((*(frag_desc)).ip_len) as i32)) as isize)) as *mut tcphdr);
                    flags = (((((((((&raw mut (*(((th__1) as *mut tcp_word_hdr))).words)) as *mut u32)).wrapping_offset(((3 as i32)) as isize))) as *mut u32)) as *mut u16);
                    (*(flags)) = (*(frag_desc)).tcp_flags;
                }
                if (((((rmnet_frag_descriptor::__bf_get_csum_valid(((frag_desc) as *const rmnet_frag_descriptor))) as i32)) != 0) && ((((rmnet_frag_descriptor::__bf_get_hdrs_valid(((frag_desc) as *const rmnet_frag_descriptor))) as i32)) != 0)) {
                    rmnet_frag_partial_csum(head_skb, frag_desc);
                } else {
                    if (rmnet_frag_descriptor::__bf_get_csum_valid(((frag_desc) as *const rmnet_frag_descriptor))) != 0 {
                        sk_buff::__bf_set_ip_summed(((head_skb) as *mut sk_buff), (((1 as i32)) as u8));
                    } else {
                        if (((((rmnet_frag_descriptor::__bf_get_hdrs_valid(((frag_desc) as *const rmnet_frag_descriptor))) as i32)) != 0) && ((((((((*(frag_desc)).trans_proto) as i32)) == ((6 as i32)))) || ((((((*(frag_desc)).trans_proto) as i32)) == ((17 as i32))))))) {
                            offset = ((skb_transport_offset(((head_skb) as *const sk_buff))) as u32);
                            if (((((*(frag_desc)).ip_proto) as i32)) == ((4 as i32))) {
                                iph__2 = ip_hdr(((head_skb) as *const sk_buff));
                                tot_len = ((((__fswab16((((*(head_skb)).len) as u16))) as i32)) as u16);
                                csum_replace2((((&raw mut (*(iph__2)).check)) as *mut u16), (*(iph__2)).tot_len, tot_len);
                                (*(iph__2)).tot_len = tot_len;
                                pseudo = (((!(((csum_tcpudp_magic((*(iph__2)).saddr, (*(iph__2)).daddr, (((*(head_skb)).len).wrapping_sub((((*(frag_desc)).ip_len) as u32))), (*(frag_desc)).trans_proto, (0 as u32))) as i32)))) as u16);
                            } else {
                                ip6h = ipv6_hdr(((head_skb) as *const sk_buff));
                                (*(ip6h)).payload_len = ((((__fswab16((((((((*(head_skb)).len) as u64)).wrapping_sub((40u64)))) as u16))) as i32)) as u16);
                                pseudo = (((!(((csum_ipv6_magic((((((&raw mut (*(ip6h)).saddr)) as *mut in6_addr)) as *const in6_addr), (((((&raw mut (*(ip6h)).daddr)) as *mut in6_addr)) as *const in6_addr), (((*(head_skb)).len).wrapping_sub((((*(frag_desc)).ip_len) as u32))), (*(frag_desc)).trans_proto, (0 as u32))) as i32)))) as u16);
                            }
                            if (((((*(frag_desc)).trans_proto) as i32)) == ((6 as i32))) {
                                check = (((&raw mut (*(tcp_hdr(((head_skb) as *const sk_buff)))).check)) as *mut u16);
                            } else {
                                (*(udp_hdr(((head_skb) as *const sk_buff)))).len = ((((__fswab16((((((*(head_skb)).len).wrapping_sub((((*(frag_desc)).ip_len) as u32)))) as u16))) as i32)) as u16);
                                check = (((&raw mut (*(udp_hdr(((head_skb) as *const sk_buff)))).check)) as *mut u16);
                            }
                            (*(check)) = pseudo;
                            csum = skb_checksum(((head_skb) as *const sk_buff), ((offset) as i32), (((((*(head_skb)).len).wrapping_sub(offset))) as i32), (0 as u32));
                            (*(check)) = csum16_add(csum_fold(csum), (((((((256 as i32)) as u16)) as i32)) as u16));
                            sk_buff::__bf_set_ip_summed(((head_skb) as *mut sk_buff), (0 as u8));
                        }
                    }
                }
                if ((*(frag_desc)).hash) != 0 {
                    (*(head_skb)).hash = (*(frag_desc)).hash;
                    sk_buff::__bf_set_sw_hash(((head_skb) as *mut sk_buff), (((1 as i32)) as u8));
                }
                if (rmnet_frag_descriptor::__bf_get_flush_shs(((frag_desc) as *const rmnet_frag_descriptor))) != 0 {
                    (*(cb)).flush_shs = (((1 as i32)) as u8);
                }
                if (((((*(frag_desc)).gso_segs) as i32)) > ((1 as i32))) {
                    rmnet_frag_gso_stamp(head_skb, frag_desc);
                }
                (*(head_skb)).priority = (*(frag_desc)).priority;
                if trace_print_tcp_rx_enabled() {
                    if (((!((rmnet_frag_descriptor::__bf_get_hdrs_valid(((frag_desc) as *const rmnet_frag_descriptor))) != 0))) && ((!(((*(frag_desc)).trans_len) != 0)))) {
                        __kforge_lbl = 6; continue '__kforge_sm;
                    }
                    memset((((((&raw mut (saddr))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((48 as i32)) as u64));
                    memset((((((&raw mut (daddr))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((48 as i32)) as u64));
                    if (((((*(head_skb)).protocol) as i32)) == ((((((((((8 as i32)) as u16)) as i32)) as u16)) as i32))) {
                        if (((((*(ip_hdr(((head_skb) as *const sk_buff)))).protocol) as i32)) != ((6 as i32))) {
                            __kforge_lbl = 6; continue '__kforge_sm;
                        }
                        snprintf((((&raw mut (saddr))) as *mut u8), (((48 as i32)) as u64), ((b"%pI4\0".as_ptr()) as *const u8), (((&raw mut (*(ip_hdr(((head_skb) as *const sk_buff)))).saddr)) as *mut u32));
                        snprintf((((&raw mut (daddr))) as *mut u8), (((48 as i32)) as u64), ((b"%pI4\0".as_ptr()) as *const u8), (((&raw mut (*(ip_hdr(((head_skb) as *const sk_buff)))).daddr)) as *mut u32));
                    }
                    if (((((*(head_skb)).protocol) as i32)) == ((((((((((56710 as i32)) as u16)) as i32)) as u16)) as i32))) {
                        if (((((*(ipv6_hdr(((head_skb) as *const sk_buff)))).nexthdr) as i32)) != ((6 as i32))) {
                            __kforge_lbl = 6; continue '__kforge_sm;
                        }
                        snprintf((((&raw mut (saddr))) as *mut u8), (((48 as i32)) as u64), ((b"%pI6\0".as_ptr()) as *const u8), (((&raw mut (*(ipv6_hdr(((head_skb) as *const sk_buff)))).saddr)) as *mut in6_addr));
                        snprintf((((&raw mut (daddr))) as *mut u8), (((48 as i32)) as u64), ((b"%pI6\0".as_ptr()) as *const u8), (((&raw mut (*(ipv6_hdr(((head_skb) as *const sk_buff)))).daddr)) as *mut in6_addr));
                    }
                    trace_print_tcp_rx(head_skb, (((((&raw mut (saddr))) as *mut u8)) as *const u8), (((((&raw mut (daddr))) as *mut u8)) as *const u8), tcp_hdr(((head_skb) as *const sk_buff)));
                    rmnet_descriptor_trace_pfn(head_skb);
                }
                __kforge_lbl = 6;
                continue '__kforge_sm;
            }
            // label: skip_trace_print_tcp_rx
            6 => {
                if trace_print_udp_rx_enabled() {
                    ip_id = (0 as u16);
                    if (((!((rmnet_frag_descriptor::__bf_get_hdrs_valid(((frag_desc) as *const rmnet_frag_descriptor))) != 0))) && ((!(((*(frag_desc)).trans_len) != 0)))) {
                        __kforge_lbl = 7; continue '__kforge_sm;
                    }
                    memset((((((&raw mut (saddr__3))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((48 as i32)) as u64));
                    memset((((((&raw mut (daddr__4))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((48 as i32)) as u64));
                    if (((((*(head_skb)).protocol) as i32)) == ((((((((((8 as i32)) as u16)) as i32)) as u16)) as i32))) {
                        if (((((*(ip_hdr(((head_skb) as *const sk_buff)))).protocol) as i32)) != ((17 as i32))) {
                            __kforge_lbl = 7; continue '__kforge_sm;
                        }
                        snprintf((((&raw mut (saddr__3))) as *mut u8), (((48 as i32)) as u64), ((b"%pI4\0".as_ptr()) as *const u8), (((&raw mut (*(ip_hdr(((head_skb) as *const sk_buff)))).saddr)) as *mut u32));
                        snprintf((((&raw mut (daddr__4))) as *mut u8), (((48 as i32)) as u64), ((b"%pI4\0".as_ptr()) as *const u8), (((&raw mut (*(ip_hdr(((head_skb) as *const sk_buff)))).daddr)) as *mut u32));
                        ip_id = ((((__fswab16((*(ip_hdr(((head_skb) as *const sk_buff)))).id)) as i32)) as u16);
                    }
                    if (((((*(head_skb)).protocol) as i32)) == ((((((((((56710 as i32)) as u16)) as i32)) as u16)) as i32))) {
                        if (((((*(ipv6_hdr(((head_skb) as *const sk_buff)))).nexthdr) as i32)) != ((17 as i32))) {
                            __kforge_lbl = 7; continue '__kforge_sm;
                        }
                        snprintf((((&raw mut (saddr__3))) as *mut u8), (((48 as i32)) as u64), ((b"%pI6\0".as_ptr()) as *const u8), (((&raw mut (*(ipv6_hdr(((head_skb) as *const sk_buff)))).saddr)) as *mut in6_addr));
                        snprintf((((&raw mut (daddr__4))) as *mut u8), (((48 as i32)) as u64), ((b"%pI6\0".as_ptr()) as *const u8), (((&raw mut (*(ipv6_hdr(((head_skb) as *const sk_buff)))).daddr)) as *mut in6_addr));
                    }
                    trace_print_udp_rx(head_skb, (((((&raw mut (saddr__3))) as *mut u8)) as *const u8), (((((&raw mut (daddr__4))) as *mut u8)) as *const u8), udp_hdr(((head_skb) as *const sk_buff)), ip_id);
                    rmnet_descriptor_trace_pfn(head_skb);
                }
                __kforge_lbl = 7;
                continue '__kforge_sm;
            }
            // label: skip_trace_print_udp_rx
            7 => {
                return head_skb;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff)
}

// source line 1149
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_frag_deliver(mut frag_desc: *mut rmnet_frag_descriptor, mut port: *mut rmnet_port) {
    let mut skb: *mut sk_buff = rmnet_alloc_skb(frag_desc, port);
    if !(skb).is_null() {
        rmnet_deliver_skb(skb, port);
    }
    rmnet_recycle_frag_descriptor(frag_desc, port);
}

// source line 1161
unsafe extern "C" fn __rmnet_frag_segment_data(mut coal_desc: *mut rmnet_frag_descriptor, mut port: *mut rmnet_port, mut list: *mut list_head, mut pkt_id: u8, mut csum_valid: bool) {
    let mut r#priv: *mut rmnet_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_priv);
    let mut new_desc: *mut rmnet_frag_descriptor = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_frag_descriptor);
    let mut dlen: u32 = 0 as u32;
    let mut hlen: u32 = 0 as u32;
    let mut offset: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    let mut th: *mut tcphdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tcphdr);
    let mut __th: tcphdr = core::mem::zeroed::<tcphdr>();
    let mut flag_word: u32 = 0 as u32;
    let mut uh: *mut udphdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut udphdr);
    let mut __uh: udphdr = core::mem::zeroed::<udphdr>();
    let mut iph: *mut iphdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iphdr);
    let mut __iph: iphdr = core::mem::zeroed::<iphdr>();
    '__lbl_recycle: {
        r#priv = ((netdev_priv((((*(coal_desc)).dev) as *const net_device))) as *mut rmnet_priv);
        dlen = (((((((*(coal_desc)).gso_size) as i32)).wrapping_mul((((*(coal_desc)).gso_segs) as i32)))) as u32);
        hlen = (((((((*(coal_desc)).ip_len) as i32)).wrapping_add((((*(coal_desc)).trans_len) as i32)))) as u32);
        offset = ((hlen).wrapping_add((((*(coal_desc)).data_offset) as u32)));
        new_desc = rmnet_get_frag_descriptor(port);
        if (!(!(new_desc).is_null())) {
            return;
        }
        memcpy(((new_desc) as *mut core::ffi::c_void), ((coal_desc) as *const core::ffi::c_void), (88u64));
        INIT_LIST_HEAD((((&raw mut (*(new_desc)).list)) as *mut list_head));
        INIT_LIST_HEAD((((&raw mut (*(new_desc)).frags)) as *mut list_head));
        (*(new_desc)).len = (0 as u32);
        rc = rmnet_frag_descriptor_add_frags_from(new_desc, coal_desc, (0 as u32), hlen);
        if ((rc) < ((0 as i32))) {
            break '__lbl_recycle;
        }
        rc = rmnet_frag_descriptor_add_frags_from(new_desc, coal_desc, offset, dlen);
        if ((rc) < ((0 as i32))) {
            break '__lbl_recycle;
        }
        if (((((*(coal_desc)).trans_proto) as i32)) == ((6 as i32))) {
            th = ((rmnet_frag_header_ptr(coal_desc, (((*(coal_desc)).ip_len) as u32), (((20u64)) as u32), (((((&raw mut (__th))) as *mut tcphdr)) as *mut core::ffi::c_void))) as *mut tcphdr);
            if (!(!(th).is_null())) {
                break '__lbl_recycle;
            }
            rmnet_frag_descriptor::__bf_set_tcp_seq_set(((new_desc) as *mut rmnet_frag_descriptor), (((1 as i32)) as u8));
            (*(new_desc)).tcp_seq = __fswab32(((__fswab32((*(th)).seq)).wrapping_add((((*(coal_desc)).data_offset) as u32))));
            if (((((tcphdr::__bf_get_fin(((th) as *const tcphdr))) as i32)) != 0) || ((((tcphdr::__bf_get_psh(((th) as *const tcphdr))) as i32)) != 0)) {
                if ((((offset).wrapping_add(dlen))) < ((*(coal_desc)).len)) {
                    flag_word = (*((((&raw mut (*(((th) as *mut tcp_word_hdr))).words)) as *mut u32)).wrapping_offset(((3 as i32)) as isize));
                    { let __old = flag_word; let __nv = (__old & ((((!((256 as i32)))) as u32))); flag_word = __nv; __nv };
                    { let __old = flag_word; let __nv = (__old & ((((!((2048 as i32)))) as u32))); flag_word = __nv; __nv };
                    rmnet_frag_descriptor::__bf_set_tcp_flags_set(((new_desc) as *mut rmnet_frag_descriptor), (((1 as i32)) as u8));
                    (*(new_desc)).tcp_flags = (*((((((&raw mut (flag_word))) as *mut u32)) as *mut u16)));
                }
            }
        } else {
            if (((((*(coal_desc)).trans_proto) as i32)) == ((17 as i32))) {
                uh = ((rmnet_frag_header_ptr(coal_desc, (((*(coal_desc)).ip_len) as u32), (((8u64)) as u32), (((((&raw mut (__uh))) as *mut udphdr)) as *mut core::ffi::c_void))) as *mut udphdr);
                if (!(!(uh).is_null())) {
                    break '__lbl_recycle;
                }
                if (((((((*(coal_desc)).ip_proto) as i32)) == ((4 as i32)))) && ((!(((*(uh)).check) != 0)))) {
                    csum_valid = ((1 as i32)) != 0;
                }
            }
        }
        if (((((*(coal_desc)).ip_proto) as i32)) == ((4 as i32))) {
            iph = ((rmnet_frag_header_ptr(coal_desc, (0 as u32), (((20u64)) as u32), (((((&raw mut (__iph))) as *mut iphdr)) as *mut core::ffi::c_void))) as *mut iphdr);
            if (!(!(iph).is_null())) {
                break '__lbl_recycle;
            }
            rmnet_frag_descriptor::__bf_set_ip_id_set(((new_desc) as *mut rmnet_frag_descriptor), (((1 as i32)) as u8));
            (*(new_desc)).ip_id = ((((__fswab16(((((((((((__fswab16((*(iph)).id)) as i32)) as u16)) as i32)).wrapping_add((((*(coal_desc)).pkt_id) as i32)))) as u16))) as i32)) as u16);
        }
        rmnet_frag_descriptor::__bf_set_csum_valid(((new_desc) as *mut rmnet_frag_descriptor), ((csum_valid) as u8));
        { let __lp = ((&raw mut (((*(r#priv)).stats).coal).coal_reconstruct)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        rmnet_common_coal_stat((*(r#priv)).mux_id, (((1 as i32)) as u32));
        { let __lp = ((&raw mut (*(coal_desc)).data_offset)) as *mut u16; let __old = *__lp; let __nv = __old.wrapping_add(((dlen) as u16)); *__lp = __nv; __nv };
        (*(coal_desc)).pkt_id = ((((((pkt_id) as i32)).wrapping_add((1 as i32)))) as u8);
        (*(coal_desc)).gso_segs = (0 as u16);
        (*(coal_desc)).coal_bytes = (0 as u32);
        (*(coal_desc)).coal_bufsize = (0 as u32);
        list_add_tail((((&raw mut (*(new_desc)).list)) as *mut list_head), list);
        return;
    } // label: recycle
    rmnet_recycle_frag_descriptor(new_desc, port);
}

// source line 1269
unsafe extern "C" fn rmnet_frag_validate_csum(mut frag_desc: *mut rmnet_frag_descriptor) -> bool {
    let mut data: *mut u8 = ((rmnet_frag_data_ptr(frag_desc)) as *mut u8);
    let mut datagram_len: u32 = 0 as u32;
    let mut csum: u32 = 0 as u32;
    let mut pseudo: u16 = 0 as u16;
    if core::hint::unlikely((!(!(data).is_null()))) {
        return ((0 as i32)) != 0;
    }
    datagram_len = (((*(frag_desc)).len).wrapping_sub((((*(frag_desc)).ip_len) as u32)));
    if (((((*(frag_desc)).ip_proto) as i32)) == ((4 as i32))) {
        let mut iph: *mut iphdr = ((data) as *mut iphdr);
        pseudo = (((!(((csum_tcpudp_magic((*(iph)).saddr, (*(iph)).daddr, datagram_len, (*(frag_desc)).trans_proto, (0 as u32))) as i32)))) as u16);
    } else {
        let mut ip6h: *mut ipv6hdr = ((data) as *mut ipv6hdr);
        pseudo = (((!(((csum_ipv6_magic((((((&raw mut (*(ip6h)).saddr)) as *mut in6_addr)) as *const in6_addr), (((((&raw mut (*(ip6h)).daddr)) as *mut in6_addr)) as *const in6_addr), datagram_len, (*(frag_desc)).trans_proto, (0 as u32))) as i32)))) as u16);
    }
    csum = csum_partial((((data).wrapping_offset(((((*(frag_desc)).ip_len) as i32)) as isize)) as *const core::ffi::c_void), ((datagram_len) as i32), csum_unfold(pseudo));
    return (!((csum_fold(csum)) != 0));
}

// source line 1305
unsafe extern "C" fn rmnet_frag_segment_coal_data(mut coal_desc: *mut rmnet_frag_descriptor, mut nlo_err_mask: u64, mut port: *mut rmnet_port, mut list: *mut list_head) {
    let mut r#priv: *mut rmnet_priv = ((netdev_priv((((*(coal_desc)).dev) as *const net_device))) as *mut rmnet_priv);
    let mut coal_hdr: rmnet_map_v5_coal_header = core::mem::zeroed::<rmnet_map_v5_coal_header>();
    let mut frag: *mut rmnet_fragment = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_fragment);
    let mut version: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut pkt_len: u16 = 0 as u16;
    let mut pkt: u8 = 0 as u8;
    let mut total_pkt: u8 = (0 as u8);
    let mut nlo: u8 = 0 as u8;
    let mut total_data_len: u32 = (0 as u32);
    let mut hlen: u32 = 0 as u32;
    let mut gro: bool = ((((*((*(coal_desc)).dev)).features) & ((36028797018963968 as u64)))) != 0;
    let mut zero_csum: bool = ((0 as i32)) != 0;
    if ((rmnet_frag_copy_data(coal_desc, (((4u64)) as u32), (((28u64)) as u32), (((((&raw mut (coal_hdr))) as *mut rmnet_map_v5_coal_header)) as *mut core::ffi::c_void))) < ((0 as i32))) {
        return;
    }
    if (!(!(rmnet_frag_pull(coal_desc, port, (((32 as u64)) as u32))).is_null())) {
        return;
    }
    version = ((rmnet_frag_data_ptr(coal_desc)) as *mut u8);
    if core::hint::unlikely((!(!(version).is_null()))) {
        return;
    }
    if (((((((*(version))) as i32)) & ((240 as i32)))) == ((64 as i32))) {
        let mut iph: *mut iphdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iphdr);
        let mut __iph: iphdr = core::mem::zeroed::<iphdr>();
        iph = ((rmnet_frag_header_ptr(coal_desc, (0 as u32), (((20u64)) as u32), (((((&raw mut (__iph))) as *mut iphdr)) as *mut core::ffi::c_void))) as *mut iphdr);
        if (!(!(iph).is_null())) {
            return;
        }
        (*(coal_desc)).ip_proto = (((4 as i32)) as u8);
        (*(coal_desc)).ip_len = ((((((iphdr::__bf_get_ihl(((iph) as *const iphdr))) as i32)).wrapping_mul((4 as i32)))) as u16);
        (*(coal_desc)).trans_proto = (*(iph)).protocol;
        if (((((((*(coal_desc)).ip_len) as u64)) < ((20u64)))) || ((((*(coal_desc)).len) < ((((*(coal_desc)).ip_len) as u32))))) {
            { let __lp = ((&raw mut (((*(r#priv)).stats).coal).coal_ip_invalid)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            return;
        }
        if ((((iphdr::__bf_get_ihl(((iph) as *const iphdr))) as i32)) != ((5 as i32))) {
            gro = ((0 as i32)) != 0;
        }
    } else {
        if (((((((*(version))) as i32)) & ((240 as i32)))) == ((96 as i32))) {
            let mut ip6h: *mut ipv6hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipv6hdr);
            let mut __ip6h: ipv6hdr = core::mem::zeroed::<ipv6hdr>();
            let mut ip_len: i32 = 0 as i32;
            let mut frag_off: u16 = 0 as u16;
            let mut frag_hdr: bool = false;
            let mut protocol: u8 = 0 as u8;
            ip6h = ((rmnet_frag_header_ptr(coal_desc, (0 as u32), (((40u64)) as u32), (((((&raw mut (__ip6h))) as *mut ipv6hdr)) as *mut core::ffi::c_void))) as *mut ipv6hdr);
            if (!(!(ip6h).is_null())) {
                return;
            }
            (*(coal_desc)).ip_proto = (((6 as i32)) as u8);
            protocol = (*(ip6h)).nexthdr;
            ip_len = rmnet_frag_ipv6_skip_exthdr(coal_desc, (((40u64)) as i32), (((&raw mut (protocol))) as *mut u8), (((&raw mut (frag_off))) as *mut u16), (((&raw mut (frag_hdr))) as *mut bool));
            (*(coal_desc)).trans_proto = protocol;
            if ((((ip_len) < ((0 as i32)))) || ((((frag_off) as i32)) != 0)) {
                { let __lp = ((&raw mut (((*(r#priv)).stats).coal).coal_ip_invalid)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                return;
            }
            if frag_hdr {
                gro = ((0 as i32)) != 0;
            }
            (*(coal_desc)).ip_len = ((ip_len) as u16);
            if (((((*(coal_desc)).ip_len) as u64)) > ((40u64))) {
                gro = ((0 as i32)) != 0;
            }
        } else {
            { let __lp = ((&raw mut (((*(r#priv)).stats).coal).coal_ip_invalid)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            return;
        }
    }
    if (((((*(coal_desc)).trans_proto) as i32)) == ((6 as i32))) {
        let mut th: *mut tcphdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tcphdr);
        let mut __th: tcphdr = core::mem::zeroed::<tcphdr>();
        th = ((rmnet_frag_header_ptr(coal_desc, (((*(coal_desc)).ip_len) as u32), (((20u64)) as u32), (((((&raw mut (__th))) as *mut tcphdr)) as *mut core::ffi::c_void))) as *mut tcphdr);
        if (!(!(th).is_null())) {
            return;
        }
        (*(coal_desc)).trans_len = ((((((tcphdr::__bf_get_doff(((th) as *const tcphdr))) as i32)).wrapping_mul((4 as i32)))) as u16);
        if (((((((*(coal_desc)).trans_len) as u64)) < ((20u64)))) || ((((*(coal_desc)).len) < ((((((((*(coal_desc)).ip_len) as i32)).wrapping_add((((*(coal_desc)).trans_len) as i32)))) as u32))))) {
            { let __lp = ((&raw mut (((*(r#priv)).stats).coal).coal_trans_invalid)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            return;
        }
        { let __lp = ((&raw mut (((*(r#priv)).stats).coal).coal_tcp)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        { let __lp = ((&raw mut (((*(r#priv)).stats).coal).coal_tcp_bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(coal_desc)).len) as u64)); *__lp = __nv; __nv };
        if (((((*(coal_desc)).ip_proto) as i32)) == ((4 as i32))) {
            rmnet_coal_stat((*(r#priv)).mux_id, rmnet_map_v5_coal_header::__bf_get_virtual_channel_id((((&raw mut (coal_hdr))) as *const rmnet_map_v5_coal_header)), (((*(coal_desc)).len) as u64), (0 as u32));
        } else {
            rmnet_coal_stat((*(r#priv)).mux_id, rmnet_map_v5_coal_header::__bf_get_virtual_channel_id((((&raw mut (coal_hdr))) as *const rmnet_map_v5_coal_header)), (((*(coal_desc)).len) as u64), (((2 as i32)) as u32));
        }
    } else {
        if (((((*(coal_desc)).trans_proto) as i32)) == ((17 as i32))) {
            let mut uh: *mut udphdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut udphdr);
            let mut __uh: udphdr = core::mem::zeroed::<udphdr>();
            uh = ((rmnet_frag_header_ptr(coal_desc, (((*(coal_desc)).ip_len) as u32), (((8u64)) as u32), (((((&raw mut (__uh))) as *mut udphdr)) as *mut core::ffi::c_void))) as *mut udphdr);
            if (!(!(uh).is_null())) {
                return;
            }
            (*(coal_desc)).trans_len = (((8u64)) as u16);
            { let __lp = ((&raw mut (((*(r#priv)).stats).coal).coal_udp)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            { let __lp = ((&raw mut (((*(r#priv)).stats).coal).coal_udp_bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(coal_desc)).len) as u64)); *__lp = __nv; __nv };
            if (((((((*(coal_desc)).ip_proto) as i32)) == ((4 as i32)))) && ((!(((*(uh)).check) != 0)))) {
                zero_csum = ((1 as i32)) != 0;
            }
            if (((((*(coal_desc)).ip_proto) as i32)) == ((4 as i32))) {
                rmnet_coal_stat((*(r#priv)).mux_id, rmnet_map_v5_coal_header::__bf_get_virtual_channel_id((((&raw mut (coal_hdr))) as *const rmnet_map_v5_coal_header)), (((*(coal_desc)).len) as u64), (((1 as i32)) as u32));
            } else {
                rmnet_coal_stat((*(r#priv)).mux_id, rmnet_map_v5_coal_header::__bf_get_virtual_channel_id((((&raw mut (coal_hdr))) as *const rmnet_map_v5_coal_header)), (((*(coal_desc)).len) as u64), (((3 as i32)) as u32));
            }
        } else {
            { let __lp = ((&raw mut (((*(r#priv)).stats).coal).coal_trans_invalid)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            return;
        }
    }
    rmnet_frag_descriptor::__bf_set_hdrs_valid(((coal_desc) as *mut rmnet_frag_descriptor), (((1 as i32)) as u8));
    (*(coal_desc)).coal_bytes = (*(coal_desc)).len;
    {
        frag = { {
}
((((((((*((((&raw mut (*(coal_desc)).frags)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_fragment) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut rmnet_fragment = { {
}
(((((((((*(frag)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_fragment) }; frag = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(frag)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(coal_desc)).frags)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            { let __lp = ((&raw mut (*(coal_desc)).coal_bufsize)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((page_size(((skb_frag_page((((((&raw mut (*(frag)).frag)) as *mut skb_frag)) as *const skb_frag))) as *const page))) as u32)); *__lp = __nv; __nv };
        }
    }
    if (((((rmnet_map_v5_csum_buggy((((&raw mut (coal_hdr))) as *mut rmnet_map_v5_coal_header))) as i32)) != 0) && ((!(zero_csum)))) {
        let mut buggy_pkt_len: u16 = ((((__fswab16(((*((((&raw mut (coal_hdr).nl_pairs)) as *mut rmnet_map_v5_nl_pair)).wrapping_offset(((0 as i32)) as isize))).pkt_len)) as i32)) as u16);
        let mut buggy_hlen: u32 = (((((((*(coal_desc)).ip_len) as i32)).wrapping_add((((*(coal_desc)).trans_len) as i32)))) as u32);
        if ((((((buggy_hlen) > ((*(coal_desc)).len))) || (((((buggy_pkt_len) as u32)) <= (buggy_hlen))))) || (((((buggy_pkt_len) as u32)) > ((*(coal_desc)).len)))) {
            { let __lp = ((&raw mut (((*(r#priv)).stats).coal).coal_hdr_pkt_err)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            return;
        }
        if rmnet_frag_validate_csum(coal_desc) {
            rmnet_frag_descriptor::__bf_set_csum_valid(((coal_desc) as *mut rmnet_frag_descriptor), (((1 as i32)) as u8));
        }
        (*(coal_desc)).gso_size = ((((((buggy_pkt_len) as u32)).wrapping_sub(buggy_hlen))) as u16);
        (*(coal_desc)).gso_segs = ((((*((((&raw mut (coal_hdr).nl_pairs)) as *mut rmnet_map_v5_nl_pair)).wrapping_offset(((0 as i32)) as isize))).num_packets) as u16);
        list_add_tail((((&raw mut (*(coal_desc)).list)) as *mut list_head), list);
        return;
    }
    if (((((((gro) as i32)) != 0) && (((((rmnet_map_v5_coal_header::__bf_get_num_nlos((((&raw mut (coal_hdr))) as *const rmnet_map_v5_coal_header))) as i32)) == ((1 as i32)))))) && ((((rmnet_map_v5_coal_header::__bf_get_csum_valid((((&raw mut (coal_hdr))) as *const rmnet_map_v5_coal_header))) as i32)) != 0)) {
        let mut gro_pkt_len: u16 = ((((__fswab16(((*((((&raw mut (coal_hdr).nl_pairs)) as *mut rmnet_map_v5_nl_pair)).wrapping_offset(((0 as i32)) as isize))).pkt_len)) as i32)) as u16);
        let mut gro_hlen: u32 = (((((((*(coal_desc)).ip_len) as i32)).wrapping_add((((*(coal_desc)).trans_len) as i32)))) as u32);
        if ((((((gro_pkt_len) as u32)) <= (gro_hlen))) || (((((gro_hlen).wrapping_add(((((((gro_pkt_len) as u32)).wrapping_sub(gro_hlen))).wrapping_mul(((((*((((&raw mut (coal_hdr).nl_pairs)) as *mut rmnet_map_v5_nl_pair)).wrapping_offset(((0 as i32)) as isize))).num_packets) as u32)))))) > ((*(coal_desc)).len)))) {
            { let __lp = ((&raw mut (((*(r#priv)).stats).coal).coal_hdr_pkt_err)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            return;
        }
        rmnet_frag_descriptor::__bf_set_csum_valid(((coal_desc) as *mut rmnet_frag_descriptor), (((1 as i32)) as u8));
        (*(coal_desc)).gso_size = ((((((gro_pkt_len) as u32)).wrapping_sub(gro_hlen))) as u16);
        (*(coal_desc)).gso_segs = ((((*((((&raw mut (coal_hdr).nl_pairs)) as *mut rmnet_map_v5_nl_pair)).wrapping_offset(((0 as i32)) as isize))).num_packets) as u16);
        list_add_tail((((&raw mut (*(coal_desc)).list)) as *mut list_head), list);
        return;
    }
    hlen = (((((((*(coal_desc)).ip_len) as i32)).wrapping_add((((*(coal_desc)).trans_len) as i32)))) as u32);
    {
        nlo = (0 as u8);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = nlo; let __nv = (__old).wrapping_add(1); nlo = __nv; __old }; }
            if !(((((nlo) as i32)) < (((rmnet_map_v5_coal_header::__bf_get_num_nlos((((&raw mut (coal_hdr))) as *const rmnet_map_v5_coal_header))) as i32)))) { break '__kf_loop_2; }
            let mut num_packets: u8 = ((*((((&raw mut (coal_hdr).nl_pairs)) as *mut rmnet_map_v5_nl_pair)).wrapping_offset((nlo) as isize))).num_packets;
            if (!((num_packets) != 0)) {
                continue '__kf_loop_2;
            }
            pkt_len = ((((__fswab16(((*((((&raw mut (coal_hdr).nl_pairs)) as *mut rmnet_map_v5_nl_pair)).wrapping_offset((nlo) as isize))).pkt_len)) as i32)) as u16);
            if ((((pkt_len) as u32)) <= (hlen)) {
                { let __lp = ((&raw mut (((*(r#priv)).stats).coal).coal_hdr_pkt_err)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                return;
            }
            { let __old = pkt_len; let __nv = __old.wrapping_sub(((hlen) as u16)); pkt_len = __nv; __nv };
            { let __old = total_data_len; let __nv = __old.wrapping_add(((((pkt_len) as u32)).wrapping_mul(((num_packets) as u32)))); total_data_len = __nv; __nv };
            if ((((hlen).wrapping_add(total_data_len))) > ((*(coal_desc)).len)) {
                { let __lp = ((&raw mut (((*(r#priv)).stats).coal).coal_hdr_pkt_err)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                return;
            }
        }
    }
    {
        nlo = (0 as u8);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = nlo; let __nv = (__old).wrapping_add(1); nlo = __nv; __old }; }
            if !(((((nlo) as i32)) < (((rmnet_map_v5_coal_header::__bf_get_num_nlos((((&raw mut (coal_hdr))) as *const rmnet_map_v5_coal_header))) as i32)))) { break '__kf_loop_3; }
            pkt_len = ((((((((((__fswab16(((*((((&raw mut (coal_hdr).nl_pairs)) as *mut rmnet_map_v5_nl_pair)).wrapping_offset((nlo) as isize))).pkt_len)) as i32)) as u16)) as u32)).wrapping_sub(hlen))) as u16);
            (*(coal_desc)).gso_size = pkt_len;
            {
                pkt = (0 as u8);
                let mut __kf_first_4: bool = true;
                '__kf_loop_4: loop {
                    if __kf_first_4 { __kf_first_4 = false; } else { { { { let __old = pkt; let __nv = (__old).wrapping_add(1); pkt = __nv; __old }; { let __old = total_pkt; let __nv = (__old).wrapping_add(1); total_pkt = __nv; __old } }; { let __old = nlo_err_mask; let __nv = (__old >> (((1 as i32)) as u32)); nlo_err_mask = __nv; __nv } }; }
                    if !(((((pkt) as i32)) < (((((*((((&raw mut (coal_hdr).nl_pairs)) as *mut rmnet_map_v5_nl_pair)).wrapping_offset((nlo) as isize))).num_packets) as i32)))) { break '__kf_loop_4; }
                    let mut csum_err: bool = (((nlo_err_mask) & ((((1 as i32)) as u64)))) != 0;
                    if (!(gro)) {
                        (*(coal_desc)).gso_segs = (((1 as i32)) as u16);
                        if csum_err {
                            { let __lp = ((&raw mut (((*(r#priv)).stats).coal).coal_csum_err)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                            rmnet_common_coal_stat((*(r#priv)).mux_id, (0 as u32));
                        }
                        __rmnet_frag_segment_data(coal_desc, port, list, total_pkt, (!(csum_err)));
                        continue '__kf_loop_4;
                    }
                    if csum_err {
                        { let __lp = ((&raw mut (((*(r#priv)).stats).coal).coal_csum_err)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                        rmnet_common_coal_stat((*(r#priv)).mux_id, (0 as u32));
                        if ((*(coal_desc)).gso_segs) != 0 {
                            __rmnet_frag_segment_data(coal_desc, port, list, total_pkt, ((1 as i32)) != 0);
                        }
                        (*(coal_desc)).gso_segs = (((1 as i32)) as u16);
                        __rmnet_frag_segment_data(coal_desc, port, list, total_pkt, ((0 as i32)) != 0);
                    } else {
                        { let __lp = ((&raw mut (*(coal_desc)).gso_segs)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    }
                }
            }
            if ((*(coal_desc)).gso_segs) != 0 {
                __rmnet_frag_segment_data(coal_desc, port, list, total_pkt, ((1 as i32)) != 0);
            }
        }
    }
}

// source line 1612
unsafe extern "C" fn rmnet_frag_data_log_close_stats(mut r#priv: *mut rmnet_priv, mut r#type: u8, mut code: u8) {
    let mut stats: *mut rmnet_coal_close_stats = (((&raw mut (((*(r#priv)).stats).coal).close)) as *mut rmnet_coal_close_stats);
    match ((((r#type) as i32)) as i128) {
        0 => '__kf_sw_1: {
            { let __lp = ((&raw mut (*(stats)).non_coal)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            rmnet_common_coal_stat((*(r#priv)).mux_id, (((2 as i32)) as u32));
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            { let __lp = ((&raw mut (*(stats)).ip_miss)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            rmnet_common_coal_stat((*(r#priv)).mux_id, (((3 as i32)) as u32));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            { let __lp = ((&raw mut (*(stats)).trans_miss)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            rmnet_common_coal_stat((*(r#priv)).mux_id, (((4 as i32)) as u32));
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            match ((((code) as i32)) as i128) {
                0 => '__kf_sw_2: {
                    { let __lp = ((&raw mut (*(stats)).hw_nl)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    rmnet_common_coal_stat((*(r#priv)).mux_id, (((5 as i32)) as u32));
                    break '__kf_sw_2;
                },
                1 => '__kf_sw_2: {
                    { let __lp = ((&raw mut (*(stats)).hw_pkt)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    rmnet_common_coal_stat((*(r#priv)).mux_id, (((6 as i32)) as u32));
                    break '__kf_sw_2;
                },
                2 => '__kf_sw_2: {
                    { let __lp = ((&raw mut (*(stats)).hw_byte)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    rmnet_common_coal_stat((*(r#priv)).mux_id, (((7 as i32)) as u32));
                    break '__kf_sw_2;
                },
                3 => '__kf_sw_2: {
                    { let __lp = ((&raw mut (*(stats)).hw_time)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    rmnet_common_coal_stat((*(r#priv)).mux_id, (((8 as i32)) as u32));
                    break '__kf_sw_2;
                },
                4 => '__kf_sw_2: {
                    { let __lp = ((&raw mut (*(stats)).hw_evict)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    rmnet_common_coal_stat((*(r#priv)).mux_id, (((9 as i32)) as u32));
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    break '__kf_sw_2;
                },
            }
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            { let __lp = ((&raw mut (*(stats)).coal)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            rmnet_common_coal_stat((*(r#priv)).mux_id, (((10 as i32)) as u32));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
}

// source line 1670
unsafe extern "C" fn rmnet_frag_data_check_coal_header(mut frag_desc: *mut rmnet_frag_descriptor, mut nlo_err_mask: *mut u64) -> i32 {
    let mut coal_hdr: *mut rmnet_map_v5_coal_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_map_v5_coal_header);
    let mut __coal_hdr: rmnet_map_v5_coal_header = core::mem::zeroed::<rmnet_map_v5_coal_header>();
    let mut r#priv: *mut rmnet_priv = ((netdev_priv((((*(frag_desc)).dev) as *const net_device))) as *mut rmnet_priv);
    let mut mask: u64 = (0 as u64);
    let mut i: i32 = 0 as i32;
    let mut veid: u8 = 0 as u8;
    let mut pkts: u8 = (0 as u8);
    coal_hdr = ((rmnet_frag_header_ptr(frag_desc, (((4u64)) as u32), (((28u64)) as u32), (((((&raw mut (__coal_hdr))) as *mut rmnet_map_v5_coal_header)) as *mut core::ffi::c_void))) as *mut rmnet_map_v5_coal_header);
    if (!(!(coal_hdr).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    veid = rmnet_map_v5_coal_header::__bf_get_virtual_channel_id(((coal_hdr) as *const rmnet_map_v5_coal_header));
    if ((((((rmnet_map_v5_coal_header::__bf_get_num_nlos(((coal_hdr) as *const rmnet_map_v5_coal_header))) as i32)) == ((0 as i32)))) || (((((rmnet_map_v5_coal_header::__bf_get_num_nlos(((coal_hdr) as *const rmnet_map_v5_coal_header))) as i32)) > ((6 as i32))))) {
        { let __lp = ((&raw mut (((*(r#priv)).stats).coal).coal_hdr_nlo_err)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((6 as i32)))) { break '__kf_loop_1; }
            let mut err: u8 = ((*((((&raw mut (*(coal_hdr)).nl_pairs)) as *mut rmnet_map_v5_nl_pair)).wrapping_offset((i) as isize))).csum_error_bitmap;
            let mut pkt: u8 = ((*((((&raw mut (*(coal_hdr)).nl_pairs)) as *mut rmnet_map_v5_nl_pair)).wrapping_offset((i) as isize))).num_packets;
            { let __old = mask; let __nv = (__old | (((((err) as u64)) << (((((8 as i32)).wrapping_mul(i))) as u32)))); mask = __nv; __nv };
            { let __old = pkts; let __nv = __old.wrapping_add(((((pkt) as i32)) as u8)); pkts = __nv; __nv };
            if ((((pkts) as i32)) > ((48 as i32))) {
                { let __lp = ((&raw mut (((*(r#priv)).stats).coal).coal_hdr_pkt_err)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                return ((22 as i32)).wrapping_neg();
            }
        }
    }
    { let __lp = ((&raw mut (((*(r#priv)).stats).coal).coal_pkts)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((pkts) as u64)); *__lp = __nv; __nv };
    rmnet_frag_data_log_close_stats(r#priv, rmnet_map_v5_coal_header::__bf_get_close_type(((coal_hdr) as *const rmnet_map_v5_coal_header)), rmnet_map_v5_coal_header::__bf_get_close_value(((coal_hdr) as *const rmnet_map_v5_coal_header)));
    if ((((veid) as i32)) < ((16 as i32))) {
        { let __lp = ((((((&raw mut (((*(r#priv)).stats).coal).coal_veid)) as *mut u64)).wrapping_offset((veid) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    (*(nlo_err_mask)) = mask;
    return (0 as i32);
}

// source line 1725
unsafe extern "C" fn rmnet_frag_checksum_pkt(mut frag_desc: *mut rmnet_frag_descriptor) -> i32 {
    let mut r#priv: *mut rmnet_priv = ((netdev_priv((((*(frag_desc)).dev) as *const net_device))) as *mut rmnet_priv);
    let mut frag: *mut rmnet_fragment = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_fragment);
    let mut offset: i32 = (((8 as u64)) as i32);
    let mut version: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut __version: u8 = 0 as u8;
    let mut csum: u32 = 0 as u32;
    let mut csum_len: u16 = 0 as u16;
    version = ((rmnet_frag_header_ptr(frag_desc, ((offset) as u32), (((1u64)) as u32), (((((&raw mut (__version))) as *mut u8)) as *mut core::ffi::c_void))) as *mut u8);
    if (!(!(version).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if (((((((*(version))) as i32)) & ((240 as i32)))) == ((64 as i32))) {
        let mut iph: *mut iphdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iphdr);
        let mut __iph: [u8; 60] = core::mem::zeroed::<[u8; 60]>();
        (*(frag_desc)).ip_len = (((((((((*(version))) as i32)) & ((15 as i32)))).wrapping_mul((4 as i32)))) as u16);
        iph = ((rmnet_frag_header_ptr(frag_desc, ((offset) as u32), (((*(frag_desc)).ip_len) as u32), (((((&raw mut (__iph))) as *mut u8)) as *mut core::ffi::c_void))) as *mut iphdr);
        if (((!(!(iph).is_null()))) || ((((ip_is_fragment(((iph) as *const iphdr))) as i32)) != 0)) {
            return ((22 as i32)).wrapping_neg();
        }
        csum_len = ((((__fswab16((*(iph)).tot_len)) as i32)) as u16);
        if ((((csum_len) as u32)) > ((((*(frag_desc)).len).wrapping_sub(((offset) as u32))))) {
            return ((22 as i32)).wrapping_neg();
        }
        { let __old = csum_len; let __nv = __old.wrapping_sub((((((*(frag_desc)).ip_len) as i32)) as u16)); csum_len = __nv; __nv };
        if (ip_fast_csum(((((iph) as *mut u8)) as *const core::ffi::c_void), ((iphdr::__bf_get_ihl(((iph) as *const iphdr))) as u32))) != 0 {
            { let __lp = ((&raw mut ((*(r#priv)).stats).csum_sw)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            return (0 as i32);
        }
        (*(frag_desc)).ip_proto = (((4 as i32)) as u8);
        (*(frag_desc)).trans_proto = (*(iph)).protocol;
        csum = (((!(((csum_tcpudp_magic((*(iph)).saddr, (*(iph)).daddr, ((csum_len) as u32), (*(frag_desc)).trans_proto, (0 as u32))) as i32)))) as u32);
    } else {
        if (((((((*(version))) as i32)) & ((240 as i32)))) == ((96 as i32))) {
            let mut ip6h: *mut ipv6hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipv6hdr);
            let mut __ip6h: ipv6hdr = core::mem::zeroed::<ipv6hdr>();
            let mut ip_len: i32 = 0 as i32;
            let mut frag_off: u16 = 0 as u16;
            let mut frag_hdr: bool = false;
            let mut protocol: u8 = 0 as u8;
            ip6h = ((rmnet_frag_header_ptr(frag_desc, ((offset) as u32), (((40u64)) as u32), (((((&raw mut (__ip6h))) as *mut ipv6hdr)) as *mut core::ffi::c_void))) as *mut ipv6hdr);
            if (!(!(ip6h).is_null())) {
                return ((22 as i32)).wrapping_neg();
            }
            (*(frag_desc)).ip_proto = (((6 as i32)) as u8);
            protocol = (*(ip6h)).nexthdr;
            ip_len = rmnet_frag_ipv6_skip_exthdr(frag_desc, ((((((offset) as u64)).wrapping_add((40u64)))) as i32), (((&raw mut (protocol))) as *mut u8), (((&raw mut (frag_off))) as *mut u16), (((&raw mut (frag_hdr))) as *mut bool));
            if ((((ip_len) < ((0 as i32)))) || ((((frag_off) as i32)) != 0)) {
                return ((22 as i32)).wrapping_neg();
            }
            (*(frag_desc)).ip_len = ((ip_len) as u16);
            csum_len = ((((__fswab16((*(ip6h)).payload_len)) as i32)) as u16);
            if ((((((((csum_len) as i32)).wrapping_add((((*(frag_desc)).ip_len) as i32)))) as u32)) > ((((*(frag_desc)).len).wrapping_sub(((offset) as u32))))) {
                return ((22 as i32)).wrapping_neg();
            }
            (*(frag_desc)).trans_proto = protocol;
            csum = (((!(((csum_ipv6_magic((((((&raw mut (*(ip6h)).saddr)) as *mut in6_addr)) as *const in6_addr), (((((&raw mut (*(ip6h)).daddr)) as *mut in6_addr)) as *const in6_addr), ((csum_len) as u32), (*(frag_desc)).trans_proto, (0 as u32))) as i32)))) as u32);
        } else {
            return ((22 as i32)).wrapping_neg();
        }
    }
    if (((((((*(frag_desc)).trans_proto) as i32)) != ((6 as i32)))) && ((((((*(frag_desc)).trans_proto) as i32)) != ((17 as i32))))) {
        return ((22 as i32)).wrapping_neg();
    }
    { let __old = offset; let __nv = __old.wrapping_add((((*(frag_desc)).ip_len) as i32)); offset = __nv; __nv };
    if (((((*(frag_desc)).trans_proto) as i32)) == ((17 as i32))) {
        let mut uh: *mut udphdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut udphdr);
        let mut __uh: udphdr = core::mem::zeroed::<udphdr>();
        uh = ((rmnet_frag_header_ptr(frag_desc, ((offset) as u32), (((8u64)) as u32), (((((&raw mut (__uh))) as *mut udphdr)) as *mut core::ffi::c_void))) as *mut udphdr);
        if (!(!(uh).is_null())) {
            return ((22 as i32)).wrapping_neg();
        }
        if (!(((*(uh)).check) != 0)) {
            if (((((*(frag_desc)).ip_proto) as i32)) == ((4 as i32))) {
                { let __lp = ((&raw mut ((*(r#priv)).stats).csum_sw)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                return (1 as i32);
            }
            { let __lp = ((&raw mut ((*(r#priv)).stats).csum_sw)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            return (0 as i32);
        }
    }
    {
        frag = { {
}
((((((((*((((&raw mut (*(frag_desc)).frags)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_fragment) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut rmnet_fragment = { {
}
(((((((((*(frag)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_fragment) }; frag = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(frag)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(frag_desc)).frags)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            let mut frag_size: u32 = skb_frag_size((((((&raw mut (*(frag)).frag)) as *mut skb_frag)) as *const skb_frag));
            if (!((csum_len) != 0)) {
                break '__kf_loop_1;
            }
            if ((((offset) as u32)) < (frag_size)) {
                let mut addr: *mut core::ffi::c_void = (((skb_frag_address((((((&raw mut (*(frag)).frag)) as *mut skb_frag)) as *const skb_frag))) as *mut u8).wrapping_offset((offset) as isize) as *mut core::ffi::c_void);
                let mut len: u32 = { let mut __UNIQUE_ID_x__1033: u32 = ((csum_len) as u32);
let mut __UNIQUE_ID_y__1034: u32 = ((frag_size).wrapping_sub(((offset) as u32)));
(if ((__UNIQUE_ID_x__1033) < (__UNIQUE_ID_y__1034)) { __UNIQUE_ID_x__1033 } else { __UNIQUE_ID_y__1034 }) };
                csum = csum_partial(((addr) as *const core::ffi::c_void), ((len) as i32), csum);
                { let __old = csum_len; let __nv = __old.wrapping_sub(((len) as u16)); csum_len = __nv; __nv };
                offset = (0 as i32);
            } else {
                { let __old = offset; let __nv = __old.wrapping_sub(((frag_size) as i32)); offset = __nv; __nv };
            }
        }
    }
    { let __lp = ((&raw mut ((*(r#priv)).stats).csum_sw)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    return (((!((csum_fold(csum)) != 0))) as i32);
}

// source line 1862
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_frag_process_next_hdr_packet(mut frag_desc: *mut rmnet_frag_descriptor, mut port: *mut rmnet_port, mut list: *mut list_head, mut len: u16) -> i32 {
    let mut csum_hdr: *mut rmnet_map_v5_csum_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_map_v5_csum_header);
    let mut __csum_hdr: rmnet_map_v5_csum_header = core::mem::zeroed::<rmnet_map_v5_csum_header>();
    let mut r#priv: *mut rmnet_priv = ((netdev_priv((((*(frag_desc)).dev) as *const net_device))) as *mut rmnet_priv);
    let mut nlo_err_mask: u64 = 0 as u64;
    let mut offset: u32 = (((4u64)) as u32);
    let mut rc: i32 = (0 as i32);
    csum_hdr = ((rmnet_frag_header_ptr(frag_desc, offset, (((4u64)) as u32), (((((&raw mut (__csum_hdr))) as *mut rmnet_map_v5_csum_header)) as *mut core::ffi::c_void))) as *mut rmnet_map_v5_csum_header);
    if (!(!(csum_hdr).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    match ((((rmnet_map_v5_csum_header::__bf_get_header_type(((csum_hdr) as *const rmnet_map_v5_csum_header))) as i32)) as i128) {
        1 => '__kf_sw_1: {
            { let __lp = ((&raw mut (((*(r#priv)).stats).coal).coal_rx)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            rc = rmnet_frag_data_check_coal_header(frag_desc, (((&raw mut (nlo_err_mask))) as *mut u64));
            if (rc) != 0 {
                return rc;
            }
            rmnet_frag_segment_coal_data(frag_desc, nlo_err_mask, port, list);
            if (({ {
}
((((((((*(list)).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_frag_descriptor) }) != (frag_desc)) {
                rmnet_recycle_frag_descriptor(frag_desc, port);
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            rmnet_module_hook_perf_non_coal_stat((*(r#priv)).mux_id, ((len) as u64));
            if core::hint::unlikely((!(((((*((*(frag_desc)).dev)).features) & ((1099511627776 as u64)))) != 0))) {
                { let __lp = ((&raw mut ((*(r#priv)).stats).csum_sw)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            } else {
                if (rmnet_map_v5_csum_header::__bf_get_csum_valid_required(((csum_hdr) as *const rmnet_map_v5_csum_header))) != 0 {
                    { let __lp = ((&raw mut ((*(r#priv)).stats).csum_ok)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    rmnet_frag_descriptor::__bf_set_csum_valid(((frag_desc) as *mut rmnet_frag_descriptor), (((1 as i32)) as u8));
                } else {
                    let mut valid: i32 = rmnet_frag_checksum_pkt(frag_desc);
                    if ((valid) < ((0 as i32))) {
                        { let __lp = ((&raw mut ((*(r#priv)).stats).csum_validation_failed)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    } else {
                        if (valid) != 0 {
                            { let __lp = ((&raw mut ((*(r#priv)).stats).csum_ok)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                            rmnet_frag_descriptor::__bf_set_csum_valid(((frag_desc) as *mut rmnet_frag_descriptor), (((1 as i32)) as u8));
                        } else {
                            { let __lp = ((&raw mut ((*(r#priv)).stats).csum_valid_unset)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                        }
                    }
                }
            }
            if (!(!(rmnet_frag_pull(frag_desc, port, ((((((offset) as u64)).wrapping_add((4u64)))) as u32))).is_null())) {
                rc = ((22 as i32)).wrapping_neg();
                break '__kf_sw_1;
            }
            if (!(!(rmnet_frag_trim(frag_desc, port, ((len) as u32))).is_null())) {
                rc = ((22 as i32)).wrapping_neg();
                break '__kf_sw_1;
            }
            list_del_init((((&raw mut (*(frag_desc)).list)) as *mut list_head));
            list_add_tail((((&raw mut (*(frag_desc)).list)) as *mut list_head), list);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            rc = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return rc;
}

// source line 1947
unsafe extern "C" fn __rmnet_frag_ingress_handler(mut frag_desc: *mut rmnet_frag_descriptor, mut port: *mut rmnet_port) {
    let mut qmap: *mut rmnet_map_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_map_header);
    let mut __qmap: rmnet_map_header = core::mem::zeroed::<rmnet_map_header>();
    let mut ep: *mut rmnet_endpoint = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_endpoint);
    let mut frag: *mut rmnet_frag_descriptor = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_frag_descriptor);
    let mut tmp: *mut rmnet_frag_descriptor = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_frag_descriptor);
    let mut segs: list_head = core::mem::zeroed::<list_head>();
    let mut len: u16 = 0 as u16;
    let mut pad: u16 = 0 as u16;
    let mut mux_id: u8 = 0 as u8;
    let mut skip_perf: bool = false;
    let mut head__: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut pos__: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    '__lbl_recycle: {
        '__lbl_no_perf: {
            segs = { let mut __init: list_head = core::mem::zeroed();
__init.next = (((&raw mut (segs))) as *mut list_head);
__init.prev = (((&raw mut (segs))) as *mut list_head);
__init };
            skip_perf = (((*(frag_desc)).priority) == ((((55834 as i32)) as u32)));
            qmap = ((rmnet_frag_header_ptr(frag_desc, (0 as u32), (((4u64)) as u32), (((((&raw mut (__qmap))) as *mut rmnet_map_header)) as *mut core::ffi::c_void))) as *mut rmnet_map_header);
            if (!(!(qmap).is_null())) {
                break '__lbl_recycle;
            }
            mux_id = (*(qmap)).mux_id;
            pad = ((rmnet_map_header::__bf_get_pad_len(((qmap) as *const rmnet_map_header))) as u16);
            len = ((((((((((__fswab16((*(qmap)).pkt_len)) as i32)) as u16)) as i32)).wrapping_sub(((pad) as i32)))) as u16);
            if (rmnet_map_header::__bf_get_cd_bit(((qmap) as *const rmnet_map_header))) != 0 {
                qmi_rmnet_set_dl_msg_active(((port) as *mut core::ffi::c_void));
                if ((((((*(port)).data_format) as u64)) & ((1610612736 as u64)))) != 0 {
                    rmnet_frag_flow_command(frag_desc, port, len);
                    break '__lbl_recycle;
                }
                if ((((*(port)).data_format) & ((2 as u32)))) != 0 {
                    rmnet_frag_command(frag_desc, qmap, port);
                }
                break '__lbl_recycle;
            }
            if ((((mux_id) as i32)) >= ((255 as i32))) {
                break '__lbl_recycle;
            }
            ep = rmnet_get_endpoint(port, mux_id);
            if (!(!(ep).is_null())) {
                break '__lbl_recycle;
            }
            (*(frag_desc)).dev = (*(ep)).egress_dev;
            if (((((rmnet_map_header::__bf_get_next_hdr(((qmap) as *const rmnet_map_header))) as i32)) != 0) && (((((((*(port)).data_format) as u64)) & ((48 as u64)))) != 0)) {
                if (rmnet_frag_process_next_hdr_packet(frag_desc, port, (((&raw mut (segs))) as *mut list_head), len)) != 0 {
                    break '__lbl_recycle;
                }
            } else {
                if (!(!(rmnet_frag_pull(frag_desc, port, (((4u64)) as u32))).is_null())) {
                    return;
                }
                if (!(!(rmnet_frag_trim(frag_desc, port, ((len) as u32))).is_null())) {
                    return;
                }
                list_add_tail((((&raw mut (*(frag_desc)).list)) as *mut list_head), (((&raw mut (segs))) as *mut list_head));
            }
            if ((((((*(port)).data_format) as u64)) & ((134217728 as u64)))) != 0 {
                qmi_rmnet_work_maybe_restart(((port) as *mut core::ffi::c_void), (({ let mut head__: *mut list_head = (((&raw mut (segs))) as *mut list_head);
let mut pos__: *mut list_head = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(head__)).next)) as *mut *mut list_head)) as *const *mut list_head)) as *const *mut list_head) };
(if ((pos__) != (head__)) { { {
}
(((((((pos__) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_frag_descriptor) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_frag_descriptor) }) }) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff));
            }
            if skip_perf {
                break '__lbl_no_perf;
            }
            if (rmnet_module_hook_offload_ingress((((&raw mut (segs))) as *mut list_head), port)) != 0 {
                return;
            }
        } // label: no_perf
        {
            { { let __v: *mut rmnet_frag_descriptor = { {
}
((((((((*((((&raw mut (segs))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_frag_descriptor) }; frag = __v; __v }; { let __v: *mut rmnet_frag_descriptor = { {
}
(((((((((*(frag)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_frag_descriptor) }; tmp = __v; __v } };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut rmnet_frag_descriptor = tmp; frag = __v; __v }; { let __v: *mut rmnet_frag_descriptor = { {
}
(((((((((*(tmp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_frag_descriptor) }; tmp = __v; __v } }; }
                if !((!((list_is_head((((((&raw mut (*(frag)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (segs))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                list_del_init((((&raw mut (*(frag)).list)) as *mut list_head));
                rmnet_frag_deliver(frag, port);
            }
        }
        return;
    } // label: recycle
    rmnet_recycle_frag_descriptor(frag_desc, port);
}

// source line 2030
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_descriptor_classify_chain_count(mut chain_count: u64, mut port: *mut rmnet_port) {
    let mut index: u64 = 0 as u64;
    if ((chain_count) >= ((((60 as i32)) as u64))) {
        { let __lp = ((((((&raw mut ((*(port)).stats).dl_chain_stat)) as *mut u64)).wrapping_offset(((6 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(chain_count); *__lp = __nv; __nv };
        return;
    }
    index = chain_count;
    { let mut __base: u32 = (((10 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = index; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
index = { let __a: u64 = index; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem };
    { let __lp = ((((((&raw mut ((*(port)).stats).dl_chain_stat)) as *mut u64)).wrapping_offset((index) as isize))) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(chain_count); *__lp = __nv; __nv };
}

// source line 2045
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_descriptor_classify_frag_count(mut frag_count: u64, mut port: *mut rmnet_port) {
    let mut index: u64 = 0 as u64;
    if ((frag_count) <= ((((1 as i32)) as u64))) {
        { let __lp = ((&raw mut ((*(port)).stats).dl_frag_stat_1)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(frag_count); *__lp = __nv; __nv };
        return;
    }
    if ((frag_count) >= ((((16 as i32)) as u64))) {
        { let __lp = ((((((&raw mut ((*(port)).stats).dl_frag_stat)) as *mut u64)).wrapping_offset(((4 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(frag_count); *__lp = __nv; __nv };
        return;
    }
    index = frag_count;
    { let mut __base: u32 = (((4 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = index; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
index = { let __a: u64 = index; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem };
    { let __lp = ((((((&raw mut ((*(port)).stats).dl_frag_stat)) as *mut u64)).wrapping_offset((index) as isize))) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(frag_count); *__lp = __nv; __nv };
}

// source line 2065
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_frag_ingress_handler(mut skb: *mut sk_buff, mut port: *mut rmnet_port) {
    let mut desc_list: list_head = core::mem::zeroed::<list_head>();
    desc_list = { let mut __init: list_head = core::mem::zeroed();
__init.next = (((&raw mut (desc_list))) as *mut list_head);
__init.prev = (((&raw mut (desc_list))) as *mut list_head);
__init };
    let mut skip_perf: bool = (((*(skb)).priority) == ((((55834 as i32)) as u32)));
    let mut chain_count: u64 = (0 as u64);
    let mut head: *mut sk_buff = skb;
    '__kf_loop_1: while !(skb).is_null() {
        let mut skb_frag: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
        { let __old = chain_count; let __nv = (__old).wrapping_add(1); chain_count = __nv; __old };
        rmnet_descriptor_classify_frag_count((((*(((skb_end_pointer(((skb) as *const sk_buff))) as *mut skb_shared_info))).nr_frags) as u64), port);
        rmnet_frag_deaggregate(skb, port, (((&raw mut (desc_list))) as *mut list_head), (*(skb)).priority);
        if (!((list_empty((((((&raw mut (desc_list))) as *mut list_head)) as *const list_head))) != 0)) {
            let mut frag_desc: *mut rmnet_frag_descriptor = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_frag_descriptor);
            let mut tmp: *mut rmnet_frag_descriptor = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_frag_descriptor);
            {
                { { let __v: *mut rmnet_frag_descriptor = { {
}
((((((((*((((&raw mut (desc_list))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_frag_descriptor) }; frag_desc = __v; __v }; { let __v: *mut rmnet_frag_descriptor = { {
}
(((((((((*(frag_desc)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_frag_descriptor) }; tmp = __v; __v } };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { { let __v: *mut rmnet_frag_descriptor = tmp; frag_desc = __v; __v }; { let __v: *mut rmnet_frag_descriptor = { {
}
(((((((((*(tmp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_frag_descriptor) }; tmp = __v; __v } }; }
                    if !((!((list_is_head((((((&raw mut (*(frag_desc)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (desc_list))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                    list_del_init((((&raw mut (*(frag_desc)).list)) as *mut list_head));
                    __rmnet_frag_ingress_handler(frag_desc, port);
                }
            }
        }
        if ((skb) == (head)) {
            skb_frag = (*(((skb_end_pointer(((skb) as *const sk_buff))) as *mut skb_shared_info))).frag_list;
            (*(((skb_end_pointer(((skb) as *const sk_buff))) as *mut skb_shared_info))).frag_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
        } else {
            skb_frag = (*(skb)).next;
            (*(skb)).next = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
        }
        consume_skb(skb);
        skb = skb_frag;
    }
    rmnet_descriptor_classify_chain_count(chain_count, port);
    if skip_perf {
        return;
    }
    rmnet_module_hook_offload_chain_end();
}

// source line 2114
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_descriptor_deinit(mut port: *mut rmnet_port) {
    let mut pool: *mut rmnet_frag_descriptor_pool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_frag_descriptor_pool);
    let mut frag_desc: *mut rmnet_frag_descriptor = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_frag_descriptor);
    let mut tmp: *mut rmnet_frag_descriptor = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_frag_descriptor);
    pool = (*(port)).frag_desc_pool;
    if !(pool).is_null() {
        {
            { { let __v: *mut rmnet_frag_descriptor = { {
}
((((((((*((((&raw mut (*(pool)).free_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_frag_descriptor) }; frag_desc = __v; __v }; { let __v: *mut rmnet_frag_descriptor = { {
}
(((((((((*(frag_desc)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_frag_descriptor) }; tmp = __v; __v } };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut rmnet_frag_descriptor = tmp; frag_desc = __v; __v }; { let __v: *mut rmnet_frag_descriptor = { {
}
(((((((((*(tmp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_frag_descriptor) }; tmp = __v; __v } }; }
                if !((!((list_is_head((((((&raw mut (*(frag_desc)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(pool)).free_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                kfree(((frag_desc) as *const core::ffi::c_void));
                { let __lp = ((&raw mut (*(pool)).pool_size)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            }
        }
        kfree(((pool) as *const core::ffi::c_void));
        (*(port)).frag_desc_pool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_frag_descriptor_pool);
    }
}

// source line 2131
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_descriptor_init(mut port: *mut rmnet_port) -> i32 {
    let mut pool: *mut rmnet_frag_descriptor_pool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_frag_descriptor_pool);
    let mut i: i32 = 0 as i32;
    {
        spinlock_check((((&raw mut (*(port)).desc_pool_lock)) as *mut spinlock));
        (*((((&raw mut (*(port)).desc_pool_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
    }
    pool = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((24u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((24u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut rmnet_frag_descriptor_pool);
    if (!(!(pool).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    INIT_LIST_HEAD((((&raw mut (*(pool)).free_list)) as *mut list_head));
    (*(port)).frag_desc_pool = pool;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((64 as i32)))) { break '__kf_loop_1; }
            let mut frag_desc: *mut rmnet_frag_descriptor = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_frag_descriptor);
            frag_desc = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((88u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((88u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut rmnet_frag_descriptor);
            if (!(!(frag_desc).is_null())) {
                return ((12 as i32)).wrapping_neg();
            }
            INIT_LIST_HEAD((((&raw mut (*(frag_desc)).list)) as *mut list_head));
            INIT_LIST_HEAD((((&raw mut (*(frag_desc)).frags)) as *mut list_head));
            list_add_tail((((&raw mut (*(frag_desc)).list)) as *mut list_head), (((&raw mut (*(pool)).free_list)) as *mut list_head));
            { let __lp = ((&raw mut (*(pool)).pool_size)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        }
    }
    return (0 as i32);
}

