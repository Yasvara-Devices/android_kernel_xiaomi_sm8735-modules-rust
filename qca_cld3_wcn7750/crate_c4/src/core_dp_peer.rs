// ===========================================================================
// LAYER 1: Module Core Logic — dp_peer
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_peer.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_dp_peer_find_hash_find: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad dp_peer_find_hash_find ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_dp_peer_find_by_id_valid: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad dp_peer_find_by_id_valid ; .previous");

// source line 184
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_del_wds_entry_wrapper(mut soc: *mut dp_soc, mut vdev_id: u8, mut wds_macaddr: *mut u8, mut r#type: u8, mut delete_in_fw: u8) {
}

// source line 220
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_soc_wds_attach(mut soc: *mut dp_soc) {
}

// source line 224
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_soc_wds_detach(mut soc: *mut dp_soc) {
}

// source line 249
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_peer_check_wds_ext_peer(mut peer: *mut dp_peer) -> bool {
    return ((0 as i32)) != 0;
}

// source line 255
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_peer_ast_table_attach(mut soc: *mut dp_soc) -> u32 {
    let mut max_ast_index: u32 = ((wlan_cfg_get_max_ast_idx((*(soc)).wlan_cfg_ctx)) as u32);
    qdf_trace_msg((((129 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: \n%pK:<=== cfg max ast idx %d ====>\0".as_ptr()) as *const u8), ((b"dp_peer_ast_table_attach\0".as_ptr()) as *const u8), soc, max_ast_index);
    (*(soc)).ast_table = ((__qdf_mem_malloc(((((max_ast_index) as u64)).wrapping_mul((8u64))), ((b"dp_peer_ast_table_attach\0".as_ptr()) as *const u8), (((263 as i32)) as u32))) as *mut *mut dp_ast_entry);
    if (!(!((*(soc)).ast_table).is_null())) {
        qdf_trace_msg((((129 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: ast_table memory allocation failed\0".as_ptr()) as *const u8), ((b"dp_peer_ast_table_attach\0".as_ptr()) as *const u8), soc);
        return (((2 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 280
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_find_peer_by_macaddr(mut soc: *mut dp_soc, mut mac_addr: *mut u8, mut vdev_id: u8, mut mod_id: u32) -> *mut dp_peer {
    let mut ast_ind_disable: bool = wlan_cfg_get_ast_indication_disable((*(soc)).wlan_cfg_ctx);
    let mut peer_info: cdp_peer_info = { let mut __init: cdp_peer_info = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
    if (((!((*(soc)).ast_offload_support))) || ((!(ast_ind_disable)))) {
        let mut ast_entry: *mut dp_ast_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_ast_entry);
        let mut peer_id: u16 = 0 as u16;
        qdf_spin_lock_bh((((&raw mut (*(soc)).ast_lock)) as *mut qdf_spinlock), ((b"dp_find_peer_by_macaddr\0".as_ptr()) as *const u8));
        if ((((vdev_id) as i32)) == ((255 as i32))) {
            ast_entry = dp_peer_ast_hash_find_soc(soc, mac_addr);
        } else {
            ast_entry = dp_peer_ast_hash_find_by_vdevid(soc, mac_addr, vdev_id);
        }
        if (!(!(ast_entry).is_null())) {
            qdf_spin_unlock_bh((((&raw mut (*(soc)).ast_lock)) as *mut qdf_spinlock));
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL ast entry\0".as_ptr()) as *const u8), ((b"dp_find_peer_by_macaddr\0".as_ptr()) as *const u8));
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
        }
        peer_id = (*(ast_entry)).peer_id;
        qdf_spin_unlock_bh((((&raw mut (*(soc)).ast_lock)) as *mut qdf_spinlock));
        if ((((peer_id) as i32)) == ((65535 as i32))) {
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
        }
        return dp_peer_get_ref_by_id(soc, peer_id, mod_id);
    }
    { let mut _peer_info: *mut cdp_peer_info = (((&raw mut (peer_info))) as *mut cdp_peer_info);
{
    (*(_peer_info)).vdev_id = vdev_id;
    (*(_peer_info)).mac_addr = mac_addr;
    (*(_peer_info)).mac_addr_is_aligned = ((0 as i32)) != 0;
    (*(_peer_info)).peer_type = (((3 as i32)) as u32);
}
 };
    return dp_peer_hash_find_wrapper(soc, (((&raw mut (peer_info))) as *mut cdp_peer_info), mod_id);
}

// source line 325
unsafe extern "C" fn dp_peer_find_map_attach(mut soc: *mut dp_soc) -> u32 {
    let mut max_peers: u32 = 0 as u32;
    let mut peer_map_size: u32 = 0 as u32;
    max_peers = (*(soc)).max_peer_id;
    qdf_trace_msg((((129 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: \n%pK:<=== cfg max peer id %d ====>\0".as_ptr()) as *const u8), ((b"dp_peer_find_map_attach\0".as_ptr()) as *const u8), soc, max_peers);
    peer_map_size = ((((((max_peers) as u64)).wrapping_mul((8u64)))) as u32);
    (*(soc)).peer_id_to_obj_map = ((__qdf_mem_malloc(((peer_map_size) as u64), ((b"dp_peer_find_map_attach\0".as_ptr()) as *const u8), (((333 as i32)) as u32))) as *mut *mut dp_peer);
    if (!(!((*(soc)).peer_id_to_obj_map).is_null())) {
        qdf_trace_msg((((129 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: peer map memory allocation failed\0".as_ptr()) as *const u8), ((b"dp_peer_find_map_attach\0".as_ptr()) as *const u8), soc);
        return (((2 as i32)) as u32);
    }
    qdf_mem_zero((((*(soc)).peer_id_to_obj_map) as *mut core::ffi::c_void), peer_map_size);
    qdf_spinlock_create((((&raw mut (*(soc)).peer_map_lock)) as *mut qdf_spinlock), ((b"dp_peer_find_map_attach\0".as_ptr()) as *const u8), (348 as i32));
    return (0 as u32);
}

// source line 356
#[inline(always)]
unsafe extern "C" fn dp_peer_find_hash_index(mut soc: *mut dp_soc, mut mac_addr: *mut dp_align_mac_addr) -> u32 {
    let mut index: u32 = ((((((((((*(mac_addr)).align2).bytes_ab) as i32)) ^ (((((*(mac_addr)).align2).bytes_cd) as i32)))) ^ (((((*(mac_addr)).align2).bytes_ef) as i32)))) as u32);
    { let __old = index; let __nv = (__old ^ (((index) >> ((((*(soc)).peer_hash).idx_bits) as u32)))); index = __nv; __nv };
    { let __old = index; let __nv = (__old & (((*(soc)).peer_hash).mask)); index = __nv; __nv };
    return index;
}

// source line 371
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_peer_find_hash_find(mut soc: *mut dp_soc, mut peer_mac_addr: *mut u8, mut mac_addr_is_aligned: i32, mut vdev_id: u8, mut mod_id: u32) -> *mut dp_peer {
    let mut local_mac_addr_aligned: dp_align_mac_addr = core::mem::zeroed::<dp_align_mac_addr>();
    let mut mac_addr: *mut dp_align_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_align_mac_addr);
    let mut index: u32 = 0 as u32;
    let mut peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    if (!(!(((*(soc)).peer_hash).bins).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    }
    if (mac_addr_is_aligned) != 0 {
        mac_addr = ((peer_mac_addr) as *mut dp_align_mac_addr);
    } else {
        qdf_mem_copy((((((((((&raw mut (local_mac_addr_aligned).raw)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), ((peer_mac_addr) as *const core::ffi::c_void), (((6 as i32)) as u32));
        mac_addr = (((&raw mut (local_mac_addr_aligned))) as *mut dp_align_mac_addr);
    }
    index = dp_peer_find_hash_index(soc, mac_addr);
    qdf_spin_lock_bh((((&raw mut (*(soc)).peer_hash_lock)) as *mut qdf_spinlock), ((b"dp_peer_find_hash_find\0".as_ptr()) as *const u8));
    {
        peer = (*(((((((*(soc)).peer_hash).bins).wrapping_offset((index) as isize))) as *mut __anon_rec_07dfa068f968))).tqh_first;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut dp_peer = ((*(peer)).hash_list_elem).tqe_next; peer = __v; __v }; }
            if !(!(peer).is_null()) { break '__kf_loop_1; }
            if ((((dp_peer_find_mac_addr_cmp(mac_addr, (((&raw mut (*(peer)).mac_addr)) as *mut dp_align_mac_addr))) == ((0 as i32)))) && ((((((((*((*(peer)).vdev)).vdev_id) as i32)) == (((vdev_id) as i32)))) || (((((vdev_id) as i32)) == ((255 as i32))))))) {
                if ((dp_peer_get_ref(soc, peer, mod_id)) != ((0 as u32))) {
                    peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
                }
                qdf_spin_unlock_bh((((&raw mut (*(soc)).peer_hash_lock)) as *mut qdf_spinlock));
                return peer;
            }
        }
    }
    qdf_spin_unlock_bh((((&raw mut (*(soc)).peer_hash_lock)) as *mut qdf_spinlock));
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
}

// source line 419
unsafe extern "C" fn dp_peer_find_hash_detach(mut soc: *mut dp_soc) {
    if !(((*(soc)).peer_hash).bins).is_null() {
        __qdf_mem_free(((((*(soc)).peer_hash).bins) as *mut core::ffi::c_void));
        ((*(soc)).peer_hash).bins = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __anon_rec_07dfa068f968);
        qdf_spinlock_destroy((((&raw mut (*(soc)).peer_hash_lock)) as *mut qdf_spinlock));
    }
    if (((*(soc)).arch_ops).mlo_peer_find_hash_detach).is_some() {
        ((((*(soc)).arch_ops).mlo_peer_find_hash_detach).unwrap_unchecked())(soc);
    }
}

// source line 437
unsafe extern "C" fn dp_peer_find_hash_attach(mut soc: *mut dp_soc) -> u32 {
    let mut i: i32 = 0 as i32;
    let mut hash_elems: i32 = 0 as i32;
    let mut log2: i32 = 0 as i32;
    hash_elems = (((*(soc)).max_peers) as i32);
    { let __old = hash_elems; let __nv = __old.wrapping_mul((2 as i32)); hash_elems = __nv; __nv };
    { let __old = hash_elems; let __nv = (__old >> (((0 as i32)) as u32)); hash_elems = __nv; __nv };
    log2 = dp_log2_ceil(((hash_elems) as u32));
    hash_elems = (((1 as i32)) << ((log2) as u32));
    ((*(soc)).peer_hash).mask = ((((hash_elems).wrapping_sub((1 as i32)))) as u32);
    ((*(soc)).peer_hash).idx_bits = ((log2) as u32);
    ((*(soc)).peer_hash).bins = ((__qdf_mem_malloc(((((hash_elems) as u64)).wrapping_mul((16u64))), ((b"dp_peer_find_hash_attach\0".as_ptr()) as *const u8), (((452 as i32)) as u32))) as *mut __anon_rec_07dfa068f968);
    if (!(!(((*(soc)).peer_hash).bins).is_null())) {
        return (((2 as i32)) as u32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (hash_elems))) { break '__kf_loop_1; }
            (*(((((((*(soc)).peer_hash).bins).wrapping_offset((i) as isize))) as *mut __anon_rec_07dfa068f968))).tqh_first = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
            (*(((((((*(soc)).peer_hash).bins).wrapping_offset((i) as isize))) as *mut __anon_rec_07dfa068f968))).tqh_last = (((&raw mut (*(((((((*(soc)).peer_hash).bins).wrapping_offset((i) as isize))) as *mut __anon_rec_07dfa068f968))).tqh_first)) as *mut *mut dp_peer);
        }
    }
    qdf_spinlock_create((((&raw mut (*(soc)).peer_hash_lock)) as *mut qdf_spinlock), ((b"dp_peer_find_hash_attach\0".as_ptr()) as *const u8), (459 as i32));
    if (((((*(soc)).arch_ops).mlo_peer_find_hash_attach).is_some()) && (((((((*(soc)).arch_ops).mlo_peer_find_hash_attach).unwrap_unchecked())(soc)) != ((0 as u32))))) {
        dp_peer_find_hash_detach(soc);
        return (((2 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 470
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_peer_find_hash_add(mut soc: *mut dp_soc, mut peer: *mut dp_peer) {
    let mut index: u32 = dp_peer_find_hash_index(soc, (((&raw mut (*(peer)).mac_addr)) as *mut dp_align_mac_addr));
    if (((*(peer)).peer_type) == ((((1 as i32)) as u32))) {
        qdf_spin_lock_bh((((&raw mut (*(soc)).peer_hash_lock)) as *mut qdf_spinlock), ((b"dp_peer_find_hash_add\0".as_ptr()) as *const u8));
        if (((0 as u32)) != (dp_peer_get_ref(soc, peer, (((12 as i32)) as u32)))) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: fail to get peer ref:%pM\0".as_ptr()) as *const u8), ((b"dp_peer_find_hash_add\0".as_ptr()) as *const u8), (((&raw mut ((*(peer)).mac_addr).raw)) as *mut u8));
            qdf_spin_unlock_bh((((&raw mut (*(soc)).peer_hash_lock)) as *mut qdf_spinlock));
            return;
        }
        {
            ((*(peer)).hash_list_elem).tqe_next = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
            ((*(peer)).hash_list_elem).tqe_prev = (*(((((((*(soc)).peer_hash).bins).wrapping_offset((index) as isize))) as *mut __anon_rec_07dfa068f968))).tqh_last;
            (*((*(((((((*(soc)).peer_hash).bins).wrapping_offset((index) as isize))) as *mut __anon_rec_07dfa068f968))).tqh_last)) = peer;
            (*(((((((*(soc)).peer_hash).bins).wrapping_offset((index) as isize))) as *mut __anon_rec_07dfa068f968))).tqh_last = (((&raw mut ((*(peer)).hash_list_elem).tqe_next)) as *mut *mut dp_peer);
        }
        qdf_spin_unlock_bh((((&raw mut (*(soc)).peer_hash_lock)) as *mut qdf_spinlock));
    } else {
        if (((*(peer)).peer_type) == ((((2 as i32)) as u32))) {
            if (((*(soc)).arch_ops).mlo_peer_find_hash_add).is_some() {
                ((((*(soc)).arch_ops).mlo_peer_find_hash_add).unwrap_unchecked())(soc, peer);
            }
        } else {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unknown peer type %d\0".as_ptr()) as *const u8), ((b"dp_peer_find_hash_add\0".as_ptr()) as *const u8), (*(peer)).peer_type);
        }
    }
}

// source line 505
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_peer_find_hash_remove(mut soc: *mut dp_soc, mut peer: *mut dp_peer) {
    let mut index: u32 = 0 as u32;
    let mut tmppeer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    let mut found: i32 = (0 as i32);
    index = dp_peer_find_hash_index(soc, (((&raw mut (*(peer)).mac_addr)) as *mut dp_align_mac_addr));
    if (((*(peer)).peer_type) == ((((1 as i32)) as u32))) {
        {
            if (!((!((((*(((((((*(soc)).peer_hash).bins).wrapping_offset((index) as isize))) as *mut __anon_rec_07dfa068f968))).tqh_first) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer))))))) {
            }
        }
        qdf_spin_lock_bh((((&raw mut (*(soc)).peer_hash_lock)) as *mut qdf_spinlock), ((b"dp_peer_find_hash_remove\0".as_ptr()) as *const u8));
        {
            tmppeer = (*(((((((*(soc)).peer_hash).bins).wrapping_offset((index) as isize))) as *mut __anon_rec_07dfa068f968))).tqh_first;
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut dp_peer = ((*(tmppeer)).hash_list_elem).tqe_next; tmppeer = __v; __v }; }
                if !(!(tmppeer).is_null()) { break '__kf_loop_1; }
                if ((tmppeer) == (peer)) {
                    found = (1 as i32);
                    break '__kf_loop_1;
                }
            }
        }
        {
            if (!((found) != 0)) {
            }
        }
        {
            if ((((*(peer)).hash_list_elem).tqe_next) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer))) {
                ((*(((*(peer)).hash_list_elem).tqe_next)).hash_list_elem).tqe_prev = ((*(peer)).hash_list_elem).tqe_prev;
            } else {
                (*(((((((*(soc)).peer_hash).bins).wrapping_offset((index) as isize))) as *mut __anon_rec_07dfa068f968))).tqh_last = ((*(peer)).hash_list_elem).tqe_prev;
            }
            (*(((*(peer)).hash_list_elem).tqe_prev)) = ((*(peer)).hash_list_elem).tqe_next;
            {
                ((*(peer)).hash_list_elem).tqe_next = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
            }
            {
                ((*(peer)).hash_list_elem).tqe_prev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut dp_peer);
            }
        }
        dp_peer_unref_delete(peer, (((12 as i32)) as u32));
        qdf_spin_unlock_bh((((&raw mut (*(soc)).peer_hash_lock)) as *mut qdf_spinlock));
    } else {
        if (((*(peer)).peer_type) == ((((2 as i32)) as u32))) {
            if (((*(soc)).arch_ops).mlo_peer_find_hash_remove).is_some() {
                ((((*(soc)).arch_ops).mlo_peer_find_hash_remove).unwrap_unchecked())(soc, peer);
            }
        } else {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unknown peer type %d\0".as_ptr()) as *const u8), ((b"dp_peer_find_hash_remove\0".as_ptr()) as *const u8), (*(peer)).peer_type);
        }
    }
}

// source line 539
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_get_peer_link_id(mut peer: *mut dp_peer) -> u8 {
    let mut link_id: u8 = (((if (((((*(peer)).peer_type) == ((((1 as i32)) as u32)))) && (!((*(peer)).mld_peer).is_null())) { (((((*(peer)).link_id) as i32)).wrapping_add((1 as i32))) } else { (0 as i32) })) as u8);
    if ((((((link_id) as i32)) < ((1 as i32)))) || (((((link_id) as i32)) > ((4 as i32))))) {
        link_id = (0 as u8);
    }
    return link_id;
}

// source line 638
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_peer_vdev_list_add(mut soc: *mut dp_soc, mut vdev: *mut dp_vdev, mut peer: *mut dp_peer) {
    if (((*(peer)).peer_type) == ((((2 as i32)) as u32))) {
        return;
    }
    qdf_spin_lock_bh((((&raw mut (*(vdev)).peer_list_lock)) as *mut qdf_spinlock), ((b"dp_peer_vdev_list_add\0".as_ptr()) as *const u8));
    if (((0 as u32)) != (dp_peer_get_ref(soc, peer, (((12 as i32)) as u32)))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to get peer ref at MAP mac: %pM\0".as_ptr()) as *const u8), ((b"dp_peer_vdev_list_add\0".as_ptr()) as *const u8), (((&raw mut ((*(peer)).mac_addr).raw)) as *mut u8));
        qdf_spin_unlock_bh((((&raw mut (*(vdev)).peer_list_lock)) as *mut qdf_spinlock));
        return;
    }
    if (((((3 as i32)) as u32)) == ((*(vdev)).opmode)) {
        if (({ let __lp = ((&raw mut ((*(peer)).peer_list_elem).tqe_next)) as *mut *mut dp_peer; let __v: *mut dp_peer = (*((((&raw mut (*(vdev)).peer_list)) as *mut __anon_rec_3b32604b96ca))).tqh_first; *__lp = __v; __v }) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer))) {
            ((*((*((((&raw mut (*(vdev)).peer_list)) as *mut __anon_rec_3b32604b96ca))).tqh_first)).peer_list_elem).tqe_prev = (((&raw mut ((*(peer)).peer_list_elem).tqe_next)) as *mut *mut dp_peer);
        } else {
            (*((((&raw mut (*(vdev)).peer_list)) as *mut __anon_rec_3b32604b96ca))).tqh_last = (((&raw mut ((*(peer)).peer_list_elem).tqe_next)) as *mut *mut dp_peer);
        }
        (*((((&raw mut (*(vdev)).peer_list)) as *mut __anon_rec_3b32604b96ca))).tqh_first = peer;
        ((*(peer)).peer_list_elem).tqe_prev = (((&raw mut (*((((&raw mut (*(vdev)).peer_list)) as *mut __anon_rec_3b32604b96ca))).tqh_first)) as *mut *mut dp_peer);
    } else {
        ((*(peer)).peer_list_elem).tqe_next = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
        ((*(peer)).peer_list_elem).tqe_prev = (*((((&raw mut (*(vdev)).peer_list)) as *mut __anon_rec_3b32604b96ca))).tqh_last;
        (*((*((((&raw mut (*(vdev)).peer_list)) as *mut __anon_rec_3b32604b96ca))).tqh_last)) = peer;
        (*((((&raw mut (*(vdev)).peer_list)) as *mut __anon_rec_3b32604b96ca))).tqh_last = (((&raw mut ((*(peer)).peer_list_elem).tqe_next)) as *mut *mut dp_peer);
    }
    { let __lp = ((&raw mut (*(vdev)).num_peers)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    qdf_spin_unlock_bh((((&raw mut (*(vdev)).peer_list_lock)) as *mut qdf_spinlock));
}

// source line 663
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_peer_vdev_list_remove(mut soc: *mut dp_soc, mut vdev: *mut dp_vdev, mut peer: *mut dp_peer) {
    let mut found: u8 = (0 as u8);
    let mut tmppeer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    if (((*(peer)).peer_type) == ((((2 as i32)) as u32))) {
        return;
    }
    qdf_spin_lock_bh((((&raw mut (*(vdev)).peer_list_lock)) as *mut qdf_spinlock), ((b"dp_peer_vdev_list_remove\0".as_ptr()) as *const u8));
    {
        tmppeer = (*((((&raw mut (*((*(peer)).vdev)).peer_list)) as *mut __anon_rec_3b32604b96ca))).tqh_first;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut dp_peer = ((*(tmppeer)).peer_list_elem).tqe_next; tmppeer = __v; __v }; }
            if !(!(tmppeer).is_null()) { break '__kf_loop_1; }
            if ((tmppeer) == (peer)) {
                found = (((1 as i32)) as u8);
                break '__kf_loop_1;
            }
        }
    }
    if (found) != 0 {
        {
            if ((((*(peer)).peer_list_elem).tqe_next) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer))) {
                ((*(((*(peer)).peer_list_elem).tqe_next)).peer_list_elem).tqe_prev = ((*(peer)).peer_list_elem).tqe_prev;
            } else {
                (*((((&raw mut (*((*(peer)).vdev)).peer_list)) as *mut __anon_rec_3b32604b96ca))).tqh_last = ((*(peer)).peer_list_elem).tqe_prev;
            }
            (*(((*(peer)).peer_list_elem).tqe_prev)) = ((*(peer)).peer_list_elem).tqe_next;
            {
                ((*(peer)).peer_list_elem).tqe_next = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
            }
            {
                ((*(peer)).peer_list_elem).tqe_prev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut dp_peer);
            }
        }
        dp_peer_unref_delete(peer, (((12 as i32)) as u32));
        { let __lp = ((&raw mut (*(vdev)).num_peers)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    } else {
        __qdf_trace_noop((((129 as i32)) as u32), ((b"%pK: peer:%pK not found in vdev:%pK peerlist:%pK\0".as_ptr()) as *const u8), soc, peer, vdev, (((&raw mut (*((*(peer)).vdev)).peer_list)) as *mut __anon_rec_3b32604b96ca));
    }
    qdf_spin_unlock_bh((((&raw mut (*(vdev)).peer_list_lock)) as *mut qdf_spinlock));
}

// source line 694
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_txrx_peer_attach_add(mut soc: *mut dp_soc, mut peer: *mut dp_peer, mut txrx_peer: *mut dp_txrx_peer) {
    qdf_spin_lock_bh((((&raw mut (*(soc)).peer_map_lock)) as *mut qdf_spinlock), ((b"dp_txrx_peer_attach_add\0".as_ptr()) as *const u8));
    (*(peer)).txrx_peer = txrx_peer;
    dp_txrx_peer::__bf_set_bss_peer(((txrx_peer) as *mut dp_txrx_peer), dp_peer::__bf_get_bss_peer(((peer) as *const dp_peer)));
    if (((((*(peer)).peer_id) as i32)) == ((65535 as i32))) {
        qdf_spin_unlock_bh((((&raw mut (*(soc)).peer_map_lock)) as *mut qdf_spinlock));
        return;
    }
    (*(txrx_peer)).peer_id = (*(peer)).peer_id;
    {
        if (!(!((*((*(soc)).peer_id_to_obj_map).wrapping_offset(((*(peer)).peer_id) as isize))).is_null())) {
        }
    }
    qdf_spin_unlock_bh((((&raw mut (*(soc)).peer_map_lock)) as *mut qdf_spinlock));
}

// source line 736
unsafe extern "C" fn dp_peer_id_unmap_and_add(mut soc: *mut dp_soc, mut peer_id: u16, mut peer: *mut dp_peer) {
    let mut old_peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    '__lbl_fail_ret: {
        old_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
        old_peer = dp_peer_get_ref_by_id(soc, peer_id, (((12 as i32)) as u32));
        if (!(!(old_peer).is_null())) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Fail to get old_peer by id %d\0".as_ptr()) as *const u8), ((b"dp_peer_id_unmap_and_add\0".as_ptr()) as *const u8), ((peer_id) as i32));
            break '__lbl_fail_ret;
        }
        if (dp_peer::__bf_get_valid(((old_peer) as *const dp_peer))) != 0 {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: old_peer is still valid\0".as_ptr()) as *const u8), ((b"dp_peer_id_unmap_and_add\0".as_ptr()) as *const u8));
            dp_peer_unref_delete(old_peer, (((12 as i32)) as u32));
            break '__lbl_fail_ret;
        }
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: peer id %d, unmap old peer(%pM), add new peer(%pM)\0".as_ptr()) as *const u8), ((b"dp_peer_id_unmap_and_add\0".as_ptr()) as *const u8), ((peer_id) as i32), (((&raw mut ((*(old_peer)).mac_addr).raw)) as *mut u8), (((&raw mut ((*(peer)).mac_addr).raw)) as *mut u8));
        dp_rx_peer_unmap_handler(soc, peer_id, (*((*(old_peer)).vdev)).vdev_id, (((&raw mut ((*(old_peer)).mac_addr).raw)) as *mut u8), (0 as u8), (!((0 as u32))));
        dp_peer_unref_delete(old_peer, (((12 as i32)) as u32));
        qdf_spin_lock_bh((((&raw mut (*(soc)).peer_map_lock)) as *mut qdf_spinlock), ((b"dp_peer_id_unmap_and_add\0".as_ptr()) as *const u8));
        if !((*((*(soc)).peer_id_to_obj_map).wrapping_offset((peer_id) as isize))).is_null() {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: old_peer still not been unmapped\0".as_ptr()) as *const u8), ((b"dp_peer_id_unmap_and_add\0".as_ptr()) as *const u8));
            qdf_spin_unlock_bh((((&raw mut (*(soc)).peer_map_lock)) as *mut qdf_spinlock));
            break '__lbl_fail_ret;
        }
        (*((*(soc)).peer_id_to_obj_map).wrapping_offset((peer_id) as isize)) = peer;
        if !((*(peer)).txrx_peer).is_null() {
            (*((*(peer)).txrx_peer)).peer_id = peer_id;
        }
        qdf_spin_unlock_bh((((&raw mut (*(soc)).peer_map_lock)) as *mut qdf_spinlock));
        {
            if core::hint::likely(!(soc).is_null()) {
                { let __lp = ((&raw mut (((*(soc)).stats).t2h_msg_stats).peer_unmap_add)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
            }
        }
        return;
    } // label: fail_ret
    (*(peer)).peer_id = (((65535 as i32)) as u16);
    dp_peer_unref_delete(peer, (((12 as i32)) as u32));
    dp_trigger_recovery(soc, (((45 as i32)) as u32));
}

// source line 796
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_peer_find_id_to_obj_add(mut soc: *mut dp_soc, mut peer: *mut dp_peer, mut peer_id: u16) {
    {
        if (!(((((peer_id) as u32)) <= ((*(soc)).max_peer_id)))) {
        }
    }
    qdf_spin_lock_bh((((&raw mut (*(soc)).peer_map_lock)) as *mut qdf_spinlock), ((b"dp_peer_find_id_to_obj_add\0".as_ptr()) as *const u8));
    (*(peer)).peer_id = peer_id;
    if (((0 as u32)) != (dp_peer_get_ref(soc, peer, (((12 as i32)) as u32)))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to get peer ref at MAP mac: %pM peer_id %u\0".as_ptr()) as *const u8), ((b"dp_peer_find_id_to_obj_add\0".as_ptr()) as *const u8), (((&raw mut ((*(peer)).mac_addr).raw)) as *mut u8), ((peer_id) as i32));
        qdf_spin_unlock_bh((((&raw mut (*(soc)).peer_map_lock)) as *mut qdf_spinlock));
        return;
    }
    if (!(!((*((*(soc)).peer_id_to_obj_map).wrapping_offset((peer_id) as isize))).is_null())) {
        (*((*(soc)).peer_id_to_obj_map).wrapping_offset((peer_id) as isize)) = peer;
        if !((*(peer)).txrx_peer).is_null() {
            (*((*(peer)).txrx_peer)).peer_id = peer_id;
        }
        qdf_spin_unlock_bh((((&raw mut (*(soc)).peer_map_lock)) as *mut qdf_spinlock));
    } else {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer %pK(%pM)map failed, id %d mapped to peer %pK, Stats: peer(map %u unmap %u invalid unmap %u) mld per(map %u unmap %u)\0".as_ptr()) as *const u8), ((b"dp_peer_find_id_to_obj_add\0".as_ptr()) as *const u8), peer, (((&raw mut ((*(peer)).mac_addr).raw)) as *mut u8), ((peer_id) as i32), (*((*(soc)).peer_id_to_obj_map).wrapping_offset((peer_id) as isize)), (((*(soc)).stats).t2h_msg_stats).peer_map, (((((*(soc)).stats).t2h_msg_stats).peer_unmap).wrapping_sub((((*(soc)).stats).t2h_msg_stats).ml_peer_unmap)), (((*(soc)).stats).t2h_msg_stats).invalid_peer_unmap, (((*(soc)).stats).t2h_msg_stats).ml_peer_map, (((*(soc)).stats).t2h_msg_stats).ml_peer_unmap);
        qdf_spin_unlock_bh((((&raw mut (*(soc)).peer_map_lock)) as *mut qdf_spinlock));
        dp_peer_id_unmap_and_add(soc, peer_id, peer);
    }
}

// source line 839
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_peer_find_id_to_obj_remove(mut soc: *mut dp_soc, mut peer_id: u16) {
    let mut peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    {
        if (!(((((peer_id) as u32)) <= ((*(soc)).max_peer_id)))) {
        }
    }
    qdf_spin_lock_bh((((&raw mut (*(soc)).peer_map_lock)) as *mut qdf_spinlock), ((b"dp_peer_find_id_to_obj_remove\0".as_ptr()) as *const u8));
    peer = (*((*(soc)).peer_id_to_obj_map).wrapping_offset((peer_id) as isize));
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to get peer during peer id obj map remove\0".as_ptr()) as *const u8), ((b"dp_peer_find_id_to_obj_remove\0".as_ptr()) as *const u8));
        qdf_spin_unlock_bh((((&raw mut (*(soc)).peer_map_lock)) as *mut qdf_spinlock));
        return;
    }
    (*(peer)).peer_id = (((65535 as i32)) as u16);
    if !((*(peer)).txrx_peer).is_null() {
        (*((*(peer)).txrx_peer)).peer_id = (((65535 as i32)) as u16);
    }
    (*((*(soc)).peer_id_to_obj_map).wrapping_offset((peer_id) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    dp_peer_unref_delete(peer, (((12 as i32)) as u32));
    qdf_spin_unlock_bh((((&raw mut (*(soc)).peer_map_lock)) as *mut qdf_spinlock));
}

// source line 1054
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_peer_mec_hash_attach(mut soc: *mut dp_soc) -> u32 {
    return (0 as u32);
}

// source line 1059
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_peer_mec_hash_detach(mut soc: *mut dp_soc) {
}

// source line 2274
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_peer_free_ast_entry(mut soc: *mut dp_soc, mut ast_entry: *mut dp_ast_entry) {
}

// source line 2279
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_peer_unlink_ast_entry(mut soc: *mut dp_soc, mut ast_entry: *mut dp_ast_entry, mut peer: *mut dp_peer) {
}

// source line 2285
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_peer_ast_hash_remove(mut soc: *mut dp_soc, mut ase: *mut dp_ast_entry) {
}

// source line 2290
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_peer_ast_hash_find_by_vdevid(mut soc: *mut dp_soc, mut ast_mac_addr: *mut u8, mut vdev_id: u8) -> *mut dp_ast_entry {
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_ast_entry);
}

// source line 2297
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_peer_add_ast(mut soc: *mut dp_soc, mut peer: *mut dp_peer, mut mac_addr: *mut u8, mut r#type: u32, mut flags: u32) -> u32 {
    return (((16 as i32)) as u32);
}

// source line 2306
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_peer_del_ast(mut soc: *mut dp_soc, mut ast_entry: *mut dp_ast_entry) {
}

// source line 2310
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_peer_update_ast(mut soc: *mut dp_soc, mut peer: *mut dp_peer, mut ast_entry: *mut dp_ast_entry, mut flags: u32) -> i32 {
    return (1 as i32);
}

// source line 2316
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_peer_ast_hash_find_soc(mut soc: *mut dp_soc, mut ast_mac_addr: *mut u8) -> *mut dp_ast_entry {
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_ast_entry);
}

// source line 2322
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_peer_ast_hash_find_soc_by_type(mut soc: *mut dp_soc, mut ast_mac_addr: *mut u8, mut r#type: u32) -> *mut dp_ast_entry {
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_ast_entry);
}

// source line 2331
#[inline(always)]
unsafe extern "C" fn dp_peer_host_add_map_ast(mut soc: *mut dp_soc, mut peer_id: u16, mut mac_addr: *mut u8, mut hw_peer_id: u16, mut vdev_id: u8, mut ast_hash: u16, mut is_wds: u8) -> u32 {
    return (0 as u32);
}

// source line 2339
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_peer_ast_hash_find_by_pdevid(mut soc: *mut dp_soc, mut ast_mac_addr: *mut u8, mut pdev_id: u8) -> *mut dp_ast_entry {
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_ast_entry);
}

// source line 2346
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_peer_ast_hash_attach(mut soc: *mut dp_soc) -> u32 {
    return (0 as u32);
}

// source line 2351
#[inline(always)]
unsafe extern "C" fn dp_peer_map_ast(mut soc: *mut dp_soc, mut peer: *mut dp_peer, mut mac_addr: *mut u8, mut hw_peer_id: u16, mut vdev_id: u8, mut ast_hash: u16, mut is_wds: u8) -> u32 {
    return (0 as u32);
}

// source line 2362
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_peer_ast_hash_detach(mut soc: *mut dp_soc) {
}

// source line 2366
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_peer_ast_set_type(mut soc: *mut dp_soc, mut ast_entry: *mut dp_ast_entry, mut r#type: u32) {
}

// source line 2372
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_peer_ast_get_pdev_id(mut soc: *mut dp_soc, mut ast_entry: *mut dp_ast_entry) -> u8 {
    return (((255 as i32)) as u8);
}

// source line 2378
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_peer_ast_get_next_hop(mut soc: *mut dp_soc, mut ast_entry: *mut dp_ast_entry) -> u8 {
    return (((255 as i32)) as u8);
}

// source line 2384
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_peer_ast_send_wds_del(mut soc: *mut dp_soc, mut ast_entry: *mut dp_ast_entry, mut peer: *mut dp_peer) {
}

// source line 2391
#[inline(always)]
unsafe extern "C" fn dp_peer_unmap_ipa_evt(mut soc: *mut dp_soc, mut peer_id: u16, mut vdev_id: u8, mut mac_addr: *mut u8) {
}

// source line 2502
unsafe extern "C" fn dp_peer_clean_wds_entries(mut soc: *mut dp_soc, mut peer: *mut dp_peer, mut free_wds_count: u32) {
    let mut ast_entry: *mut dp_ast_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_ast_entry);
    let mut temp_ast_entry: *mut dp_ast_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_ast_entry);
    qdf_spin_lock_bh((((&raw mut (*(soc)).ast_lock)) as *mut qdf_spinlock), ((b"dp_peer_clean_wds_entries\0".as_ptr()) as *const u8));
    {
        ast_entry = (*((((&raw mut (*(peer)).ast_entry_list)) as *mut __anon_rec_9b1582fa70c3))).tqh_first;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut dp_ast_entry = temp_ast_entry; ast_entry = __v; __v }; }
            if !(((!(ast_entry).is_null()) && (({ { let __v: *mut dp_ast_entry = ((*(ast_entry)).ase_list_elem).tqe_next; temp_ast_entry = __v; __v }; (1 as i32) }) != 0))) { break '__kf_loop_1; }
            dp_peer_unlink_ast_entry(soc, ast_entry, peer);
            if (*(ast_entry)).is_mapped {
                (*((*(soc)).ast_table).wrapping_offset(((*(ast_entry)).ast_idx) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_ast_entry);
            }
            dp_peer_free_ast_entry(soc, ast_entry);
        }
    }
    (*(peer)).self_ast_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_ast_entry);
    qdf_spin_unlock_bh((((&raw mut (*(soc)).ast_lock)) as *mut qdf_spinlock));
}

// source line 2535
unsafe extern "C" fn dp_peer_ast_free_entry_by_mac(mut soc: *mut dp_soc, mut peer: *mut dp_peer, mut vdev_id: u8, mut mac_addr: *mut u8) -> i32 {
    let mut ast_entry: *mut dp_ast_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_ast_entry);
    let mut cookie: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut cb: Option<unsafe extern "C" fn(*mut cdp_ctrl_objmgr_psoc, *mut cdp_soc, *mut core::ffi::c_void, u32)> = (Option::<unsafe extern "C" fn(*mut cdp_ctrl_objmgr_psoc, *mut cdp_soc, *mut core::ffi::c_void, u32)>::None);
    qdf_spin_lock_bh((((&raw mut (*(soc)).ast_lock)) as *mut qdf_spinlock), ((b"dp_peer_ast_free_entry_by_mac\0".as_ptr()) as *const u8));
    ast_entry = dp_peer_ast_hash_find_by_vdevid(soc, mac_addr, vdev_id);
    if (!(!(ast_entry).is_null())) {
        qdf_spin_unlock_bh((((&raw mut (*(soc)).ast_lock)) as *mut qdf_spinlock));
        return (17 as i32);
    } else {
        if (*(ast_entry)).is_mapped {
            (*((*(soc)).ast_table).wrapping_offset(((*(ast_entry)).ast_idx) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_ast_entry);
        }
    }
    cb = (*(ast_entry)).callback;
    cookie = (*(ast_entry)).cookie;
    dp_peer_unlink_ast_entry(soc, ast_entry, peer);
    dp_peer_free_ast_entry(soc, ast_entry);
    qdf_spin_unlock_bh((((&raw mut (*(soc)).ast_lock)) as *mut qdf_spinlock));
    if (cb).is_some() {
        ((cb).unwrap_unchecked())((*(soc)).ctrl_psoc, dp_soc_to_cdp_soc(soc), cookie, (0 as u32));
    }
    return (0 as i32);
}

// source line 2579
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_peer_find_hash_erase(mut soc: *mut dp_soc) {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) <= (((*(soc)).peer_hash).mask))) { break '__kf_loop_1; }
            if (!((((*(((((((*(soc)).peer_hash).bins).wrapping_offset((i) as isize))) as *mut __anon_rec_07dfa068f968))).tqh_first) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer))))) {
                let mut peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
                let mut peer_next: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
                {
                    peer = (*(((((((*(soc)).peer_hash).bins).wrapping_offset((i) as isize))) as *mut __anon_rec_07dfa068f968))).tqh_first;
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut dp_peer = peer_next; peer = __v; __v }; }
                        if !(((!(peer).is_null()) && (({ { let __v: *mut dp_peer = ((*(peer)).hash_list_elem).tqe_next; peer_next = __v; __v }; (1 as i32) }) != 0))) { break '__kf_loop_2; }
                        qdf_atomic_init((((&raw mut (*(peer)).ref_cnt)) as *mut atomic_t));
                        {
                            i = (0 as i32);
                            let mut __kf_first_3: bool = true;
                            '__kf_loop_3: loop {
                                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                if !(((i) < ((31 as i32)))) { break '__kf_loop_3; }
                                qdf_atomic_init((((((((&raw mut (*(peer)).mod_refs)) as *mut atomic_t)).wrapping_offset((i) as isize))) as *mut atomic_t));
                            }
                        }
                        qdf_atomic_inc((((&raw mut (*(peer)).ref_cnt)) as *mut atomic_t));
                        qdf_atomic_inc((((((((&raw mut (*(peer)).mod_refs)) as *mut atomic_t)).wrapping_offset(((12 as i32)) as isize))) as *mut atomic_t));
                        dp_peer_unref_delete(peer, (((12 as i32)) as u32));
                    }
                }
            }
        }
    }
}

// source line 2622
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_peer_ast_table_detach(mut soc: *mut dp_soc) {
    if !((*(soc)).ast_table).is_null() {
        __qdf_mem_free((((*(soc)).ast_table) as *mut core::ffi::c_void));
        (*(soc)).ast_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut dp_ast_entry);
    }
}

// source line 2630
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_peer_find_map_detach(mut soc: *mut dp_soc) {
    let mut peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    let mut i: u32 = (0 as u32);
    if !((*(soc)).peer_id_to_obj_map).is_null() {
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(soc)).max_peer_id))) { break '__kf_loop_1; }
                peer = (*((*(soc)).peer_id_to_obj_map).wrapping_offset((i) as isize));
                if !(peer).is_null() {
                    dp_peer_unref_delete(peer, (((12 as i32)) as u32));
                }
            }
        }
        __qdf_mem_free((((*(soc)).peer_id_to_obj_map) as *mut core::ffi::c_void));
        (*(soc)).peer_id_to_obj_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut dp_peer);
        qdf_spinlock_destroy((((&raw mut (*(soc)).peer_map_lock)) as *mut qdf_spinlock));
    }
}

// source line 2648
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_peer_find_attach(mut soc: *mut dp_soc) -> u32 {
    let mut status: u32 = 0 as u32;
    '__lbl_map_detach: {
        '__lbl_hash_detach: {
            '__lbl_ast_table_detach: {
                status = dp_peer_find_map_attach(soc);
                if (!((((0 as u32)) == (status)))) {
                    return status;
                }
                status = dp_peer_find_hash_attach(soc);
                if (!((((0 as u32)) == (status)))) {
                    break '__lbl_map_detach;
                }
                status = dp_peer_ast_table_attach(soc);
                if (!((((0 as u32)) == (status)))) {
                    break '__lbl_hash_detach;
                }
                status = dp_peer_ast_hash_attach(soc);
                if (!((((0 as u32)) == (status)))) {
                    break '__lbl_ast_table_detach;
                }
                status = dp_peer_mec_hash_attach(soc);
                if (((0 as u32)) == (status)) {
                    dp_soc_wds_attach(soc);
                    return status;
                }
                dp_peer_ast_hash_detach(soc);
            } // label: ast_table_detach
            dp_peer_ast_table_detach(soc);
        } // label: hash_detach
        dp_peer_find_hash_detach(soc);
    } // label: map_detach
    dp_peer_find_map_detach(soc);
    return status;
    0 as u32
}

// source line 2761
#[inline(always)]
unsafe extern "C" fn dp_peer_find_add_id(mut soc: *mut dp_soc, mut peer_mac_addr: *mut u8, mut peer_id: u16, mut hw_peer_id: u16, mut vdev_id: u8, mut peer_type: u32) -> *mut dp_peer {
    let mut peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    let mut peer_info: cdp_peer_info = { let mut __init: cdp_peer_info = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
    {
        if (!(((((peer_id) as u32)) <= ((*(soc)).max_peer_id)))) {
        }
    }
    { let mut _peer_info: *mut cdp_peer_info = (((&raw mut (peer_info))) as *mut cdp_peer_info);
{
    (*(_peer_info)).vdev_id = vdev_id;
    (*(_peer_info)).mac_addr = peer_mac_addr;
    (*(_peer_info)).mac_addr_is_aligned = ((0 as i32)) != 0;
    (*(_peer_info)).peer_type = peer_type;
}
 };
    peer = dp_peer_hash_find_wrapper(soc, (((&raw mut (peer_info))) as *mut cdp_peer_info), (((12 as i32)) as u32));
    __qdf_trace_noop((((129 as i32)) as u32), ((b"%pK: peer %pK ID %d vid %d mac %pM\0".as_ptr()) as *const u8), soc, peer, ((peer_id) as i32), ((vdev_id) as i32), peer_mac_addr);
    if !(peer).is_null() {
        qdf_trace_msg((((129 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: %pK: ref_cnt: %d\0".as_ptr()) as *const u8), ((b"dp_peer_find_add_id\0".as_ptr()) as *const u8), soc, qdf_atomic_read((((&raw mut (*(peer)).ref_cnt)) as *mut atomic_t)));
        if dp_peer_state_cmp(peer, (((3 as i32)) as u32)) {
            dp_peer_unref_delete(peer, (((12 as i32)) as u32));
            qdf_trace_msg((((69 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: Peer %pK[%pM] logical delete state vid %d\0".as_ptr()) as *const u8), ((b"dp_peer_find_add_id\0".as_ptr()) as *const u8), peer, peer_mac_addr, ((vdev_id) as i32));
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
        }
        if (((((*(peer)).peer_id) as i32)) == ((65535 as i32))) {
            if (!((((*(peer)).peer_type) == ((((2 as i32)) as u32))))) {
                dp_monitor_peer_tid_peer_id_update(soc, peer, peer_id);
            }
        } else {
            dp_peer_unref_delete(peer, (((12 as i32)) as u32));
            {
                {
                }
            }
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
        }
        dp_peer_find_id_to_obj_add(soc, peer, peer_id);
        if (((*(soc)).arch_ops).dp_partner_chips_map).is_some() {
            ((((*(soc)).arch_ops).dp_partner_chips_map).unwrap_unchecked())(soc, peer, peer_id);
        }
        dp_peer_update_state(soc, peer, (((2 as i32)) as u32));
        return peer;
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
}

// source line 2818
#[inline(always)]
unsafe extern "C" fn __dp_peer_event_notify(mut soc: *mut dp_soc, mut event: u32, mut peer_id: u16, mut vdev_id: u8, mut peer_mac_addr: *mut u8) -> u32 {
    if (!(((*(((*(soc)).cdp_soc).ol_ops)).dp_peer_event_notify).is_some())) {
        return (0 as u32);
    }
    return (((*(((*(soc)).cdp_soc).ol_ops)).dp_peer_event_notify).unwrap_unchecked())(dp_soc_to_cdp_soc_t(soc), event, peer_id, vdev_id, peer_mac_addr);
}

// source line 2842
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_gen_ml_peer_id(mut soc: *mut dp_soc, mut peer_id: u16) -> u16 {
    return ((((((((peer_id) as u32)) & ((*(soc)).peer_id_mask))) | ((((((1 as i32)) << (((*(soc)).peer_id_shift) as u32))) as u32)))) as u16);
}

// source line 2858
unsafe extern "C" fn dp_rx_mlo_update_ast_idx(mut vdev: *mut dp_vdev, mut hw_peer_id: u16, mut ast_hash: u16) {
    (*(vdev)).bss_ast_hash = ast_hash;
    (*(vdev)).bss_ast_idx = hw_peer_id;
}

// source line 2867
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_mlo_peer_map_handler(mut soc: *mut dp_soc, mut peer_id: u16, mut peer_mac_addr: *mut u8, mut mlo_flow_info: *mut dp_mlo_flow_override_info, mut mlo_link_info: *mut dp_mlo_link_info) -> u32 {
    let mut peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    let mut hw_peer_id: u16 = ((*(mlo_flow_info).wrapping_offset(((0 as i32)) as isize))).ast_idx;
    let mut ast_hash: u16 = ((((*(mlo_flow_info).wrapping_offset(((0 as i32)) as isize))).cache_set_num) as u16);
    let mut vdev_id: u8 = (0 as u8);
    let mut is_wds: u8 = (0 as u8);
    let mut i: i32 = 0 as i32;
    let mut ml_peer_id: u16 = dp_gen_ml_peer_id(soc, peer_id);
    let mut r#type: u32 = (((1 as i32)) as u32);
    let mut err: u32 = (0 as u32);
    let mut primary_soc: *mut dp_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc);
    dp_cfg_event_record_peer_map_unmap_evt(soc, (((13 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer), peer_mac_addr, (((1 as i32)) as u8), peer_id, ml_peer_id, (0 as u16), vdev_id);
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: mlo_peer_map_event (soc:%pK): peer_id %d ml_peer_id %d, peer_mac %pM\0".as_ptr()) as *const u8), ((b"dp_rx_mlo_peer_map_handler\0".as_ptr()) as *const u8), soc, ((peer_id) as i32), ((ml_peer_id) as i32), peer_mac_addr);
    {
        if core::hint::likely(!(soc).is_null()) {
            { let __lp = ((&raw mut (((*(soc)).stats).t2h_msg_stats).ml_peer_map)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            if ((((((*(mlo_link_info).wrapping_offset((i) as isize))).peer_chip_id) as i32)) == (((dp_get_chip_id(soc)) as i32))) {
                vdev_id = ((*(mlo_link_info).wrapping_offset((i) as isize))).vdev_id;
                break '__kf_loop_1;
            }
        }
    }
    peer = dp_peer_find_add_id(soc, peer_mac_addr, ml_peer_id, hw_peer_id, vdev_id, (((2 as i32)) as u32));
    if !(peer).is_null() {
        if (((((((3 as i32)) as u32)) == ((*((*(peer)).vdev)).opmode))) && (((qdf_mem_cmp((((((&raw mut ((*(peer)).mac_addr).raw)) as *mut u8)) as *const core::ffi::c_void), (((((&raw mut ((*((*(peer)).vdev)).mld_mac_addr).raw)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u64))) != ((0 as i32))))) {
            qdf_trace_msg((((129 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: %pK: STA vdev bss_peer!!!!\0".as_ptr()) as *const u8), ((b"dp_rx_mlo_peer_map_handler\0".as_ptr()) as *const u8), soc);
            dp_peer::__bf_set_bss_peer(((peer) as *mut dp_peer), (((1 as i32)) as u16));
            if !((*(peer)).txrx_peer).is_null() {
                dp_txrx_peer::__bf_set_bss_peer((((*(peer)).txrx_peer) as *mut dp_txrx_peer), (((1 as i32)) as u16));
            }
        }
        if (((*((*(peer)).vdev)).opmode) == ((((3 as i32)) as u32))) {
            dp_rx_mlo_update_ast_idx((*(peer)).vdev, hw_peer_id, ast_hash);
        }
        if (!(!((*(peer)).self_ast_entry).is_null())) {
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Add self ast from map %pM\0".as_ptr()) as *const u8), ((b"dp_rx_mlo_peer_map_handler\0".as_ptr()) as *const u8), peer_mac_addr);
            dp_peer_add_ast(soc, peer, peer_mac_addr, r#type, (0 as u32));
        }
        primary_soc = (*((*((*(peer)).vdev)).pdev)).soc;
        if (((((hal_reo_shared_qaddr_is_enable((*(primary_soc)).hal_soc)) as i32)) != 0) && (!(((*((*(peer)).rx_tid).wrapping_offset(((0 as i32)) as isize))).hw_qdesc_vaddr_unaligned).is_null())) {
            hal_reo_shared_qaddr_write((*(primary_soc)).hal_soc, ml_peer_id, (0 as i32), ((*((*(peer)).rx_tid).wrapping_offset(((0 as i32)) as isize))).hw_qdesc_paddr);
            hal_reo_shared_qaddr_write((*(primary_soc)).hal_soc, ml_peer_id, (16 as i32), ((*((*(peer)).rx_tid).wrapping_offset(((16 as i32)) as isize))).hw_qdesc_paddr);
        }
        __dp_peer_event_notify(soc, (0 as u32), (*(peer)).peer_id, (*((*(peer)).vdev)).vdev_id, (((&raw mut ((*(peer)).mac_addr).raw)) as *mut u8));
    }
    if (!(!(primary_soc).is_null())) {
        primary_soc = soc;
    }
    err = dp_peer_map_ast(soc, peer, peer_mac_addr, hw_peer_id, vdev_id, ast_hash, is_wds);
    if ((((!(peer).is_null()) && (((((*(soc)).ast_offload_support) as i32)) != 0))) && (((((*(soc)).host_ast_db_enable) as i32)) != 0)) {
        dp_peer_host_add_map_ast(primary_soc, ml_peer_id, peer_mac_addr, hw_peer_id, vdev_id, ast_hash, is_wds);
    }
    return err;
}

// source line 3013
unsafe extern "C" fn dp_tx_ppeds_cfg_astidx_cache_mapping(mut soc: *mut dp_soc, mut vdev: *mut dp_vdev, mut peer_map: bool) {
}

// source line 3020
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_peer_map_handler(mut soc: *mut dp_soc, mut peer_id: u16, mut hw_peer_id: u16, mut vdev_id: u8, mut peer_mac_addr: *mut u8, mut ast_hash: u16, mut is_wds: u8) -> u32 {
    let mut peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    let mut vdev: *mut dp_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
    let mut r#type: u32 = (((1 as i32)) as u32);
    let mut err: u32 = (0 as u32);
    dp_cfg_event_record_peer_map_unmap_evt(soc, (((11 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer), peer_mac_addr, (((1 as i32)) as u8), peer_id, (0 as u16), (0 as u16), vdev_id);
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: peer_map_event (soc:%pK): peer_id %d, hw_peer_id %d, peer_mac %pM, vdev_id %d\0".as_ptr()) as *const u8), ((b"dp_rx_peer_map_handler\0".as_ptr()) as *const u8), soc, ((peer_id) as i32), ((hw_peer_id) as i32), peer_mac_addr, ((vdev_id) as i32));
    {
        if core::hint::likely(!(soc).is_null()) {
            { let __lp = ((&raw mut (((*(soc)).stats).t2h_msg_stats).peer_map)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
        }
    }
    if (is_wds) != 0 {
        if (!((*(soc)).ast_offload_support)) {
            peer = dp_peer_get_ref_by_id(soc, peer_id, (((13 as i32)) as u32));
            err = dp_peer_map_ast(soc, peer, peer_mac_addr, hw_peer_id, vdev_id, ast_hash, is_wds);
            if !(peer).is_null() {
                dp_peer_unref_delete(peer, (((13 as i32)) as u32));
            }
        }
    } else {
        if (((!((*(soc)).ast_offload_support))) && (((((((hw_peer_id) as i32)) < ((0 as i32)))) || (((((hw_peer_id) as i32)) >= (wlan_cfg_get_max_ast_idx((*(soc)).wlan_cfg_ctx))))))) {
            qdf_trace_msg((((129 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: invalid hw_peer_id: %d\0".as_ptr()) as *const u8), ((b"dp_rx_peer_map_handler\0".as_ptr()) as *const u8), soc, ((hw_peer_id) as i32));
            {
                {
                    { {
}
_printk(((b"\x013Assertion failed! %s:%s %s:%d\n\0".as_ptr()) as *const u8), ((b"0\0".as_ptr()) as *mut u8), ((b"dp_rx_peer_map_handler\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_peer.c\0".as_ptr()) as *mut u8), (3063 as i32)) };
                    dump_stack();
                    {
                        {
                        }
                    }
                }
            }
        }
        peer = dp_peer_find_add_id(soc, peer_mac_addr, peer_id, hw_peer_id, vdev_id, (((1 as i32)) as u32));
        if !(peer).is_null() {
            let mut peer_map: bool = ((1 as i32)) != 0;
            (*(peer)).ast_hash = ast_hash;
            (*(peer)).ast_idx = hw_peer_id;
            vdev = (*(peer)).vdev;
            if (((((((((3 as i32)) as u32)) == ((*(vdev)).opmode))) && ((!((dp_peer::__bf_get_is_tdls_peer(((peer) as *const dp_peer))) != 0))))) || ((((((*(vdev)).opmode) == ((((7 as i32)) as u32)))) && ((!((qdf_mem_cmp((((((&raw mut ((*(peer)).mac_addr).raw)) as *mut u8)) as *const core::ffi::c_void), (((((&raw mut ((*(vdev)).mac_addr).raw)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u64))) != 0)))))) {
                if (((((*(vdev)).opmode) == ((((7 as i32)) as u32)))) || (((qdf_mem_cmp((((((&raw mut ((*(peer)).mac_addr).raw)) as *mut u8)) as *const core::ffi::c_void), (((((&raw mut ((*(vdev)).mac_addr).raw)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u64))) != ((0 as i32))))) {
                    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: %pK: vdev bss_peer\0".as_ptr()) as *const u8), ((b"dp_rx_peer_map_handler\0".as_ptr()) as *const u8), soc);
                    dp_peer::__bf_set_bss_peer(((peer) as *mut dp_peer), (((1 as i32)) as u16));
                    if !((*(peer)).txrx_peer).is_null() {
                        dp_txrx_peer::__bf_set_bss_peer((((*(peer)).txrx_peer) as *mut dp_txrx_peer), (((1 as i32)) as u16));
                    }
                }
                qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: bss ast_hash 0x%x, ast_index 0x%x\0".as_ptr()) as *const u8), ((b"dp_rx_peer_map_handler\0".as_ptr()) as *const u8), ((ast_hash) as i32), ((hw_peer_id) as i32));
                (*(vdev)).bss_ast_hash = ast_hash;
                (*(vdev)).bss_ast_idx = hw_peer_id;
                dp_tx_ppeds_cfg_astidx_cache_mapping(soc, vdev, peer_map);
            }
            if (((!((*(soc)).ast_offload_support))) && ((!(!((*(peer)).self_ast_entry).is_null())))) {
                qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Add self ast from map %pM\0".as_ptr()) as *const u8), ((b"dp_rx_peer_map_handler\0".as_ptr()) as *const u8), peer_mac_addr);
                dp_peer_add_ast(soc, peer, peer_mac_addr, r#type, (0 as u32));
            }
            if (((((((hal_reo_shared_qaddr_is_enable((*(soc)).hal_soc)) as i32)) != 0) && (!(((*((*(peer)).rx_tid).wrapping_offset(((0 as i32)) as isize))).hw_qdesc_vaddr_unaligned).is_null()))) && ((!((((((*(peer)).peer_type) == ((((1 as i32)) as u32)))) && (!((*(peer)).mld_peer).is_null())))))) {
                add_entry_write_list(soc, peer, (0 as u32));
                hal_reo_shared_qaddr_write((*(soc)).hal_soc, peer_id, (0 as i32), ((*((*(peer)).rx_tid).wrapping_offset(((0 as i32)) as isize))).hw_qdesc_paddr);
                add_entry_write_list(soc, peer, (((16 as i32)) as u32));
                hal_reo_shared_qaddr_write((*(soc)).hal_soc, peer_id, (16 as i32), ((*((*(peer)).rx_tid).wrapping_offset(((16 as i32)) as isize))).hw_qdesc_paddr);
            }
            __dp_peer_event_notify(soc, (0 as u32), (*(peer)).peer_id, (*((*(peer)).vdev)).vdev_id, (((&raw mut ((*(peer)).mac_addr).raw)) as *mut u8));
        }
        err = dp_peer_map_ast(soc, peer, peer_mac_addr, hw_peer_id, vdev_id, ast_hash, is_wds);
    }
    dp_rx_reset_roaming_peer(soc, vdev_id, peer_mac_addr);
    if ((((((*(soc)).ast_offload_support) as i32)) != 0) && (((((*(soc)).host_ast_db_enable) as i32)) != 0)) {
        dp_peer_host_add_map_ast(soc, peer_id, peer_mac_addr, hw_peer_id, vdev_id, ast_hash, is_wds);
    }
    return err;
}

// source line 3168
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_peer_unmap_handler(mut soc: *mut dp_soc, mut peer_id: u16, mut vdev_id: u8, mut mac_addr: *mut u8, mut is_wds: u8, mut free_wds_count: u32) {
    let mut peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    let mut vdev: *mut dp_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
    {
        if core::hint::likely(!(soc).is_null()) {
            { let __lp = ((&raw mut (((*(soc)).stats).t2h_msg_stats).peer_unmap)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
        }
    }
    if ((((((*(soc)).ast_offload_support) as i32)) != 0) && ((((is_wds) as i32)) != 0)) {
        if (!((*(soc)).host_ast_db_enable)) {
            return;
        }
    }
    peer = __dp_peer_get_ref_by_id(soc, peer_id, (((13 as i32)) as u32));
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Received unmap event for invalid peer_id %u\0".as_ptr()) as *const u8), ((b"dp_rx_peer_unmap_handler\0".as_ptr()) as *const u8), ((peer_id) as i32));
        {
            if core::hint::likely(!(soc).is_null()) {
                { let __lp = ((&raw mut (((*(soc)).stats).t2h_msg_stats).invalid_peer_unmap)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
            }
        }
        return;
    }
    vdev = (*(peer)).vdev;
    if !((*(peer)).txrx_peer).is_null() {
        let mut params: cdp_txrx_peer_params_update = { let mut __init: cdp_txrx_peer_params_update = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
        (params).vdev_id = (*(vdev)).vdev_id;
        (params).peer_mac = (((&raw mut ((*(peer)).mac_addr).raw)) as *mut u8);
        (params).chip_id = dp_get_chip_id(soc);
        (params).pdev_id = (*((*(vdev)).pdev)).pdev_id;
        dp_wdi_event_handler((((300 as i32)) as u32), soc, (((((&raw mut (params))) as *mut cdp_txrx_peer_params_update)) as *mut core::ffi::c_void), peer_id, ((1 as i32)).wrapping_neg(), (*((*(vdev)).pdev)).pdev_id);
    }
    soc = (*((*((*(peer)).vdev)).pdev)).soc;
    if (is_wds) != 0 {
        if (!((dp_peer_ast_free_entry_by_mac(soc, peer, vdev_id, mac_addr)) != 0)) {
            dp_peer_unmap_ipa_evt(soc, peer_id, vdev_id, mac_addr);
            dp_peer_unref_delete(peer, (((13 as i32)) as u32));
            return;
        }
        qdf_trace_msg((((69 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: AST entry not found with peer %pK peer_id %u peer_mac %pM mac_addr %pM vdev_id %u next_hop %u\0".as_ptr()) as *const u8), ((b"dp_rx_peer_unmap_handler\0".as_ptr()) as *const u8), peer, (((*(peer)).peer_id) as i32), (((&raw mut ((*(peer)).mac_addr).raw)) as *mut u8), mac_addr, ((vdev_id) as i32), ((is_wds) as i32));
        dp_peer_unref_delete(peer, (((13 as i32)) as u32));
        return;
    }
    dp_peer_clean_wds_entries(soc, peer, free_wds_count);
    dp_cfg_event_record_peer_map_unmap_evt(soc, (((12 as i32)) as u32), peer, mac_addr, (0 as u8), peer_id, (0 as u16), (0 as u16), vdev_id);
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: peer_unmap_event (soc:%pK) peer_id %d peer %pK\0".as_ptr()) as *const u8), ((b"dp_rx_peer_unmap_handler\0".as_ptr()) as *const u8), soc, ((peer_id) as i32), peer);
    dp_peer_rx_reo_shared_qaddr_delete(soc, peer);
    vdev = (*(peer)).vdev;
    if (((((((3 as i32)) as u32)) == ((*(vdev)).opmode))) && ((!((dp_peer::__bf_get_is_tdls_peer(((peer) as *const dp_peer))) != 0)))) {
        let mut peer_map: bool = ((0 as i32)) != 0;
        dp_tx_ppeds_cfg_astidx_cache_mapping(soc, vdev, peer_map);
    }
    dp_peer_find_id_to_obj_remove(soc, peer_id);
    if (((*(soc)).arch_ops).dp_partner_chips_unmap).is_some() {
        ((((*(soc)).arch_ops).dp_partner_chips_unmap).unwrap_unchecked())(soc, peer_id);
    }
    (*(peer)).peer_id = (((65535 as i32)) as u16);
    if (!((*(soc)).ast_offload_support)) {
        dp_peer_reset_flowq_map(peer);
    }
    if (((!(wlan_cfg_is_ipa_enabled((*(soc)).wlan_cfg_ctx)))) && (((*(((*(soc)).cdp_soc).ol_ops)).peer_unmap_event).is_some())) {
        (((*(((*(soc)).cdp_soc).ol_ops)).peer_unmap_event).unwrap_unchecked())((*(soc)).ctrl_psoc, peer_id, vdev_id, mac_addr);
    }
    dp_update_vdev_stats_on_peer_unmap(vdev, peer);
    __dp_peer_event_notify(soc, (((1 as i32)) as u32), peer_id, (*((*(peer)).vdev)).vdev_id, (((&raw mut ((*(peer)).mac_addr).raw)) as *mut u8));
    dp_peer_update_state(soc, peer, (((4 as i32)) as u32));
    dp_peer_unref_delete(peer, (((13 as i32)) as u32));
    dp_peer_unref_delete(peer, (((12 as i32)) as u32));
}

// source line 3301
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_freq_to_band(mut freq: u32) -> u32 {
    if ((((freq) >= (((*(channel_map).wrapping_offset(((0 as i32)) as isize))).center_freq))) && (((freq) <= (((*(channel_map).wrapping_offset(((13 as i32)) as isize))).center_freq)))) {
        return (((1 as i32)) as u32);
    } else {
        if ((((((freq) >= (((*(channel_map).wrapping_offset(((14 as i32)) as isize))).center_freq))) && (((freq) <= (((*(channel_map).wrapping_offset(((41 as i32)) as isize))).center_freq))))) || (((0 as i32)) != 0)) {
            return (((2 as i32)) as u32);
        } else {
            if REG_IS_6GHZ_FREQ(((freq) as u16)) {
                return (((3 as i32)) as u32);
            }
        }
    }
    return (0 as u32);
}

// source line 3312
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_map_link_id_band(mut peer: *mut dp_peer) {
    let mut txrx_peer: *mut dp_txrx_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_txrx_peer);
    let mut band: u32 = 0 as u32;
    txrx_peer = dp_get_txrx_peer(peer);
    if !(txrx_peer).is_null() {
        band = dp_freq_to_band((*(peer)).freq);
        (*((((&raw mut (*(txrx_peer)).band)) as *mut u8)).wrapping_offset(((((((*(peer)).link_id) as i32)).wrapping_add((1 as i32)))) as isize)) = ((band) as u8);
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Band(Freq: %u): %u mapped to Link ID: %u\0".as_ptr()) as *const u8), ((b"dp_map_link_id_band\0".as_ptr()) as *const u8), (*(peer)).freq, band, (((*(peer)).link_id) as i32));
    } else {
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: txrx_peer NULL for peer: %pM\0".as_ptr()) as *const u8), ((b"dp_map_link_id_band\0".as_ptr()) as *const u8), (((&raw mut ((*(peer)).mac_addr).raw)) as *mut u8));
    }
}

// source line 3330
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_peer_ext_evt(mut soc: *mut dp_soc, mut info: *mut dp_peer_ext_evt_info) -> u32 {
    let mut peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    let mut peer_info: cdp_peer_info = { let mut __init: cdp_peer_info = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
    {
        if (!((((((*(info)).peer_id) as u32)) <= ((*(soc)).max_peer_id)))) {
        }
    }
    { let mut _peer_info: *mut cdp_peer_info = (((&raw mut (peer_info))) as *mut cdp_peer_info);
{
    (*(_peer_info)).vdev_id = (*(info)).vdev_id;
    (*(_peer_info)).mac_addr = (*(info)).peer_mac_addr;
    (*(_peer_info)).mac_addr_is_aligned = ((0 as i32)) != 0;
    (*(_peer_info)).peer_type = (((1 as i32)) as u32);
}
 };
    peer = dp_peer_hash_find_wrapper(soc, (((&raw mut (peer_info))) as *mut cdp_peer_info), (((12 as i32)) as u32));
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer NULL, id %u, MAC %pM, vdev_id %u\0".as_ptr()) as *const u8), ((b"dp_rx_peer_ext_evt\0".as_ptr()) as *const u8), (((*(info)).peer_id) as i32), (*(info)).peer_mac_addr, (((*(info)).vdev_id) as i32));
        return (((16 as i32)) as u32);
    }
    (*(peer)).link_id = (*(info)).link_id;
    (*(peer)).link_id_valid = (*(info)).link_id_valid;
    if ((*(peer)).freq) != 0 {
        dp_map_link_id_band(peer);
    }
    dp_peer_unref_delete(peer, (((12 as i32)) as u32));
    return (0 as u32);
}

// source line 3361
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_mlo_peer_unmap_handler(mut soc: *mut dp_soc, mut peer_id: u16) {
    let mut ml_peer_id: u16 = dp_gen_ml_peer_id(soc, peer_id);
    let mut mac_addr: [u8; 6] = { let mut __init: [u8; 6] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut vdev_id: u8 = (((255 as i32)) as u8);
    let mut is_wds: u8 = (0 as u8);
    dp_cfg_event_record_peer_map_unmap_evt(soc, (((14 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer), (((&raw mut (mac_addr))) as *mut u8), (0 as u8), peer_id, (0 as u16), (0 as u16), vdev_id);
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: MLO peer_unmap_event (soc:%pK) peer_id %d\0".as_ptr()) as *const u8), ((b"dp_rx_mlo_peer_unmap_handler\0".as_ptr()) as *const u8), soc, ((peer_id) as i32));
    {
        if core::hint::likely(!(soc).is_null()) {
            { let __lp = ((&raw mut (((*(soc)).stats).t2h_msg_stats).ml_peer_unmap)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
        }
    }
    dp_rx_peer_unmap_handler(soc, ml_peer_id, vdev_id, (((&raw mut (mac_addr))) as *mut u8), is_wds, (!((0 as u32))));
}

// source line 3383
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_peer_find_detach(mut soc: *mut dp_soc) {
    dp_soc_wds_detach(soc);
    dp_peer_find_map_detach(soc);
    dp_peer_find_hash_detach(soc);
    dp_peer_ast_hash_detach(soc);
    dp_peer_ast_table_detach(soc);
    dp_peer_mec_hash_detach(soc);
}

// source line 3401
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_peer_rx_init(mut pdev: *mut dp_pdev, mut peer: *mut dp_peer) {
    dp_peer_rx_tid_setup(peer);
    (*(peer)).active_ba_session_cnt = (0 as u16);
    (*(peer)).hw_buffer_size = (0 as u16);
    (*(peer)).kill_256_sessions = (0 as u8);
    if !((*(peer)).txrx_peer).is_null() {
        ((*((((&raw mut (*((*(peer)).txrx_peer)).security)) as *mut __anon_rec_d8e238ae8c7e)).wrapping_offset(((1 as i32)) as isize))).sec_type = { let __lp = ((&raw mut ((*((((&raw mut (*((*(peer)).txrx_peer)).security)) as *mut __anon_rec_d8e238ae8c7e)).wrapping_offset(((0 as i32)) as isize))).sec_type)) as *mut u32; let __v: u32 = (0 as u32); *__lp = __v; __v };
    }
}

// source line 3420
unsafe extern "C" fn dp_peer_rx_init_reorder_queue(mut pdev: *mut dp_pdev, mut peer: *mut dp_peer) {
    let mut soc: *mut dp_soc = (*(pdev)).soc;
    let mut mld_peer: *mut dp_peer = (*(peer)).mld_peer;
    let mut rx_tid: *mut dp_rx_tid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_tid);
    let mut ba_window_size: u32 = 0 as u32;
    let mut tid: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    if dp_get_peer_vdev_roaming_in_progress(peer) {
        return;
    }
    tid = (((16 as i32)) as u32);
    rx_tid = (((((*(mld_peer)).rx_tid).wrapping_offset((tid) as isize))) as *mut dp_rx_tid);
    ba_window_size = (((if (((*(rx_tid)).ba_status) == ((1 as i32))) { (((*(rx_tid)).ba_win_size) as i32) } else { (1 as i32) })) as u32);
    status = dp_peer_rx_reorder_queue_setup(soc, peer, (((((1 as u64)) << ((tid) as u32))) as u32), ba_window_size);
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: peer %pK %pM type %d setup tid %d ba_win_size %d%s\0".as_ptr()) as *const u8), ((b"dp_peer_rx_init_reorder_queue\0".as_ptr()) as *const u8), peer, (((&raw mut ((*(peer)).mac_addr).raw)) as *mut u8), (*(peer)).peer_type, tid, ba_window_size, (if (((0 as u32)) == (status)) { ((b" SUCCESS\0".as_ptr()) as *mut u8) } else { ((b" FAILED\0".as_ptr()) as *mut u8) }));
    {
        tid = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = tid; let __nv = (__old).wrapping_add(1); tid = __nv; __old }; }
            if !(((tid) < ((((16 as i32)) as u32)))) { break '__kf_loop_1; }
            rx_tid = (((((*(mld_peer)).rx_tid).wrapping_offset((tid) as isize))) as *mut dp_rx_tid);
            ba_window_size = (((if (((*(rx_tid)).ba_status) == ((1 as i32))) { (((*(rx_tid)).ba_win_size) as i32) } else { (1 as i32) })) as u32);
            status = dp_peer_rx_reorder_queue_setup(soc, peer, (((((1 as u64)) << ((tid) as u32))) as u32), ba_window_size);
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: peer %pK %pM type %d setup tid %d ba_win_size %d%s\0".as_ptr()) as *const u8), ((b"dp_peer_rx_init_reorder_queue\0".as_ptr()) as *const u8), peer, (((&raw mut ((*(peer)).mac_addr).raw)) as *mut u8), (*(peer)).peer_type, tid, ba_window_size, (if (((0 as u32)) == (status)) { ((b" SUCCESS\0".as_ptr()) as *mut u8) } else { ((b" FAILED\0".as_ptr()) as *mut u8) }));
        }
    }
}

// source line 3457
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_peer_rx_init_wrapper(mut pdev: *mut dp_pdev, mut peer: *mut dp_peer, mut setup_info: *mut cdp_peer_setup_info) {
    if ((!(setup_info).is_null()) && ((!((cdp_peer_setup_info::__bf_get_is_first_link(((setup_info) as *const cdp_peer_setup_info))) != 0)))) {
        dp_peer_rx_init_reorder_queue(pdev, peer);
    } else {
        dp_peer_rx_init(pdev, peer);
    }
}

// source line 3473
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_peer_cleanup(mut vdev: *mut dp_vdev, mut peer: *mut dp_peer) {
    let mut vdev_opmode: u32 = 0 as u32;
    let mut vdev_mac_addr: [u8; 6] = core::mem::zeroed::<[u8; 6]>();
    let mut pdev: *mut dp_pdev = (*(vdev)).pdev;
    let mut soc: *mut dp_soc = (*(pdev)).soc;
    vdev_opmode = (*(vdev)).opmode;
    if (!((((*(peer)).peer_type) == ((((2 as i32)) as u32))))) {
        dp_monitor_peer_tx_cleanup(vdev, peer);
    }
    if ((vdev_opmode) != ((((4 as i32)) as u32))) {
        dp_peer_rx_cleanup(vdev, peer);
    }
    dp_peer_rx_tids_destroy(peer);
    if (((((*(peer)).peer_type) == ((((1 as i32)) as u32)))) && (!((*(peer)).mld_peer).is_null())) {
        dp_link_peer_del_mld_peer(peer);
    }
    if (((*(peer)).peer_type) == ((((2 as i32)) as u32))) {
        dp_mld_peer_deinit_link_peers_info(peer);
    }
    qdf_mem_copy((((((&raw mut (vdev_mac_addr))) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*(vdev)).mac_addr).raw)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    if ((*(((*(soc)).cdp_soc).ol_ops)).peer_unref_delete).is_some() {
        (((*(((*(soc)).cdp_soc).ol_ops)).peer_unref_delete).unwrap_unchecked())((*(soc)).ctrl_psoc, (*((*(vdev)).pdev)).pdev_id, (((&raw mut ((*(peer)).mac_addr).raw)) as *mut u8), (((&raw mut (vdev_mac_addr))) as *mut u8), vdev_opmode);
    }
}

// source line 3509
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_set_key_sec_type_wifi3(mut soc: *mut cdp_soc_t, mut vdev_id: u8, mut peer_mac: *mut u8, mut sec_type: u32, mut is_unicast: bool) -> u32 {
    let mut peer: *mut dp_peer = dp_peer_get_tgt_peer_hash_find(((soc) as *mut dp_soc), peer_mac, (0 as i32), vdev_id, (((7 as i32)) as u32));
    let mut sec_index: i32 = 0 as i32;
    if (!(!(peer).is_null())) {
        __qdf_trace_noop((((129 as i32)) as u32), ((b"%pK: Peer is NULL!\n\0".as_ptr()) as *const u8), soc);
        return (((16 as i32)) as u32);
    }
    if (!(!((*(peer)).txrx_peer).is_null())) {
        dp_peer_unref_delete(peer, (((7 as i32)) as u32));
        __qdf_trace_noop((((129 as i32)) as u32), ((b"%pK: txrx peer is NULL!\n\0".as_ptr()) as *const u8), soc);
        return (((16 as i32)) as u32);
    }
    qdf_trace_msg((((129 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: %pK: key sec spec for peer %pK %pM: %s key of type %d\0".as_ptr()) as *const u8), ((b"dp_set_key_sec_type_wifi3\0".as_ptr()) as *const u8), soc, peer, (((&raw mut ((*(peer)).mac_addr).raw)) as *mut u8), (if (((is_unicast) as i32)) != 0 { ((b"ucast\0".as_ptr()) as *mut u8) } else { ((b"mcast\0".as_ptr()) as *mut u8) }), sec_type);
    sec_index = (if (((is_unicast) as i32)) != 0 { (1 as i32) } else { (0 as i32) });
    ((*((((&raw mut (*((*(peer)).txrx_peer)).security)) as *mut __anon_rec_d8e238ae8c7e)).wrapping_offset((sec_index) as isize))).sec_type = sec_type;
    dp_peer_unref_delete(peer, (((7 as i32)) as u32));
    return (0 as u32);
}

// source line 3543
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_sec_ind_handler(mut soc: *mut dp_soc, mut peer_id: u16, mut sec_type: u32, mut is_unicast: i32, mut michael_key: *mut u32, mut rx_pn: *mut u32) {
    let mut peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    let mut txrx_peer: *mut dp_txrx_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_txrx_peer);
    let mut sec_index: i32 = 0 as i32;
    peer = dp_peer_get_ref_by_id(soc, peer_id, (((13 as i32)) as u32));
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((129 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Couldn't find peer from ID %d - skipping security inits\0".as_ptr()) as *const u8), ((b"dp_rx_sec_ind_handler\0".as_ptr()) as *const u8), ((peer_id) as i32));
        return;
    }
    txrx_peer = dp_get_txrx_peer(peer);
    if (!(!(txrx_peer).is_null())) {
        qdf_trace_msg((((129 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Couldn't find txrx peer from ID %d - skipping security inits\0".as_ptr()) as *const u8), ((b"dp_rx_sec_ind_handler\0".as_ptr()) as *const u8), ((peer_id) as i32));
        return;
    }
    qdf_trace_msg((((129 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: %pK: sec spec for peer %pK %pM: %s key of type %d\0".as_ptr()) as *const u8), ((b"dp_rx_sec_ind_handler\0".as_ptr()) as *const u8), soc, peer, (((&raw mut ((*(peer)).mac_addr).raw)) as *mut u8), (if (is_unicast) != 0 { ((b"ucast\0".as_ptr()) as *mut u8) } else { ((b"mcast\0".as_ptr()) as *mut u8) }), sec_type);
    sec_index = (if (is_unicast) != 0 { (1 as i32) } else { (0 as i32) });
    ((*((((&raw mut (*((*(peer)).txrx_peer)).security)) as *mut __anon_rec_d8e238ae8c7e)).wrapping_offset((sec_index) as isize))).sec_type = sec_type;
    dp_peer_unref_delete(peer, (((13 as i32)) as u32));
}

// source line 3782
unsafe extern "C" fn dp_peer_set_bw(mut soc: *mut dp_soc, mut txrx_peer: *mut dp_txrx_peer, mut set_bw: u32) {
    if (!(!(txrx_peer).is_null())) {
        return;
    }
    (*(txrx_peer)).bw = set_bw;
    match ((set_bw) as i128) {
        3 | 7 => '__kf_sw_1: {
            (*(txrx_peer)).mpdu_retry_threshold = (*((*(soc)).wlan_cfg_ctx)).mpdu_retry_threshold_2;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            (*(txrx_peer)).mpdu_retry_threshold = (*((*(soc)).wlan_cfg_ctx)).mpdu_retry_threshold_1;
            break '__kf_sw_1;
        },
    }
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Peer id: %u: BW: %u, mpdu retry threshold: %u\0".as_ptr()) as *const u8), ((b"dp_peer_set_bw\0".as_ptr()) as *const u8), (((*(txrx_peer)).peer_id) as i32), (*(txrx_peer)).bw, (((*(txrx_peer)).mpdu_retry_threshold) as i32));
}

// source line 3852
unsafe extern "C" fn dp_mon_update_conn_info(mut peer: *mut dp_peer, mut sta_desc: *mut ol_txrx_desc_type) {
}

// source line 3859
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_register_peer(mut soc_hdl: *mut cdp_soc_t, mut pdev_id: u8, mut sta_desc: *mut ol_txrx_desc_type) -> u32 {
    let mut peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    let mut soc: *mut dp_soc = cdp_soc_t_to_dp_soc(soc_hdl);
    peer = dp_peer_find_hash_find(soc, (((&raw mut ((*(sta_desc)).peer_addr).bytes)) as *mut u8), (0 as i32), (((255 as i32)) as u8), (((7 as i32)) as u32));
    if (!(!(peer).is_null())) {
        return (((5 as i32)) as u32);
    }
    qdf_spin_lock_bh((((&raw mut (*(peer)).peer_info_lock)) as *mut qdf_spinlock), ((b"dp_register_peer\0".as_ptr()) as *const u8));
    (*(peer)).state = (((2 as i32)) as u32);
    if (((*((*(peer)).vdev)).opmode) == ((((3 as i32)) as u32))) {
        dp_mon_update_conn_info(peer, sta_desc);
    }
    qdf_spin_unlock_bh((((&raw mut (*(peer)).peer_info_lock)) as *mut qdf_spinlock));
    dp_peer_set_bw(soc, (*(peer)).txrx_peer, (*(sta_desc)).bw);
    dp_rx_flush_rx_cached(peer, ((0 as i32)) != 0);
    if (((((((*(peer)).peer_type) == ((((1 as i32)) as u32)))) && (!((*(peer)).mld_peer).is_null()))) && ((((dp_peer::__bf_get_first_link(((peer) as *const dp_peer))) as i32)) != 0)) {
        qdf_trace_msg((((129 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: register for mld peer%pM\0".as_ptr()) as *const u8), ((b"dp_register_peer\0".as_ptr()) as *const u8), (((&raw mut ((*((*(peer)).mld_peer)).mac_addr).raw)) as *mut u8));
        qdf_spin_lock_bh((((&raw mut (*((*(peer)).mld_peer)).peer_info_lock)) as *mut qdf_spinlock), ((b"dp_register_peer\0".as_ptr()) as *const u8));
        (*((*(peer)).mld_peer)).state = (*(peer)).state;
        qdf_spin_unlock_bh((((&raw mut (*((*(peer)).mld_peer)).peer_info_lock)) as *mut qdf_spinlock));
        dp_rx_flush_rx_cached((*(peer)).mld_peer, ((0 as i32)) != 0);
    }
    dp_peer_unref_delete(peer, (((7 as i32)) as u32));
    return (0 as u32);
}

// source line 3897
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_peer_state_update(mut soc_hdl: *mut cdp_soc_t, mut peer_mac: *mut u8, mut state: u32) -> u32 {
    let mut peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    let mut soc: *mut dp_soc = cdp_soc_t_to_dp_soc(soc_hdl);
    peer = dp_peer_find_hash_find(soc, peer_mac, (0 as i32), (((255 as i32)) as u8), (((7 as i32)) as u32));
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((129 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: Failed to find peer[%pM]\0".as_ptr()) as *const u8), ((b"dp_peer_state_update\0".as_ptr()) as *const u8), soc, peer_mac);
        return (((16 as i32)) as u32);
    }
    (*(peer)).state = state;
    dp_peer::__bf_set_authorize(((peer) as *mut dp_peer), (((if ((state) == ((((3 as i32)) as u32))) { (1 as i32) } else { (0 as i32) })) as u16));
    if !((*(peer)).txrx_peer).is_null() {
        dp_txrx_peer::__bf_set_authorize((((*(peer)).txrx_peer) as *mut dp_txrx_peer), ((dp_peer::__bf_get_authorize(((peer) as *const dp_peer))) as u8));
    }
    qdf_trace_msg((((129 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: peer %pK MAC %pM state %d\0".as_ptr()) as *const u8), ((b"dp_peer_state_update\0".as_ptr()) as *const u8), peer, (((&raw mut ((*(peer)).mac_addr).raw)) as *mut u8), (*(peer)).state);
    if (((((((*(peer)).peer_type) == ((((1 as i32)) as u32)))) && (!((*(peer)).mld_peer).is_null()))) && ((((dp_peer::__bf_get_first_link(((peer) as *const dp_peer))) as i32)) != 0)) {
        (*((*(peer)).mld_peer)).state = (*(peer)).state;
        dp_txrx_peer::__bf_set_authorize((((*((*(peer)).mld_peer)).txrx_peer) as *mut dp_txrx_peer), ((dp_peer::__bf_get_authorize(((peer) as *const dp_peer))) as u8));
        qdf_trace_msg((((129 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: mld peer %pK MAC %pM state %d\0".as_ptr()) as *const u8), ((b"dp_peer_state_update\0".as_ptr()) as *const u8), (*(peer)).mld_peer, (((&raw mut ((*((*(peer)).mld_peer)).mac_addr).raw)) as *mut u8), (*((*(peer)).mld_peer)).state);
    }
    dp_peer_unref_delete(peer, (((7 as i32)) as u32));
    return (0 as u32);
}

// source line 3996
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_clear_peer(mut soc_hdl: *mut cdp_soc_t, mut pdev_id: u8, mut peer_addr: qdf_mac_addr) -> u32 {
    let mut peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    let mut soc: *mut dp_soc = cdp_soc_t_to_dp_soc(soc_hdl);
    peer = dp_peer_find_hash_find(soc, (((&raw mut (peer_addr).bytes)) as *mut u8), (0 as i32), (((255 as i32)) as u8), (((7 as i32)) as u32));
    if (!(!(peer).is_null())) {
        return (((5 as i32)) as u32);
    }
    if (!((dp_peer::__bf_get_valid(((peer) as *const dp_peer))) != 0)) {
        dp_peer_unref_delete(peer, (((7 as i32)) as u32));
        return (((5 as i32)) as u32);
    }
    dp_clear_peer_internal(soc, peer);
    dp_peer_unref_delete(peer, (((7 as i32)) as u32));
    return (0 as u32);
}

// source line 4017
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_get_vdevid(mut soc_hdl: *mut cdp_soc_t, mut peer_mac: *mut u8, mut peer_type: u32, mut vdev_id: *mut u8) -> u32 {
    let mut peer_info: cdp_peer_info = { let mut __init: cdp_peer_info = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
    let mut soc: *mut dp_soc = cdp_soc_t_to_dp_soc(soc_hdl);
    let mut peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    { let mut _peer_info: *mut cdp_peer_info = (((&raw mut (peer_info))) as *mut cdp_peer_info);
{
    (*(_peer_info)).vdev_id = (((255 as i32)) as u8);
    (*(_peer_info)).mac_addr = peer_mac;
    (*(_peer_info)).mac_addr_is_aligned = ((0 as i32)) != 0;
    (*(_peer_info)).peer_type = peer_type;
}
 };
    peer = dp_peer_hash_find_wrapper(soc, (((&raw mut (peer_info))) as *mut cdp_peer_info), (((7 as i32)) as u32));
    if (!(!(peer).is_null())) {
        return (((16 as i32)) as u32);
    }
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: peer %pK vdev %pK vdev id %d\0".as_ptr()) as *const u8), ((b"dp_get_vdevid\0".as_ptr()) as *const u8), peer, (*(peer)).vdev, (((*((*(peer)).vdev)).vdev_id) as i32));
    (*(vdev_id)) = (*((*(peer)).vdev)).vdev_id;
    dp_peer_unref_delete(peer, (((7 as i32)) as u32));
    return (0 as u32);
}

// source line 4043
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_get_vdev_by_peer_addr(mut pdev_handle: *mut cdp_pdev, mut peer_addr: qdf_mac_addr) -> *mut cdp_vdev {
    let mut pdev: *mut dp_pdev = ((pdev_handle) as *mut dp_pdev);
    let mut peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    let mut vdev: *mut cdp_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_vdev);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((129 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: PDEV not found for peer_addr: %pM\0".as_ptr()) as *const u8), ((b"dp_get_vdev_by_peer_addr\0".as_ptr()) as *const u8), (((&raw mut (peer_addr).bytes)) as *mut u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_vdev);
    }
    peer = dp_peer_find_hash_find((*(pdev)).soc, (((&raw mut (peer_addr).bytes)) as *mut u8), (0 as i32), (((255 as i32)) as u8), (((7 as i32)) as u32));
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((63 as i32)) as u32), (((5 as i32)) as u32), ((b"PDEV not found for peer_addr: %pM\0".as_ptr()) as *const u8), (((&raw mut (peer_addr).bytes)) as *mut u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_vdev);
    }
    vdev = (((*(peer)).vdev) as *mut cdp_vdev);
    dp_peer_unref_delete(peer, (((7 as i32)) as u32));
    return vdev;
}

// source line 4071
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_get_vdev_for_peer(mut peer_handle: *mut core::ffi::c_void) -> *mut cdp_vdev {
    let mut peer: *mut dp_peer = ((peer_handle) as *mut dp_peer);
    qdf_trace_msg((((69 as i32)) as u32), (((8 as i32)) as u32), ((b"peer %pK vdev %pK\0".as_ptr()) as *const u8), peer, (*(peer)).vdev);
    return (((*(peer)).vdev) as *mut cdp_vdev);
}

// source line 4079
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_peer_get_peer_mac_addr(mut peer_handle: *mut core::ffi::c_void) -> *mut u8 {
    let mut peer: *mut dp_peer = ((peer_handle) as *mut dp_peer);
    let mut mac: *mut u8 = (((&raw mut ((*(peer)).mac_addr).raw)) as *mut u8);
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: peer %pK mac 0x%x 0x%x 0x%x 0x%x 0x%x 0x%x\0".as_ptr()) as *const u8), ((b"dp_peer_get_peer_mac_addr\0".as_ptr()) as *const u8), peer, (((*(mac).wrapping_offset(((0 as i32)) as isize))) as i32), (((*(mac).wrapping_offset(((1 as i32)) as isize))) as i32), (((*(mac).wrapping_offset(((2 as i32)) as isize))) as i32), (((*(mac).wrapping_offset(((3 as i32)) as isize))) as i32), (((*(mac).wrapping_offset(((4 as i32)) as isize))) as i32), (((*(mac).wrapping_offset(((5 as i32)) as isize))) as i32));
    return (((&raw mut ((*(peer)).mac_addr).raw)) as *mut u8);
}

// source line 4103
unsafe extern "C" fn dp_update_passthru_peer_ast_info(mut param: *mut cdp_peer_output_param, mut peer: *mut dp_peer) {
}

// source line 4110
#[inline(always)]
unsafe extern "C" fn dp_get_peer_details(mut soc_hdl: *mut cdp_soc_t, mut vdev_id: u8, mut peer_mac: *mut u8, mut peer_details: *mut cdp_peer_output_param, mut slowpath: bool) -> u32 {
    let mut soc: *mut dp_soc = cdp_soc_t_to_dp_soc(soc_hdl);
    let mut peer_info: cdp_peer_info = { let mut __init: cdp_peer_info = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
    let mut peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    let mut tgt_peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    { let mut _peer_info: *mut cdp_peer_info = (((&raw mut (peer_info))) as *mut cdp_peer_info);
{
    (*(_peer_info)).vdev_id = vdev_id;
    (*(_peer_info)).mac_addr = peer_mac;
    (*(_peer_info)).mac_addr_is_aligned = ((0 as i32)) != 0;
    (*(_peer_info)).peer_type = (((3 as i32)) as u32);
}
 };
    peer = dp_peer_hash_find_wrapper(soc, (((&raw mut (peer_info))) as *mut cdp_peer_info), (((7 as i32)) as u32));
    if (!(!(peer).is_null())) {
        return (((16 as i32)) as u32);
    }
    tgt_peer = dp_get_tgt_peer_from_peer(peer);
    (*(peer_details)).state = (*(tgt_peer)).state;
    (*(peer_details)).peer_id = (*(tgt_peer)).peer_id;
    dp_update_passthru_peer_ast_info(peer_details, tgt_peer);
    if slowpath {
        qdf_trace_msg((((129 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: peer %pK tgt_peer: %pK peer MAC %pM tgt peer MAC %pM tgt peer state %d\0".as_ptr()) as *const u8), ((b"dp_get_peer_details\0".as_ptr()) as *const u8), peer, tgt_peer, (((&raw mut ((*(peer)).mac_addr).raw)) as *mut u8), (((&raw mut ((*(tgt_peer)).mac_addr).raw)) as *mut u8), (*(tgt_peer)).state);
    }
    dp_peer_unref_delete(peer, (((7 as i32)) as u32));
    return (0 as u32);
}

// source line 4147
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_get_peer_state(mut soc_hdl: *mut cdp_soc_t, mut vdev_id: u8, mut peer_mac: *mut u8, mut slowpath: bool) -> i32 {
    let mut peer_state: u32 = 0 as u32;
    let mut soc: *mut dp_soc = cdp_soc_t_to_dp_soc(soc_hdl);
    let mut peer_info: cdp_peer_info = { let mut __init: cdp_peer_info = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
    let mut peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    let mut tgt_peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    { let mut _peer_info: *mut cdp_peer_info = (((&raw mut (peer_info))) as *mut cdp_peer_info);
{
    (*(_peer_info)).vdev_id = vdev_id;
    (*(_peer_info)).mac_addr = peer_mac;
    (*(_peer_info)).mac_addr_is_aligned = ((0 as i32)) != 0;
    (*(_peer_info)).peer_type = (((3 as i32)) as u32);
}
 };
    peer = dp_peer_hash_find_wrapper(soc, (((&raw mut (peer_info))) as *mut cdp_peer_info), (((7 as i32)) as u32));
    if (!(!(peer).is_null())) {
        return (0 as i32);
    }
    tgt_peer = dp_get_tgt_peer_from_peer(peer);
    peer_state = (*(tgt_peer)).state;
    if slowpath {
        qdf_trace_msg((((129 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: peer %pK tgt_peer: %pK peer MAC %pM tgt peer MAC %pM tgt peer state %d\0".as_ptr()) as *const u8), ((b"dp_get_peer_state\0".as_ptr()) as *const u8), peer, tgt_peer, (((&raw mut ((*(peer)).mac_addr).raw)) as *mut u8), (((&raw mut ((*(tgt_peer)).mac_addr).raw)) as *mut u8), (*(tgt_peer)).state);
    }
    dp_peer_unref_delete(peer, (((7 as i32)) as u32));
    return ((peer_state) as i32);
}

// source line 4180
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_local_peer_id_pool_init(mut pdev: *mut dp_pdev) {
    let mut i: i32 = 0 as i32;
    ((*(pdev)).local_peer_ids).freelist = (0 as u8);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((35 as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut ((*(pdev)).local_peer_ids).pool)) as *mut u8)).wrapping_offset((i) as isize)) = ((((i).wrapping_add((1 as i32)))) as u8);
            (*((((&raw mut ((*(pdev)).local_peer_ids).map)) as *mut *mut dp_peer)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
        }
    }
    i = (35 as i32);
    (*((((&raw mut ((*(pdev)).local_peer_ids).pool)) as *mut u8)).wrapping_offset((i) as isize)) = ((i) as u8);
    qdf_spinlock_create((((&raw mut ((*(pdev)).local_peer_ids).lock)) as *mut qdf_spinlock), ((b"dp_local_peer_id_pool_init\0".as_ptr()) as *const u8), (4197 as i32));
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Peer pool init\0".as_ptr()) as *const u8), ((b"dp_local_peer_id_pool_init\0".as_ptr()) as *const u8));
}

// source line 4201
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_local_peer_id_alloc(mut pdev: *mut dp_pdev, mut peer: *mut dp_peer) {
    let mut i: i32 = 0 as i32;
    qdf_spin_lock_bh((((&raw mut ((*(pdev)).local_peer_ids).lock)) as *mut qdf_spinlock), ((b"dp_local_peer_id_alloc\0".as_ptr()) as *const u8));
    i = ((((*(pdev)).local_peer_ids).freelist) as i32);
    if (((((*((((&raw mut ((*(pdev)).local_peer_ids).pool)) as *mut u8)).wrapping_offset((i) as isize))) as i32)) == (i)) {
        (*(peer)).local_id = (((65535 as i32)) as u16);
    } else {
        (*(peer)).local_id = ((i) as u16);
        ((*(pdev)).local_peer_ids).freelist = (*((((&raw mut ((*(pdev)).local_peer_ids).pool)) as *mut u8)).wrapping_offset((i) as isize));
        (*((((&raw mut ((*(pdev)).local_peer_ids).map)) as *mut *mut dp_peer)).wrapping_offset((i) as isize)) = peer;
    }
    qdf_spin_unlock_bh((((&raw mut ((*(pdev)).local_peer_ids).lock)) as *mut qdf_spinlock));
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: peer %pK, local id %d\0".as_ptr()) as *const u8), ((b"dp_local_peer_id_alloc\0".as_ptr()) as *const u8), peer, (((*(peer)).local_id) as i32));
}

// source line 4220
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_local_peer_id_free(mut pdev: *mut dp_pdev, mut peer: *mut dp_peer) {
    let mut i: i32 = (((*(peer)).local_id) as i32);
    if ((((i) == ((65535 as i32)))) || (((i) >= ((35 as i32))))) {
        return;
    }
    qdf_spin_lock_bh((((&raw mut ((*(pdev)).local_peer_ids).lock)) as *mut qdf_spinlock), ((b"dp_local_peer_id_free\0".as_ptr()) as *const u8));
    (*((((&raw mut ((*(pdev)).local_peer_ids).pool)) as *mut u8)).wrapping_offset((i) as isize)) = ((*(pdev)).local_peer_ids).freelist;
    ((*(pdev)).local_peer_ids).freelist = ((i) as u8);
    (*((((&raw mut ((*(pdev)).local_peer_ids).map)) as *mut *mut dp_peer)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    qdf_spin_unlock_bh((((&raw mut ((*(pdev)).local_peer_ids).lock)) as *mut qdf_spinlock));
}

// source line 4236
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_find_peer_exist_on_vdev(mut soc_hdl: *mut cdp_soc_t, mut vdev_id: u8, mut peer_addr: *mut u8) -> bool {
    let mut soc: *mut dp_soc = cdp_soc_t_to_dp_soc(soc_hdl);
    let mut peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    peer = dp_peer_find_hash_find(soc, peer_addr, (0 as i32), vdev_id, (((7 as i32)) as u32));
    if (!(!(peer).is_null())) {
        return ((0 as i32)) != 0;
    }
    dp_peer_unref_delete(peer, (((7 as i32)) as u32));
    return ((1 as i32)) != 0;
}

// source line 4252
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_find_peer_exist_on_other_vdev(mut soc_hdl: *mut cdp_soc_t, mut vdev_id: u8, mut peer_addr: *mut u8, mut max_bssid: u16) -> bool {
    let mut i: i32 = 0 as i32;
    let mut soc: *mut dp_soc = cdp_soc_t_to_dp_soc(soc_hdl);
    let mut peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((max_bssid) as i32)))) { break '__kf_loop_1; }
            if ((((vdev_id) as i32)) == (i)) {
                continue '__kf_loop_1;
            }
            peer = dp_peer_find_hash_find(soc, peer_addr, (0 as i32), ((i) as u8), (((7 as i32)) as u32));
            if !(peer).is_null() {
                qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Duplicate peer %pM already exist on vdev %d\0".as_ptr()) as *const u8), ((b"dp_find_peer_exist_on_other_vdev\0".as_ptr()) as *const u8), peer_addr, i);
                dp_peer_unref_delete(peer, (((7 as i32)) as u32));
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 4277
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_set_peer_as_tdls_peer(mut soc_hdl: *mut cdp_soc_t, mut vdev_id: u8, mut peer_mac: *mut u8, mut val: bool) {
    let mut soc: *mut dp_soc = cdp_soc_t_to_dp_soc(soc_hdl);
    let mut peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    peer = dp_peer_find_hash_find(soc, peer_mac, (0 as i32), vdev_id, (((7 as i32)) as u32));
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to find peer for:%pM\0".as_ptr()) as *const u8), ((b"dp_set_peer_as_tdls_peer\0".as_ptr()) as *const u8), peer_mac);
        return;
    }
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Set tdls flag %d for peer:%pM\0".as_ptr()) as *const u8), ((b"dp_set_peer_as_tdls_peer\0".as_ptr()) as *const u8), ((val) as i32), peer_mac);
    dp_peer::__bf_set_is_tdls_peer(((peer) as *mut dp_peer), ((val) as u16));
    dp_peer_unref_delete(peer, (((7 as i32)) as u32));
}

// source line 4306
#[inline(always)]
unsafe extern "C" fn dp_peer_param_reset_ast_idx(mut param: *mut cdp_peer_output_param) {
}

// source line 4353
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_get_info_by_peer_mac(mut soc_hdl: *mut cdp_soc_t, mut peer_mac: *mut u8, mut vdev_id: u8, mut param: *mut cdp_peer_output_param) {
    (*(param)).vdev_id = vdev_id;
    (*(param)).peer_id = (((65535 as i32)) as u16);
    dp_peer_param_reset_ast_idx(param);
    dp_get_peer_details(soc_hdl, vdev_id, peer_mac, param, ((0 as i32)) != 0);
}

// source line 4367
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_find_peer_exist(mut soc_hdl: *mut cdp_soc_t, mut pdev_id: u8, mut peer_addr: *mut u8) -> bool {
    let mut soc: *mut dp_soc = cdp_soc_t_to_dp_soc(soc_hdl);
    let mut peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    peer = dp_peer_find_hash_find(soc, peer_addr, (0 as i32), (((255 as i32)) as u8), (((7 as i32)) as u32));
    if !(peer).is_null() {
        dp_peer_unref_delete(peer, (((7 as i32)) as u32));
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 4384
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_set_michael_key(mut soc: *mut cdp_soc_t, mut vdev_id: u8, mut peer_mac: *mut u8, mut is_unicast: bool, mut key: *mut u32) -> u32 {
    let mut sec_index: u8 = (((if (((is_unicast) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) as u8);
    let mut peer: *mut dp_peer = dp_peer_get_tgt_peer_hash_find(((soc) as *mut dp_soc), peer_mac, (0 as i32), vdev_id, (((7 as i32)) as u32));
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((129 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: peer not found \0".as_ptr()) as *const u8), ((b"dp_set_michael_key\0".as_ptr()) as *const u8), soc);
        return (((16 as i32)) as u32);
    }
    qdf_mem_copy((((((((((&raw mut ((*((((&raw mut (*((*(peer)).txrx_peer)).security)) as *mut __anon_rec_d8e238ae8c7e)).wrapping_offset((sec_index) as isize))).michael_key)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as *mut core::ffi::c_void), ((key) as *const core::ffi::c_void), (((8 as i32)) as u32));
    dp_peer_unref_delete(peer, (((7 as i32)) as u32));
    return (0 as u32);
}

// source line 4409
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_vdev_bss_peer_ref_n_get(mut soc: *mut dp_soc, mut vdev: *mut dp_vdev, mut mod_id: u32) -> *mut dp_peer {
    let mut peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    qdf_spin_lock_bh((((&raw mut (*(vdev)).peer_list_lock)) as *mut qdf_spinlock), ((b"dp_vdev_bss_peer_ref_n_get\0".as_ptr()) as *const u8));
    {
        peer = (*((((&raw mut (*(vdev)).peer_list)) as *mut __anon_rec_3b32604b96ca))).tqh_first;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut dp_peer = ((*(peer)).peer_list_elem).tqe_next; peer = __v; __v }; }
            if !(!(peer).is_null()) { break '__kf_loop_1; }
            if (dp_peer::__bf_get_bss_peer(((peer) as *const dp_peer))) != 0 {
                break '__kf_loop_1;
            }
        }
    }
    if (!(!(peer).is_null())) {
        qdf_spin_unlock_bh((((&raw mut (*(vdev)).peer_list_lock)) as *mut qdf_spinlock));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    }
    if ((dp_peer_get_ref(soc, peer, mod_id)) == ((0 as u32))) {
        qdf_spin_unlock_bh((((&raw mut (*(vdev)).peer_list_lock)) as *mut qdf_spinlock));
        return peer;
    }
    qdf_spin_unlock_bh((((&raw mut (*(vdev)).peer_list_lock)) as *mut qdf_spinlock));
    return peer;
}

// source line 4435
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_sta_vdev_self_peer_ref_n_get(mut soc: *mut dp_soc, mut vdev: *mut dp_vdev, mut mod_id: u32) -> *mut dp_peer {
    let mut peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    if (((*(vdev)).opmode) != ((((3 as i32)) as u32))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    }
    qdf_spin_lock_bh((((&raw mut (*(vdev)).peer_list_lock)) as *mut qdf_spinlock), ((b"dp_sta_vdev_self_peer_ref_n_get\0".as_ptr()) as *const u8));
    {
        peer = (*((((&raw mut (*(vdev)).peer_list)) as *mut __anon_rec_3b32604b96ca))).tqh_first;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut dp_peer = ((*(peer)).peer_list_elem).tqe_next; peer = __v; __v }; }
            if !(!(peer).is_null()) { break '__kf_loop_1; }
            if (dp_peer::__bf_get_sta_self_peer(((peer) as *const dp_peer))) != 0 {
                break '__kf_loop_1;
            }
        }
    }
    if (!(!(peer).is_null())) {
        qdf_spin_unlock_bh((((&raw mut (*(vdev)).peer_list_lock)) as *mut qdf_spinlock));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    }
    if ((dp_peer_get_ref(soc, peer, mod_id)) == ((0 as u32))) {
        qdf_spin_unlock_bh((((&raw mut (*(vdev)).peer_list_lock)) as *mut qdf_spinlock));
        return peer;
    }
    qdf_spin_unlock_bh((((&raw mut (*(vdev)).peer_list_lock)) as *mut qdf_spinlock));
    return peer;
}

// source line 4465
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_sta_vdev_link_peer_ref_n_get(mut soc: *mut dp_soc, mut vdev: *mut dp_vdev, mut mod_id: u32) -> *mut dp_peer {
    let mut peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    if (((*(vdev)).opmode) != ((((3 as i32)) as u32))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    }
    qdf_spin_lock_bh((((&raw mut (*(vdev)).peer_list_lock)) as *mut qdf_spinlock), ((b"dp_sta_vdev_link_peer_ref_n_get\0".as_ptr()) as *const u8));
    {
        peer = (*((((&raw mut (*(vdev)).peer_list)) as *mut __anon_rec_3b32604b96ca))).tqh_first;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut dp_peer = ((*(peer)).peer_list_elem).tqe_next; peer = __v; __v }; }
            if !(!(peer).is_null()) { break '__kf_loop_1; }
            if (((((((*(peer)).peer_type) == ((((1 as i32)) as u32)))) && (!((*(peer)).mld_peer).is_null()))) && ((((((*(peer)).peer_id) as i32)) != ((65535 as i32))))) {
                break '__kf_loop_1;
            }
        }
    }
    if (!(!(peer).is_null())) {
        qdf_spin_unlock_bh((((&raw mut (*(vdev)).peer_list_lock)) as *mut qdf_spinlock));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    }
    if ((dp_peer_get_ref(soc, peer, mod_id)) == ((0 as u32))) {
        qdf_spin_unlock_bh((((&raw mut (*(vdev)).peer_list_lock)) as *mut qdf_spinlock));
        return peer;
    }
    qdf_spin_unlock_bh((((&raw mut (*(vdev)).peer_list_lock)) as *mut qdf_spinlock));
    return peer;
}

// source line 4496
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_peer_flush_frags(mut soc_hdl: *mut cdp_soc_t, mut vdev_id: u8, mut peer_mac: *mut u8) {
    let mut soc: *mut dp_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc);
    let mut peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    let mut txrx_peer: *mut dp_txrx_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_txrx_peer);
    let mut tid: u8 = 0 as u8;
    let mut defrag_rx_tid: *mut dp_rx_tid_defrag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_tid_defrag);
    '__lbl_fail: {
        soc = cdp_soc_t_to_dp_soc(soc_hdl);
        peer = dp_peer_get_tgt_peer_hash_find(soc, peer_mac, (0 as i32), vdev_id, (((7 as i32)) as u32));
        if (!(!(peer).is_null())) {
            return;
        }
        if (!(!((*(peer)).txrx_peer).is_null())) {
            break '__lbl_fail;
        }
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Flushing fragments for peer %pM\0".as_ptr()) as *const u8), ((b"dp_peer_flush_frags\0".as_ptr()) as *const u8), (((&raw mut ((*(peer)).mac_addr).raw)) as *mut u8));
        txrx_peer = (*(peer)).txrx_peer;
        {
            tid = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = tid; let __nv = (__old).wrapping_add(1); tid = __nv; __old }; }
                if !(((((tid) as i32)) < ((17 as i32)))) { break '__kf_loop_1; }
                defrag_rx_tid = (((((((&raw mut (*(txrx_peer)).rx_tid)) as *mut dp_rx_tid_defrag)).wrapping_offset((tid) as isize))) as *mut dp_rx_tid_defrag);
                qdf_spin_lock_bh((((&raw mut (*(defrag_rx_tid)).defrag_tid_lock)) as *mut qdf_spinlock), ((b"dp_peer_flush_frags\0".as_ptr()) as *const u8));
                dp_rx_defrag_waitlist_remove(txrx_peer, ((tid) as u32));
                dp_rx_reorder_flush_frag(txrx_peer, ((tid) as u32));
                qdf_spin_unlock_bh((((&raw mut (*(defrag_rx_tid)).defrag_tid_lock)) as *mut qdf_spinlock));
            }
        }
    } // label: fail
    dp_peer_unref_delete(peer, (((7 as i32)) as u32));
}

// source line 4530
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_peer_find_by_id_valid(mut soc: *mut dp_soc, mut peer_id: u16) -> bool {
    let mut peer: *mut dp_peer = dp_peer_get_ref_by_id(soc, peer_id, (((13 as i32)) as u32));
    if !(peer).is_null() {
        dp_peer_unref_delete(peer, (((13 as i32)) as u32));
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 4551
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_peer_multipass_list_remove(mut peer: *mut dp_peer) {
    let mut vdev: *mut dp_vdev = (*(peer)).vdev;
    let mut tpeer: *mut dp_txrx_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_txrx_peer);
    let mut found: bool = ((0 as i32)) != 0;
    qdf_spin_lock_bh((((&raw mut (*(vdev)).mpass_peer_mutex)) as *mut qdf_spinlock), ((b"dp_peer_multipass_list_remove\0".as_ptr()) as *const u8));
    {
        tpeer = (*((((&raw mut (*(vdev)).mpass_peer_list)) as *mut __anon_rec_212959c9caeb))).tqh_first;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut dp_txrx_peer = ((*(tpeer)).mpass_peer_list_elem).tqe_next; tpeer = __v; __v }; }
            if !(!(tpeer).is_null()) { break '__kf_loop_1; }
            if ((tpeer) == ((*(peer)).txrx_peer)) {
                found = ((1 as i32)) != 0;
                {
                    if ((((*((*(peer)).txrx_peer)).mpass_peer_list_elem).tqe_next) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_txrx_peer))) {
                        ((*(((*((*(peer)).txrx_peer)).mpass_peer_list_elem).tqe_next)).mpass_peer_list_elem).tqe_prev = ((*((*(peer)).txrx_peer)).mpass_peer_list_elem).tqe_prev;
                    } else {
                        (*((((&raw mut (*(vdev)).mpass_peer_list)) as *mut __anon_rec_212959c9caeb))).tqh_last = ((*((*(peer)).txrx_peer)).mpass_peer_list_elem).tqe_prev;
                    }
                    (*(((*((*(peer)).txrx_peer)).mpass_peer_list_elem).tqe_prev)) = ((*((*(peer)).txrx_peer)).mpass_peer_list_elem).tqe_next;
                    {
                        ((*((*(peer)).txrx_peer)).mpass_peer_list_elem).tqe_next = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_txrx_peer);
                    }
                    {
                        ((*((*(peer)).txrx_peer)).mpass_peer_list_elem).tqe_prev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut dp_txrx_peer);
                    }
                }
                break '__kf_loop_1;
            }
        }
    }
    qdf_spin_unlock_bh((((&raw mut (*(vdev)).mpass_peer_mutex)) as *mut qdf_spinlock));
    if found {
        dp_peer_unref_delete(peer, (((9 as i32)) as u32));
    }
}

// source line 4582
unsafe extern "C" fn dp_peer_multipass_list_add(mut soc: *mut dp_soc, mut peer_mac: *mut u8, mut vdev_id: u8, mut vlan_id: u16) {
    let mut peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    '__lbl_fail: {
        peer = dp_peer_get_tgt_peer_hash_find(soc, peer_mac, (0 as i32), vdev_id, (((9 as i32)) as u32));
        if core::hint::unlikely((!(!(peer).is_null()))) {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL peer\0".as_ptr()) as *const u8), ((b"dp_peer_multipass_list_add\0".as_ptr()) as *const u8));
            return;
        }
        if core::hint::unlikely((!(!((*(peer)).txrx_peer).is_null()))) {
            break '__lbl_fail;
        }
        if ((*((*(peer)).txrx_peer)).vlan_id) != 0 {
            __qdf_trace_noop((((69 as i32)) as u32), ((b"peer already added to vdev multipass listMAC: %pM vlan: %d \0".as_ptr()) as *const u8), (((&raw mut ((*(peer)).mac_addr).raw)) as *mut u8), (((*((*(peer)).txrx_peer)).vlan_id) as i32));
            break '__lbl_fail;
        }
        (*((*(peer)).txrx_peer)).vlan_id = vlan_id;
        qdf_spin_lock_bh((((&raw mut (*((*((*(peer)).txrx_peer)).vdev)).mpass_peer_mutex)) as *mut qdf_spinlock), ((b"dp_peer_multipass_list_add\0".as_ptr()) as *const u8));
        {
            if (({ let __lp = ((&raw mut ((*((*(peer)).txrx_peer)).mpass_peer_list_elem).tqe_next)) as *mut *mut dp_txrx_peer; let __v: *mut dp_txrx_peer = (*((((&raw mut (*((*((*(peer)).txrx_peer)).vdev)).mpass_peer_list)) as *mut __anon_rec_212959c9caeb))).tqh_first; *__lp = __v; __v }) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_txrx_peer))) {
                ((*((*((((&raw mut (*((*((*(peer)).txrx_peer)).vdev)).mpass_peer_list)) as *mut __anon_rec_212959c9caeb))).tqh_first)).mpass_peer_list_elem).tqe_prev = (((&raw mut ((*((*(peer)).txrx_peer)).mpass_peer_list_elem).tqe_next)) as *mut *mut dp_txrx_peer);
            } else {
                (*((((&raw mut (*((*((*(peer)).txrx_peer)).vdev)).mpass_peer_list)) as *mut __anon_rec_212959c9caeb))).tqh_last = (((&raw mut ((*((*(peer)).txrx_peer)).mpass_peer_list_elem).tqe_next)) as *mut *mut dp_txrx_peer);
            }
            (*((((&raw mut (*((*((*(peer)).txrx_peer)).vdev)).mpass_peer_list)) as *mut __anon_rec_212959c9caeb))).tqh_first = (*(peer)).txrx_peer;
            ((*((*(peer)).txrx_peer)).mpass_peer_list_elem).tqe_prev = (((&raw mut (*((((&raw mut (*((*((*(peer)).txrx_peer)).vdev)).mpass_peer_list)) as *mut __anon_rec_212959c9caeb))).tqh_first)) as *mut *mut dp_txrx_peer);
        }
        qdf_spin_unlock_bh((((&raw mut (*((*((*(peer)).txrx_peer)).vdev)).mpass_peer_mutex)) as *mut qdf_spinlock));
        return;
    } // label: fail
    dp_peer_unref_delete(peer, (((9 as i32)) as u32));
}

// source line 4626
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_peer_set_vlan_id(mut cdp_soc: *mut cdp_soc_t, mut vdev_id: u8, mut peer_mac: *mut u8, mut vlan_id: u16) {
    let mut soc: *mut dp_soc = ((cdp_soc) as *mut dp_soc);
    let mut vdev: *mut dp_vdev = dp_vdev_get_ref_by_id(soc, vdev_id, (((9 as i32)) as u32));
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: vdev_id %d, vdev %pK, multipass_en %d, peer_mac %pM vlan %d\0".as_ptr()) as *const u8), ((b"dp_peer_set_vlan_id\0".as_ptr()) as *const u8), ((vdev_id) as i32), vdev, (if !(vdev).is_null() { (((*(vdev)).multipass_en) as i32) } else { (0 as i32) }), peer_mac, ((vlan_id) as i32));
    if ((!(vdev).is_null()) && (((((*(vdev)).multipass_en) as i32)) != 0)) {
        dp_peer_multipass_list_add(soc, peer_mac, vdev_id, vlan_id);
        dp_vdev_unref_delete(soc, vdev, (((9 as i32)) as u32));
    }
}

