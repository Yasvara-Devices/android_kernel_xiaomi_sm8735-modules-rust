// ===========================================================================
// LAYER 1: Module Core Logic — qdf_list
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/qdf/linux/src/qdf_list.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_list_insert_before: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_list_insert_before ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_list_insert_after: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_list_insert_after ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_list_insert_front: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_list_insert_front ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_list_insert_back: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_list_insert_back ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_list_insert_back_size: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_list_insert_back_size ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_list_remove_front: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_list_remove_front ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_list_remove_back: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_list_remove_back ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_list_remove_node: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_list_remove_node ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_list_peek_front: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_list_peek_front ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_list_peek_next: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_list_peek_next ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_list_empty: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_list_empty ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_list_split: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_list_split ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_list_join: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_list_join ; .previous");

// source line 34
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_list_insert_before(mut list: *mut qdf_list_s, mut new_node: *mut list_head, mut node: *mut list_head) -> u32 {
    list_add_tail(new_node, node);
    { let __lp = ((&raw mut (*(list)).count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    return (0 as u32);
}

// source line 44
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_list_insert_after(mut list: *mut qdf_list_s, mut new_node: *mut list_head, mut node: *mut list_head) -> u32 {
    list_add(new_node, node);
    { let __lp = ((&raw mut (*(list)).count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    return (0 as u32);
}

// source line 61
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_list_insert_front(mut list: *mut qdf_list_s, mut node: *mut list_head) -> u32 {
    list_add(node, (((&raw mut (*(list)).anchor)) as *mut list_head));
    { let __lp = ((&raw mut (*(list)).count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    return (0 as u32);
}

// source line 76
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_list_insert_back(mut list: *mut qdf_list_s, mut node: *mut list_head) -> u32 {
    list_add_tail(node, (((&raw mut (*(list)).anchor)) as *mut list_head));
    { let __lp = ((&raw mut (*(list)).count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    return (0 as u32);
}

// source line 93
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_list_insert_back_size(mut list: *mut qdf_list_s, mut node: *mut list_head, mut p_size: *mut u32) -> u32 {
    list_add_tail(node, (((&raw mut (*(list)).anchor)) as *mut list_head));
    { let __lp = ((&raw mut (*(list)).count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    (*(p_size)) = (*(list)).count;
    return (0 as u32);
}

// source line 110
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_list_remove_front(mut list: *mut qdf_list_s, mut node2: *mut *mut list_head) -> u32 {
    let mut listptr: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    if (list_empty((((((&raw mut (*(list)).anchor)) as *mut list_head)) as *const list_head))) != 0 {
        return (((13 as i32)) as u32);
    }
    listptr = ((*(list)).anchor).next;
    (*(node2)) = listptr;
    list_del_init(((*(list)).anchor).next);
    { let __lp = ((&raw mut (*(list)).count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    return (0 as u32);
}

// source line 133
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_list_remove_back(mut list: *mut qdf_list_s, mut node2: *mut *mut list_head) -> u32 {
    let mut listptr: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    if (list_empty((((((&raw mut (*(list)).anchor)) as *mut list_head)) as *const list_head))) != 0 {
        return (((13 as i32)) as u32);
    }
    listptr = ((*(list)).anchor).prev;
    (*(node2)) = listptr;
    list_del_init(((*(list)).anchor).prev);
    { let __lp = ((&raw mut (*(list)).count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    return (0 as u32);
}

// source line 149
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_list_has_node(mut list: *mut qdf_list_s, mut node: *mut list_head) -> bool {
    let mut tmp: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    {
        tmp = (*((((&raw mut (*(list)).anchor)) as *mut list_head))).next;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut list_head = (*(tmp)).next; tmp = __v; __v }; }
            if !((!((list_is_head(((tmp) as *const list_head), (((((&raw mut (*(list)).anchor)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((tmp) == (node)) {
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 172
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_list_remove_node(mut list: *mut qdf_list_s, mut node_to_remove: *mut list_head) -> u32 {
    if (list_empty((((((&raw mut (*(list)).anchor)) as *mut list_head)) as *const list_head))) != 0 {
        return (((13 as i32)) as u32);
    }
    list_del_init(node_to_remove);
    { let __lp = ((&raw mut (*(list)).count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    return (0 as u32);
}

// source line 192
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_list_peek_front(mut list: *mut qdf_list_s, mut node2: *mut *mut list_head) -> u32 {
    let mut listptr: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    if (list_empty((((((&raw mut (*(list)).anchor)) as *mut list_head)) as *const list_head))) != 0 {
        return (((13 as i32)) as u32);
    }
    listptr = ((*(list)).anchor).next;
    (*(node2)) = listptr;
    return (0 as u32);
}

// source line 214
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_list_peek_next(mut list: *mut qdf_list_s, mut node: *mut list_head, mut node2: *mut *mut list_head) -> u32 {
    if (((((!(!(list).is_null()))) || ((!(!(node).is_null()))))) || ((!(!(node2).is_null())))) {
        return (((5 as i32)) as u32);
    }
    if (list_empty((((((&raw mut (*(list)).anchor)) as *mut list_head)) as *const list_head))) != 0 {
        return (((13 as i32)) as u32);
    }
    if (((*(node)).next) == ((((&raw mut (*(list)).anchor)) as *mut list_head))) {
        return (((13 as i32)) as u32);
    }
    (*(node2)) = (*(node)).next;
    return (0 as u32);
}

// source line 239
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_list_empty(mut list: *mut qdf_list_s) -> bool {
    return (list_empty((((((&raw mut (*(list)).anchor)) as *mut list_head)) as *const list_head))) != 0;
}

// source line 245
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_list_node_in_any_list(mut node: *const list_head) -> bool {
    let mut linux_node: *const list_head = node;
    if (!(!(linux_node).is_null())) {
        return ((0 as i32)) != 0;
    }
    if (list_empty(linux_node)) != 0 {
        return ((0 as i32)) != 0;
    }
    if (((!(!((*(linux_node)).prev).is_null()))) || ((!(!((*(linux_node)).next).is_null())))) {
        return ((0 as i32)) != 0;
    }
    if (((((*((*(linux_node)).prev)).next) != (((linux_node) as *mut list_head)))) || ((((*((*(linux_node)).next)).prev) != (((linux_node) as *mut list_head))))) {
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 266
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_list_split(mut new: *mut qdf_list_s, mut list: *mut qdf_list_s, mut node: *mut list_head) -> u32 {
    let mut cur_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut new_list_count: u32 = (0 as u32);
    list_cut_position((((&raw mut (*(new)).anchor)) as *mut list_head), (((&raw mut (*(list)).anchor)) as *mut list_head), node);
    {
        cur_node = (*((((&raw mut (*(new)).anchor)) as *mut list_head))).next;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut list_head = (*(cur_node)).next; cur_node = __v; __v }; }
            if !((!((list_is_head(((cur_node) as *const list_head), (((((&raw mut (*(new)).anchor)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            { let __old = new_list_count; let __nv = (__old).wrapping_add(1); new_list_count = __nv; __old };
        }
    }
    (*(new)).count = new_list_count;
    (*(list)).count = (((*(list)).count).wrapping_sub((*(new)).count));
    return (0 as u32);
}

// source line 285
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_list_join(mut list1: *mut qdf_list_s, mut list2: *mut qdf_list_s) -> u32 {
    list_splice_tail_init((((&raw mut (*(list2)).anchor)) as *mut list_head), (((&raw mut (*(list1)).anchor)) as *mut list_head));
    (*(list1)).count = (((*(list1)).count).wrapping_add((*(list2)).count));
    (*(list2)).count = (0 as u32);
    return (0 as u32);
}

