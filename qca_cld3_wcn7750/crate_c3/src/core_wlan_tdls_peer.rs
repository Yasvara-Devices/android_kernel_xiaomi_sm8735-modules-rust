// ===========================================================================
// LAYER 1: Module Core Logic — wlan_tdls_peer
// Source: qcom/opensource/wlan/qcacld-3.0/components/tdls/core/src/wlan_tdls_peer.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 34
unsafe extern "C" fn calculate_hash_key(mut macaddr: *const u8) -> u8 {
    let mut i: u8 = 0 as u8;
    let mut key: u8 = 0 as u8;
    {
        { { let __v: u8 = (0 as u8); i = __v; __v }; { let __v: u8 = (0 as u8); key = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((6 as i32)))) { break '__kf_loop_1; }
            { let __old = key; let __nv = (__old ^ ((((((*(macaddr).wrapping_offset((i) as isize))) as i32)) as u8))); key = __nv; __nv };
        }
    }
    return (({ let __a: i32 = ((key) as i32); let __b: i32 = (16 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as u8);
}

// source line 44
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_find_peer(mut vdev_obj: *mut tdls_vdev_priv_obj, mut macaddr: *const u8) -> *mut tdls_peer {
    let mut key: u8 = 0 as u8;
    let mut status: u32 = 0 as u32;
    let mut peer: *mut tdls_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_peer);
    let mut head: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut p_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    key = calculate_hash_key(macaddr);
    head = (((((((&raw mut (*(vdev_obj)).peer_list)) as *mut qdf_list_s)).wrapping_offset((key) as isize))) as *mut qdf_list_s);
    status = qdf_list_peek_front(head, (((&raw mut (p_node))) as *mut *mut list_head));
    '__kf_loop_1: while (((0 as u32)) == (status)) {
        peer = { {
}
(((((((p_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut tdls_peer) };
        if ((qdf_mem_cmp((((((&raw mut (*(peer)).peer_mac)) as *mut qdf_mac_addr)) as *const core::ffi::c_void), ((macaddr) as *const core::ffi::c_void), (((6 as i32)) as u64))) == ((0 as i32))) {
            return peer;
        }
        status = qdf_list_peek_next(head, p_node, (((&raw mut (p_node))) as *mut *mut list_head));
    }
    __qdf_trace_noop((0 as u32), ((b"vdev %d no tdls peer %pM\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(vdev_obj)).vdev)) as i32), macaddr);
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_peer);
}

// source line 80
unsafe extern "C" fn tdls_find_peer_handler(mut psoc: *mut wlan_objmgr_psoc, mut obj: *mut core::ffi::c_void, mut arg: *mut core::ffi::c_void) {
    let mut vdev: *mut wlan_objmgr_vdev = ((obj) as *mut wlan_objmgr_vdev);
    let mut tdls_param: *mut tdls_search_peer_param = ((arg) as *mut tdls_search_peer_param);
    let mut vdev_obj: *mut tdls_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_vdev_priv_obj);
    if !((*(tdls_param)).peer).is_null() {
        return;
    }
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: invalid vdev\0".as_ptr()) as *const u8), ((b"tdls_find_peer_handler\0".as_ptr()) as *const u8));
        return;
    }
    if ((((wlan_vdev_mlme_get_opmode(vdev)) != ((0 as u32)))) && (((wlan_vdev_mlme_get_opmode(vdev)) != ((((2 as i32)) as u32))))) {
        return;
    }
    vdev_obj = ((wlan_objmgr_vdev_get_comp_private_obj(vdev, (((10 as i32)) as u32))) as *mut tdls_vdev_priv_obj);
    if (!(!(vdev_obj).is_null())) {
        return;
    }
    (*(tdls_param)).peer = tdls_find_peer(vdev_obj, (*(tdls_param)).macaddr);
}

// source line 107
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_find_all_peer(mut soc_obj: *mut tdls_soc_priv_obj, mut macaddr: *const u8) -> *mut tdls_peer {
    let mut tdls_search_param: tdls_search_peer_param = core::mem::zeroed::<tdls_search_peer_param>();
    let mut psoc: *mut wlan_objmgr_psoc = (*(soc_obj)).soc;
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"tdls_find_all_peer\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_peer);
    }
    (tdls_search_param).macaddr = macaddr;
    (tdls_search_param).peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_peer);
    wlan_objmgr_iterate_obj_list(psoc, (((2 as i32)) as u32), Some(tdls_find_peer_handler), (((((&raw mut (tdls_search_param))) as *mut tdls_search_peer_param)) as *mut core::ffi::c_void), (0 as u8), (((17 as i32)) as u32));
    return (tdls_search_param).peer;
}

// source line 127
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_find_opclass(mut psoc: *mut wlan_objmgr_psoc, mut channel: u8, mut bw_offset: u8) -> u8 {
    let mut country: [u8; 3] = core::mem::zeroed::<[u8; 3]>();
    let mut status: u32 = 0 as u32;
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"tdls_find_opclass\0".as_ptr()) as *const u8));
        return (0 as u8);
    }
    status = wlan_reg_read_default_country(psoc, (((&raw mut (country))) as *mut u8));
    if (((0 as u32)) != (status)) {
        return (0 as u8);
    }
    return ((wlan_reg_dmn_get_opclass_from_channel((((&raw mut (country))) as *mut u8), channel, bw_offset)) as u8);
}

// source line 147
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_get_offchan_freq(mut vdev: *mut wlan_objmgr_vdev, mut soc_obj: *mut tdls_soc_priv_obj) -> u32 {
    let mut pdev: *mut wlan_objmgr_pdev = wlan_vdev_get_pdev(vdev);
    let mut pref_freq: u32 = 0 as u32;
    let mut pref_6g_freq: u32 = 0 as u32;
    let mut pref_non6g_ch: u8 = 0 as u8;
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: pdev is NULL\0".as_ptr()) as *const u8), ((b"tdls_get_offchan_freq\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    pref_6g_freq = ((*(soc_obj)).tdls_configs).tdls_pre_off_chan_freq_6g;
    pref_non6g_ch = ((((*(soc_obj)).tdls_configs).tdls_pre_off_chan_num) as u8);
    if (((pref_6g_freq) != 0) && ((((tdls_is_6g_freq_allowed(pdev, pref_6g_freq)) as i32)) != 0)) {
        __qdf_trace_noop((0 as u32), ((b"6 GHz freq: %d supported for TDLS\0".as_ptr()) as *const u8), pref_6g_freq);
        pref_freq = pref_6g_freq;
    } else {
        pref_freq = wlan_reg_legacy_chan_to_freq(pdev, pref_non6g_ch);
    }
    return pref_freq;
}

// source line 193
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_get_offchan_bw(mut soc_obj: *mut tdls_soc_priv_obj, mut off_chan_freq: u32) -> u32 {
    let mut pre_off_chan_bw: u32 = 0 as u32;
    if (((((wlan_reg_is_5ghz_ch_freq(off_chan_freq)) as i32)) != 0) && ((((((*(soc_obj)).tdls_configs).tdls_pre_off_chan_bw) & ((((8 as i32)) as u32)))) != 0)) {
        pre_off_chan_bw = ((((*(soc_obj)).tdls_configs).tdls_pre_off_chan_bw) & ((((!((8 as i32)))) as u32)));
    } else {
        pre_off_chan_bw = ((*(soc_obj)).tdls_configs).tdls_pre_off_chan_bw;
    }
    return pre_off_chan_bw;
}

// source line 209
unsafe extern "C" fn tdls_fill_pref_off_chan_info(mut vdev_obj: *mut tdls_vdev_priv_obj, mut soc_obj: *mut tdls_soc_priv_obj, mut peer: *mut tdls_peer) {
    (*(peer)).pref_off_chan_freq = tdls_get_offchan_freq((*(vdev_obj)).vdev, soc_obj);
    (*(peer)).pref_off_chan_width = ((tdls_get_offchan_bw(soc_obj, (*(peer)).pref_off_chan_freq)) as u8);
    __qdf_trace_noop((0 as u32), ((b"Pref off channel freq %d chan width %d\0".as_ptr()) as *const u8), (*(peer)).pref_off_chan_freq, (((*(peer)).pref_off_chan_width) as i32));
}

// source line 222
unsafe extern "C" fn tdls_remove_first_idle_peer(mut head: *mut qdf_list_s) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut p_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut peer: *mut tdls_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_peer);
    status = qdf_list_peek_front(head, (((&raw mut (p_node))) as *mut *mut list_head));
    '__kf_loop_1: while (((0 as u32)) == (status)) {
        peer = { {
}
(((((((p_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut tdls_peer) };
        if ((!(peer).is_null()) && ((((*(peer)).link_status) == ((0 as u32))))) {
            if (*(peer)).is_peer_idle_timer_initialised {
                __qdf_trace_noop((0 as u32), ((b"%pM: destroy  idle timer \0".as_ptr()) as *const u8), (((&raw mut ((*(peer)).peer_mac).bytes)) as *mut u8));
                qdf_mc_timer_stop((((&raw mut (*(peer)).peer_idle_timer)) as *mut qdf_mc_timer_s));
                qdf_mc_timer_destroy((((&raw mut (*(peer)).peer_idle_timer)) as *mut qdf_mc_timer_s));
            }
            __qdf_trace_noop((0 as u32), ((b"%pM: free peer\0".as_ptr()) as *const u8), (((&raw mut ((*(peer)).peer_mac).bytes)) as *mut u8));
            qdf_list_remove_node(head, p_node);
            __qdf_mem_free(((peer) as *mut core::ffi::c_void));
            return status;
        }
        status = qdf_list_peek_next(head, p_node, (((&raw mut (p_node))) as *mut *mut list_head));
    }
    return (((4 as i32)) as u32);
}

// source line 253
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_add_peer(mut vdev_obj: *mut tdls_vdev_priv_obj, mut macaddr: *const u8) -> *mut tdls_peer {
    let mut peer: *mut tdls_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_peer);
    let mut soc_obj: *mut tdls_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_soc_priv_obj);
    let mut key: u8 = (0 as u8);
    let mut head: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut reg_bw_offset: u8 = 0 as u8;
    peer = ((__qdf_mem_malloc((680u64), ((b"tdls_add_peer\0".as_ptr()) as *const u8), (((262 as i32)) as u32))) as *mut tdls_peer);
    if (!(!(peer).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_peer);
    }
    soc_obj = wlan_vdev_get_tdls_soc_obj((*(vdev_obj)).vdev);
    if (!(!(soc_obj).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: NULL tdls soc object\0".as_ptr()) as *const u8), ((b"tdls_add_peer\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_peer);
    }
    key = calculate_hash_key(macaddr);
    head = (((((((&raw mut (*(vdev_obj)).peer_list)) as *mut qdf_list_s)).wrapping_offset((key) as isize))) as *mut qdf_list_s);
    qdf_mem_copy((((((&raw mut (*(peer)).peer_mac)) as *mut qdf_mac_addr)) as *mut core::ffi::c_void), ((macaddr) as *const core::ffi::c_void), (((6u64)) as u32));
    (*(peer)).vdev_priv = vdev_obj;
    tdls_fill_pref_off_chan_info(vdev_obj, soc_obj, peer);
    (*(peer)).op_class_for_pref_off_chan = tdls_get_opclass_from_bandwidth((*(vdev_obj)).vdev, (*(peer)).pref_off_chan_freq, (*(peer)).pref_off_chan_width, (((&raw mut (reg_bw_offset))) as *mut u8));
    (*(peer)).valid_entry = ((0 as i32)) != 0;
    if ((qdf_list_size(head)) >= (qdf_list_max_size(head))) {
        if (((0 as u32)) != (tdls_remove_first_idle_peer(head))) {
            qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: list size exceed max and remove idle peer failed, key %d\0".as_ptr()) as *const u8), ((b"tdls_add_peer\0".as_ptr()) as *const u8), ((key) as i32));
            __qdf_mem_free(((peer) as *mut core::ffi::c_void));
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_peer);
        }
    }
    qdf_list_insert_back(head, (((&raw mut (*(peer)).node)) as *mut list_head));
    __qdf_trace_noop((0 as u32), ((b"add tdls peer: %pM\0".as_ptr()) as *const u8), macaddr);
    return peer;
}

// source line 303
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_get_peer(mut vdev_obj: *mut tdls_vdev_priv_obj, mut macaddr: *const u8) -> *mut tdls_peer {
    let mut peer: *mut tdls_peer = tdls_find_peer(vdev_obj, macaddr);
    if (!(!(peer).is_null())) {
        peer = tdls_add_peer(vdev_obj, macaddr);
    }
    return peer;
}

// source line 316
unsafe extern "C" fn tdls_find_progress_peer_in_list(mut head: *mut qdf_list_s, mut macaddr: *const u8, mut skip_self: u8) -> *mut tdls_peer {
    let mut status: u32 = 0 as u32;
    let mut peer: *mut tdls_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_peer);
    let mut p_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    status = qdf_list_peek_front(head, (((&raw mut (p_node))) as *mut *mut list_head));
    '__kf_loop_1: while (((0 as u32)) == (status)) {
        peer = { {
}
(((((((p_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut tdls_peer) };
        if (((((((skip_self) as i32)) != 0) && (!(macaddr).is_null()))) && (((qdf_mem_cmp((((((&raw mut (*(peer)).peer_mac)) as *mut qdf_mac_addr)) as *const core::ffi::c_void), ((macaddr) as *const core::ffi::c_void), (((6 as i32)) as u64))) == ((0 as i32))))) {
            status = qdf_list_peek_next(head, p_node, (((&raw mut (p_node))) as *mut *mut list_head));
            continue '__kf_loop_1;
        } else {
            if (((((3 as i32)) as u32)) == ((*(peer)).link_status)) {
                __qdf_trace_noop((0 as u32), ((b"%pM TDLS_LINK_CONNECTING\0".as_ptr()) as *const u8), (((&raw mut ((*(peer)).peer_mac).bytes)) as *mut u8));
                return peer;
            }
        }
        status = qdf_list_peek_next(head, p_node, (((&raw mut (p_node))) as *mut *mut list_head));
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_peer);
}

// source line 354
unsafe extern "C" fn tdls_find_progress_peer(mut vdev_obj: *mut tdls_vdev_priv_obj, mut macaddr: *const u8, mut skip_self: u8) -> *mut tdls_peer {
    let mut i: u8 = 0 as u8;
    let mut peer: *mut tdls_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_peer);
    let mut head: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    if (!(!(vdev_obj).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: invalid tdls vdev object\0".as_ptr()) as *const u8), ((b"tdls_find_progress_peer\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_peer);
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((16 as i32)))) { break '__kf_loop_1; }
            head = (((((((&raw mut (*(vdev_obj)).peer_list)) as *mut qdf_list_s)).wrapping_offset((i) as isize))) as *mut qdf_list_s);
            peer = tdls_find_progress_peer_in_list(head, macaddr, skip_self);
            if !(peer).is_null() {
                return peer;
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_peer);
}

// source line 387
unsafe extern "C" fn tdls_find_progress_peer_handler(mut psoc: *mut wlan_objmgr_psoc, mut obj: *mut core::ffi::c_void, mut arg: *mut core::ffi::c_void) {
    let mut vdev: *mut wlan_objmgr_vdev = ((obj) as *mut wlan_objmgr_vdev);
    let mut tdls_progress: *mut tdls_search_progress_param = ((arg) as *mut tdls_search_progress_param);
    let mut vdev_obj: *mut tdls_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_vdev_priv_obj);
    if !((*(tdls_progress)).peer).is_null() {
        return;
    }
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: invalid vdev\0".as_ptr()) as *const u8), ((b"tdls_find_progress_peer_handler\0".as_ptr()) as *const u8));
        return;
    }
    if ((((wlan_vdev_mlme_get_opmode(vdev)) != ((0 as u32)))) && (((wlan_vdev_mlme_get_opmode(vdev)) != ((((2 as i32)) as u32))))) {
        return;
    }
    vdev_obj = ((wlan_objmgr_vdev_get_comp_private_obj(vdev, (((10 as i32)) as u32))) as *mut tdls_vdev_priv_obj);
    (*(tdls_progress)).peer = tdls_find_progress_peer(vdev_obj, (*(tdls_progress)).macaddr, (*(tdls_progress)).skip_self);
}

// source line 414
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_is_progress(mut vdev_obj: *mut tdls_vdev_priv_obj, mut macaddr: *const u8, mut skip_self: u8) -> *mut tdls_peer {
    let mut tdls_progress: tdls_search_progress_param = core::mem::zeroed::<tdls_search_progress_param>();
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    if (!(!(vdev_obj).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: invalid tdls vdev object\0".as_ptr()) as *const u8), ((b"tdls_is_progress\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_peer);
    }
    psoc = wlan_vdev_get_psoc((*(vdev_obj)).vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: invalid psoc\0".as_ptr()) as *const u8), ((b"tdls_is_progress\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_peer);
    }
    (tdls_progress).macaddr = macaddr;
    (tdls_progress).skip_self = skip_self;
    (tdls_progress).peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_peer);
    wlan_objmgr_iterate_obj_list(psoc, (((2 as i32)) as u32), Some(tdls_find_progress_peer_handler), (((((&raw mut (tdls_progress))) as *mut tdls_search_progress_param)) as *mut core::ffi::c_void), (0 as u8), (((17 as i32)) as u32));
    return (tdls_progress).peer;
}

// source line 442
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_find_first_connected_peer(mut vdev_obj: *mut tdls_vdev_priv_obj) -> *mut tdls_peer {
    let mut i: u16 = 0 as u16;
    let mut peer: *mut tdls_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_peer);
    let mut head: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut p_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut status: u32 = 0 as u32;
    if (!(!(vdev_obj).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: invalid tdls vdev object\0".as_ptr()) as *const u8), ((b"tdls_find_first_connected_peer\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_peer);
    }
    {
        i = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((16 as i32)))) { break '__kf_loop_1; }
            head = (((((((&raw mut (*(vdev_obj)).peer_list)) as *mut qdf_list_s)).wrapping_offset((i) as isize))) as *mut qdf_list_s);
            status = qdf_list_peek_front(head, (((&raw mut (p_node))) as *mut *mut list_head));
            '__kf_loop_2: while (((0 as u32)) == (status)) {
                peer = { {
}
(((((((p_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut tdls_peer) };
                if ((!(peer).is_null()) && ((((((4 as i32)) as u32)) == ((*(peer)).link_status)))) {
                    __qdf_trace_noop((0 as u32), ((b"%pM TDLS_LINK_CONNECTED\0".as_ptr()) as *const u8), (((&raw mut ((*(peer)).peer_mac).bytes)) as *mut u8));
                    return peer;
                }
                status = qdf_list_peek_next(head, p_node, (((&raw mut (p_node))) as *mut *mut list_head));
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_peer);
}

// source line 488
unsafe extern "C" fn tdls_determine_channel_opclass(mut soc_obj: *mut tdls_soc_priv_obj, mut vdev_obj: *mut tdls_vdev_priv_obj, mut peer: *mut tdls_peer, mut channel: *mut u32, mut opclass: *mut u32) {
    let mut vdev_id: u32 = 0 as u32;
    let mut opmode: u32 = 0 as u32;
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut mode: u32 = 0 as u32;
    if (((!((((((*(soc_obj)).tdls_configs).tdls_feature_flags) & ((((1 as i32)) as u32)))) != 0))) || ((((*(soc_obj)).tdls_fw_off_chan_mode) != ((1 as i32))))) {
        vdev_id = ((wlan_vdev_get_id((*(vdev_obj)).vdev)) as u32);
        opmode = wlan_vdev_mlme_get_opmode((*(vdev_obj)).vdev);
        pdev = wlan_vdev_get_pdev((*(vdev_obj)).vdev);
        psoc = wlan_pdev_get_psoc(pdev);
        mode = policy_mgr_qdf_opmode_to_pm_con_mode(psoc, opmode, ((vdev_id) as u8));
        (*(channel)) = ((wlan_reg_freq_to_chan(pdev, policy_mgr_get_channel((*(soc_obj)).soc, mode, (((&raw mut (vdev_id))) as *mut u32)))) as u32);
        (*(opclass)) = (0 as u32);
    } else {
        (*(channel)) = ((wlan_reg_freq_to_chan(pdev, (*(peer)).pref_off_chan_freq)) as u32);
        (*(opclass)) = (((*(peer)).op_class_for_pref_off_chan) as u32);
    }
    __qdf_trace_noop((0 as u32), ((b"channel:%d opclass:%d\0".as_ptr()) as *const u8), (*(channel)), (*(opclass)));
}

// source line 534
unsafe extern "C" fn tdls_get_wifi_hal_state(mut peer: *mut tdls_peer, mut state: *mut u32, mut reason: *mut i32) {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut soc_obj: *mut tdls_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_soc_priv_obj);
    vdev = (*((*(peer)).vdev_priv)).vdev;
    soc_obj = wlan_vdev_get_tdls_soc_obj(vdev);
    if (!(!(soc_obj).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: can't get tdls object\0".as_ptr()) as *const u8), ((b"tdls_get_wifi_hal_state\0".as_ptr()) as *const u8));
        return;
    }
    (*(reason)) = (*(peer)).reason;
    match (((*(peer)).link_status) as i128) {
        0 | 2 | 1 | 3 => '__kf_sw_1: {
            (*(state)) = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            if (((((((*(soc_obj)).tdls_configs).tdls_feature_flags) & ((((1 as i32)) as u32)))) != 0) && ((((*(soc_obj)).tdls_fw_off_chan_mode) == ((1 as i32))))) {
                (*(state)) = (((4 as i32)) as u32);
            } else {
                (*(state)) = (((2 as i32)) as u32);
            }
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            (*(state)) = (((5 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => {}
    }
}

// source line 581
#[inline(always)]
unsafe extern "C" fn tdls_get_allowed_off_channel_for_concurrency(mut pdev: *mut wlan_objmgr_pdev, mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = wlan_pdev_get_psoc(pdev);
    let mut freq: u32 = (0 as u32);
    if (!(!(psoc).is_null())) {
        return (0 as u32);
    }
    if (!((wlan_psoc_nif_fw_ext2_cap_get(psoc, (((256 as i32)) as u32))) != 0)) {
        return (0 as u32);
    }
    if (!(policy_mgr_get_allowed_tdls_offchannel_freq(psoc, vdev, (((&raw mut (freq))) as *mut u32)))) {
        __qdf_trace_noop((0 as u32), ((b"off channel not allowed for current concurrency\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    return freq;
}

// source line 619
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_extract_peer_state_param(mut peer_param: *mut tdls_peer_update_state, mut peer: *mut tdls_peer) {
    let mut i: u16 = 0 as u16;
    let mut num: u16 = 0 as u16;
    let mut vdev_obj: *mut tdls_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_vdev_priv_obj);
    let mut soc_obj: *mut tdls_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_soc_priv_obj);
    let mut ch_state: u32 = 0 as u32;
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut cur_band: u32 = 0 as u32;
    let mut ch_freq: u32 = 0 as u32;
    let mut allowed_freq: u32 = 0 as u32;
    let mut tx_power: u32 = (0 as u32);
    vdev_obj = (*(peer)).vdev_priv;
    soc_obj = wlan_vdev_get_tdls_soc_obj((*(vdev_obj)).vdev);
    pdev = wlan_vdev_get_pdev((*(vdev_obj)).vdev);
    if (((!(!(soc_obj).is_null()))) || ((!(!(pdev).is_null())))) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: soc_obj: %pK, pdev: %pK\0".as_ptr()) as *const u8), ((b"tdls_extract_peer_state_param\0".as_ptr()) as *const u8), soc_obj, pdev);
        return;
    }
    qdf_mem_zero(((peer_param) as *mut core::ffi::c_void), (((1092u64)) as u32));
    (*(peer_param)).vdev_id = ((wlan_vdev_get_id((*(vdev_obj)).vdev)) as u32);
    qdf_mem_copy((((((&raw mut (*(peer_param)).peer_macaddr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*(peer)).peer_mac).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    (*(peer_param)).peer_state = (((1 as i32)) as u32);
    ((*(peer_param)).peer_cap).is_peer_responder = (*(peer)).is_responder;
    ((*(peer_param)).peer_cap).peer_uapsd_queue = (*(peer)).uapsd_queues;
    ((*(peer_param)).peer_cap).peer_max_sp = (*(peer)).max_sp;
    ((*(peer_param)).peer_cap).peer_buff_sta_support = (*(peer)).buf_sta_capable;
    ((*(peer_param)).peer_cap).peer_off_chan_support = (*(peer)).off_channel_capable;
    ((*(peer_param)).peer_cap).peer_curr_operclass = (0 as u8);
    ((*(peer_param)).peer_cap).self_curr_operclass = (*(peer)).op_class_for_pref_off_chan;
    ((*(peer_param)).peer_cap).pref_off_channum = wlan_reg_freq_to_chan(pdev, (*(peer)).pref_off_chan_freq);
    ((*(peer_param)).peer_cap).pref_off_chan_bandwidth = (*(peer)).pref_off_chan_width;
    ((*(peer_param)).peer_cap).opclass_for_prefoffchan = (*(peer)).op_class_for_pref_off_chan;
    ((*(peer_param)).peer_cap).pref_offchan_freq = (*(peer)).pref_off_chan_freq;
    if (((0 as u32)) != (ucfg_reg_get_band(pdev, (((&raw mut (cur_band))) as *mut u32)))) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: not able get the current frequency band\0".as_ptr()) as *const u8), ((b"tdls_extract_peer_state_param\0".as_ptr()) as *const u8));
        return;
    }
    if (((1 as u64)) == (((cur_band) as u64))) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: sending the offchannel value as 0 as only 2g is supported\0".as_ptr()) as *const u8), ((b"tdls_extract_peer_state_param\0".as_ptr()) as *const u8));
        ((*(peer_param)).peer_cap).pref_off_channum = (0 as u8);
        ((*(peer_param)).peer_cap).opclass_for_prefoffchan = (0 as u8);
        ((*(peer_param)).peer_cap).pref_offchan_freq = (0 as u32);
    }
    ch_freq = (*(peer)).pref_off_chan_freq;
    if wlan_reg_is_dfs_for_freq(pdev, ch_freq) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: Resetting TDLS off-channel from %d to %d\0".as_ptr()) as *const u8), ((b"tdls_extract_peer_state_param\0".as_ptr()) as *const u8), ((((*(peer_param)).peer_cap).pref_off_channum) as i32), (36 as i32));
        ((*(peer_param)).peer_cap).pref_off_channum = (((36 as i32)) as u8);
        ((*(peer_param)).peer_cap).pref_offchan_freq = (((5180 as i32)) as u32);
    }
    num = (0 as u16);
    allowed_freq = tdls_get_allowed_off_channel_for_concurrency(pdev, (*(vdev_obj)).vdev);
    __qdf_trace_noop((0 as u32), ((b"allowed freq:%u\0".as_ptr()) as *const u8), allowed_freq);
    {
        i = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(peer)).supported_channels_len) as i32)))) { break '__kf_loop_1; }
            ch_freq = (*((((&raw mut (*(peer)).supported_chan_freq)) as *mut u32)).wrapping_offset((i) as isize));
            if (((allowed_freq) != 0) && (((allowed_freq) != (ch_freq)))) {
                continue '__kf_loop_1;
            }
            ch_state = wlan_reg_get_channel_state_for_pwrmode(pdev, ch_freq, (0 as i32));
            if (((((((((4 as i32)) as u32)) != (ch_state))) && ((!(wlan_reg_is_dfs_for_freq(pdev, ch_freq)))))) && ((!(wlan_reg_is_dsrc_freq(ch_freq))))) {
                ((*((((&raw mut ((*(peer_param)).peer_cap).peer_chan)) as *mut tdls_ch_params)).wrapping_offset((num) as isize))).ch_freq = ch_freq;
                if (!(wlan_reg_is_6ghz_chan_freq(((ch_freq) as u16)))) {
                    tx_power = ((wlan_reg_get_channel_reg_power_for_freq(pdev, ch_freq)) as u32);
                } else {
                    tx_power = tdls_get_6g_pwr_for_power_type((*(vdev_obj)).vdev, ch_freq, (6 as i32));
                }
                ((*((((&raw mut ((*(peer_param)).peer_cap).peer_chan)) as *mut tdls_ch_params)).wrapping_offset((num) as isize))).pwr = ((tx_power) as u8);
                ((*((((&raw mut ((*(peer_param)).peer_cap).peer_chan)) as *mut tdls_ch_params)).wrapping_offset((num) as isize))).dfs_set = ((0 as i32)) != 0;
                { let __lp = ((&raw mut ((*(peer_param)).peer_cap).peer_chanlen)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                { let __old = num; let __nv = (__old).wrapping_add(1); num = __nv; __old };
            }
        }
    }
    ((*(peer_param)).peer_cap).peer_oper_classlen = (*(peer)).supported_oper_classes_len;
    {
        i = (0 as u16);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(peer)).supported_oper_classes_len) as i32)))) { break '__kf_loop_2; }
            (*((((&raw mut ((*(peer_param)).peer_cap).peer_oper_class)) as *mut u8)).wrapping_offset((i) as isize)) = (*((((&raw mut (*(peer)).supported_oper_classes)) as *mut u8)).wrapping_offset((i) as isize));
        }
    }
}

// source line 741
unsafe extern "C" fn tdls_prevent_suspend(mut tdls_soc: *mut tdls_soc_priv_obj) {
    if (*(tdls_soc)).is_prevent_suspend {
        return;
    }
    qdf_wake_lock_acquire((((&raw mut (*(tdls_soc)).wake_lock)) as *mut qdf_wake_lock), (((25 as i32)) as u32));
    qdf_runtime_pm_prevent_suspend((((&raw mut (*(tdls_soc)).runtime_lock)) as *mut qdf_runtime_lock));
    (*(tdls_soc)).is_prevent_suspend = ((1 as i32)) != 0;
    __qdf_trace_noop((0 as u32), ((b"Acquire WIFI_POWER_EVENT_WAKELOCK_TDLS\0".as_ptr()) as *const u8));
}

// source line 761
unsafe extern "C" fn tdls_allow_suspend(mut tdls_soc: *mut tdls_soc_priv_obj) {
    if (!((*(tdls_soc)).is_prevent_suspend)) {
        return;
    }
    qdf_wake_lock_release((((&raw mut (*(tdls_soc)).wake_lock)) as *mut qdf_wake_lock), (((25 as i32)) as u32));
    qdf_runtime_pm_allow_suspend((((&raw mut (*(tdls_soc)).runtime_lock)) as *mut qdf_runtime_lock));
    (*(tdls_soc)).is_prevent_suspend = ((0 as i32)) != 0;
    __qdf_trace_noop((0 as u32), ((b"Release WIFI_POWER_EVENT_WAKELOCK_TDLS\0".as_ptr()) as *const u8));
}

// source line 781
unsafe extern "C" fn tdls_update_pmo_status(mut tdls_vdev: *mut tdls_vdev_priv_obj, mut old_status: u32, mut new_status: u32) {
    let mut tdls_soc: *mut tdls_soc_priv_obj = wlan_vdev_get_tdls_soc_obj((*(tdls_vdev)).vdev);
    if (!(!(tdls_soc).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: NULL psoc object\0".as_ptr()) as *const u8), ((b"tdls_update_pmo_status\0".as_ptr()) as *const u8));
        return;
    }
    if (*(tdls_soc)).is_drv_supported {
        return;
    }
    if ((((old_status) < ((((3 as i32)) as u32)))) && (((new_status) == ((((3 as i32)) as u32))))) {
        tdls_prevent_suspend(tdls_soc);
    }
    if ((((((((old_status) > ((0 as u32)))) && (((new_status) == ((0 as u32)))))) && ((!(((*(tdls_soc)).connected_peer_count) != 0))))) && ((!(!(tdls_is_progress(tdls_vdev, (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (0 as u8))).is_null())))) {
        tdls_allow_suspend(tdls_soc);
    }
}

// source line 814
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_set_link_status(mut vdev_obj: *mut tdls_vdev_priv_obj, mut mac: *const u8, mut link_status: u32, mut link_reason: i32) {
    let mut state: u32 = (0 as u32);
    let mut res: i32 = (0 as i32);
    let mut op_class: u32 = (0 as u32);
    let mut channel: u32 = (0 as u32);
    let mut peer: *mut tdls_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_peer);
    let mut soc_obj: *mut tdls_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_soc_priv_obj);
    let mut old_status: u32 = 0 as u32;
    peer = tdls_find_peer(vdev_obj, mac);
    if (!(!(peer).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: peer is NULL, can't set link status %d, reason %d\0".as_ptr()) as *const u8), ((b"tdls_set_link_status\0".as_ptr()) as *const u8), link_status, link_reason);
        return;
    }
    old_status = (*(peer)).link_status;
    (*(peer)).link_status = link_status;
    tdls_update_pmo_status(vdev_obj, old_status, link_status);
    if ((link_status) >= ((((2 as i32)) as u32))) {
        (*(peer)).discovery_attempt = (0 as u16);
    }
    if ((((((*(peer)).is_forced_peer) as i32)) != 0) && (((*(peer)).state_change_notification).is_some())) {
        (*(peer)).reason = link_reason;
        soc_obj = wlan_vdev_get_tdls_soc_obj((*(vdev_obj)).vdev);
        if (!(!(soc_obj).is_null())) {
            qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: NULL psoc object\0".as_ptr()) as *const u8), ((b"tdls_set_link_status\0".as_ptr()) as *const u8));
            return;
        }
        tdls_determine_channel_opclass(soc_obj, vdev_obj, peer, (((&raw mut (channel))) as *mut u32), (((&raw mut (op_class))) as *mut u32));
        tdls_get_wifi_hal_state(peer, (((&raw mut (state))) as *mut u32), (((&raw mut (res))) as *mut i32));
        (((*(peer)).state_change_notification).unwrap_unchecked())(mac, op_class, channel, state, res, (((*(soc_obj)).soc) as *mut core::ffi::c_void));
    }
}

// source line 859
#[inline(always)]
unsafe extern "C" fn tdls_link_status_str(mut link_status: u32) -> *mut u8 {
    match ((link_status) as i128) {
        0 => '__kf_sw_1: {
            return ((b"TDLS_LINK_IDLE\0".as_ptr()) as *mut u8);
        },
        1 => '__kf_sw_1: {
            return ((b"TDLS_LINK_DISCOVERING\0".as_ptr()) as *mut u8);
        },
        2 => '__kf_sw_1: {
            return ((b"TDLS_LINK_DISCOVERED\0".as_ptr()) as *mut u8);
        },
        3 => '__kf_sw_1: {
            return ((b"TDLS_LINK_CONNECTING\0".as_ptr()) as *mut u8);
        },
        4 => '__kf_sw_1: {
            return ((b"TDLS_LINK_CONNECTED\0".as_ptr()) as *mut u8);
        },
        5 => '__kf_sw_1: {
            return ((b"TDLS_LINK_TEARING\0".as_ptr()) as *mut u8);
        },
        _ => '__kf_sw_1: {
            return ((b"UNKNOWN\0".as_ptr()) as *mut u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)
}

// source line 873
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_set_peer_link_status(mut peer: *mut tdls_peer, mut link_status: u32, mut link_reason: i32) {
    let mut state: u32 = (0 as u32);
    let mut res: i32 = (0 as i32);
    let mut op_class: u32 = (0 as u32);
    let mut channel: u32 = (0 as u32);
    let mut soc_obj: *mut tdls_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_soc_priv_obj);
    let mut vdev_obj: *mut tdls_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_vdev_priv_obj);
    let mut old_status: u32 = 0 as u32;
    vdev_obj = (*(peer)).vdev_priv;
    old_status = (*(peer)).link_status;
    (*(peer)).link_status = link_status;
    __qdf_trace_noop((0 as u32), ((b"vdev:%d new state: %s old state:%s reason %d peer:%pM\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(vdev_obj)).vdev)) as i32), tdls_link_status_str(link_status), tdls_link_status_str(old_status), link_reason, (((&raw mut ((*(peer)).peer_mac).bytes)) as *mut u8));
    tdls_update_pmo_status(vdev_obj, old_status, link_status);
    if ((link_status) >= ((((2 as i32)) as u32))) {
        (*(peer)).discovery_attempt = (0 as u16);
    }
    if ((((((*(peer)).is_forced_peer) as i32)) != 0) && (((*(peer)).state_change_notification).is_some())) {
        (*(peer)).reason = link_reason;
        soc_obj = wlan_vdev_get_tdls_soc_obj((*(vdev_obj)).vdev);
        if (!(!(soc_obj).is_null())) {
            qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: NULL psoc object\0".as_ptr()) as *const u8), ((b"tdls_set_peer_link_status\0".as_ptr()) as *const u8));
            return;
        }
        tdls_determine_channel_opclass(soc_obj, vdev_obj, peer, (((&raw mut (channel))) as *mut u32), (((&raw mut (op_class))) as *mut u32));
        tdls_get_wifi_hal_state(peer, (((&raw mut (state))) as *mut u32), (((&raw mut (res))) as *mut i32));
        (((*(peer)).state_change_notification).unwrap_unchecked())((((((&raw mut ((*(peer)).peer_mac).bytes)) as *mut u8)) as *const u8), op_class, channel, state, res, (((*(soc_obj)).soc) as *mut core::ffi::c_void));
    }
}

// source line 918
unsafe extern "C" fn tdls_fill_peer_pref_offchan_bw(mut peer: *mut tdls_peer, mut bw: u16) {
    if ((((bw) as i32)) < ((160 as i32))) {
        { let __lp = ((&raw mut (*(peer)).pref_off_chan_width)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((8 as i32)))) as u8))); *__lp = __nv; __nv };
    }
    if ((((bw) as i32)) < ((80 as i32))) {
        { let __lp = ((&raw mut (*(peer)).pref_off_chan_width)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((4 as i32)))) as u8))); *__lp = __nv; __nv };
    }
    if ((((bw) as i32)) < ((40 as i32))) {
        { let __lp = ((&raw mut (*(peer)).pref_off_chan_width)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((2 as i32)))) as u8))); *__lp = __nv; __nv };
    }
}

// source line 931
unsafe extern "C" fn tdls_update_off_chan_peer_caps(mut vdev_obj: *mut tdls_vdev_priv_obj, mut soc_obj: *mut tdls_soc_priv_obj, mut peer: *mut tdls_peer) {
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut ini_pref_6g_freq: u32 = 0 as u32;
    let mut ini_pref_non6g_freq: u32 = 0 as u32;
    let mut peer_freq: u32 = 0 as u32;
    let mut peer_chan: u32 = 0 as u32;
    let mut peer_5g_freq: u32 = 0 as u32;
    let mut peer_6g_freq: u32 = 0 as u32;
    let mut is_6g_support: bool = false;
    let mut peer_6g_supportd: bool = false;
    let mut peer_5g_supportd: bool = false;
    let mut i: u8 = 0 as u8;
    let mut temp_bw: u16 = 0 as u16;
    let mut max_pref_width: u16 = 0 as u16;
    let mut peer_supportd_max_bw: u16 = 0 as u16;
    let mut reg_bw_offset: u8 = 0 as u8;
    '__lbl_bw_check: {
        pdev = wlan_vdev_get_pdev((*(vdev_obj)).vdev);
        peer_5g_freq = (0 as u32);
        peer_6g_freq = (0 as u32);
        is_6g_support = ((0 as i32)) != 0;
        peer_6g_supportd = ((0 as i32)) != 0;
        peer_5g_supportd = ((0 as i32)) != 0;
        peer_supportd_max_bw = (0 as u16);
        if (!(!(pdev).is_null())) {
            qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: pdev is NULL\0".as_ptr()) as *const u8), ((b"tdls_update_off_chan_peer_caps\0".as_ptr()) as *const u8));
            return;
        }
        ini_pref_6g_freq = ((*(soc_obj)).tdls_configs).tdls_pre_off_chan_freq_6g;
        ini_pref_non6g_freq = wlan_reg_legacy_chan_to_freq(pdev, ((((*(soc_obj)).tdls_configs).tdls_pre_off_chan_num) as u8));
        if ((ini_pref_6g_freq) == ((*(peer)).pref_off_chan_freq)) {
            is_6g_support = ((1 as i32)) != 0;
        }
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((((*(peer)).supported_channels_len) as i32)))) { break '__kf_loop_1; }
                peer_freq = (*((((&raw mut (*(peer)).supported_chan_freq)) as *mut u32)).wrapping_offset((i) as isize));
                peer_chan = wlan_reg_get_chan_enum_for_freq(peer_freq);
                if (!(wlan_reg_is_freq_idx_enabled(pdev, peer_chan, (6 as i32)))) {
                    continue '__kf_loop_1;
                }
                if (((((wlan_reg_is_6ghz_chan_freq(((peer_freq) as u16))) as i32)) != 0) && ((!(wlan_reg_is_6ghz_psc_chan_freq(((peer_freq) as u16)))))) {
                    __qdf_trace_noop((0 as u32), ((b"skipping non-psc channel %d\0".as_ptr()) as *const u8), peer_freq);
                    continue '__kf_loop_1;
                }
                if (((*(peer)).pref_off_chan_freq) == (peer_freq)) {
                    break '__kf_loop_1;
                }
                if ((ini_pref_non6g_freq) == (peer_freq)) {
                    peer_5g_supportd = ((1 as i32)) != 0;
                    peer_5g_freq = ini_pref_non6g_freq;
                }
                if (((!(peer_5g_supportd))) && ((((wlan_reg_is_5ghz_ch_freq(peer_freq)) as i32)) != 0)) {
                    peer_5g_freq = peer_freq;
                    peer_5g_supportd = ((1 as i32)) != 0;
                }
                if (((!(peer_6g_supportd))) && ((((wlan_reg_is_6ghz_chan_freq(((peer_freq) as u16))) as i32)) != 0)) {
                    peer_6g_freq = peer_freq;
                    peer_6g_supportd = ((1 as i32)) != 0;
                }
            }
        }
        if (((*(peer)).pref_off_chan_freq) == ((*((((&raw mut (*(peer)).supported_chan_freq)) as *mut u32)).wrapping_offset((i) as isize)))) {
            break '__lbl_bw_check;
        }
        if (((((is_6g_support) as i32)) != 0) && ((peer_6g_freq) != 0)) {
            (*(peer)).pref_off_chan_freq = peer_6g_freq;
        } else {
            if (peer_5g_freq) != 0 {
                (*(peer)).pref_off_chan_freq = peer_5g_freq;
            } else {
                (*(peer)).pref_off_chan_freq = (0 as u32);
            }
        }
    } // label: bw_check
    max_pref_width = wlan_reg_get_max_chwidth(pdev, (*(peer)).pref_off_chan_freq);
    {
        i = (0 as u8);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(peer)).supported_oper_classes_len) as i32)))) { break '__kf_loop_2; }
            temp_bw = wlan_reg_get_op_class_width(pdev, (*((((&raw mut (*(peer)).supported_oper_classes)) as *mut u8)).wrapping_offset((i) as isize)), ((0 as i32)) != 0);
            if ((((temp_bw) as i32)) > (((peer_supportd_max_bw) as i32))) {
                peer_supportd_max_bw = temp_bw;
            }
        }
    }
    peer_supportd_max_bw = (((if ((((peer_supportd_max_bw) as i32)) > (((max_pref_width) as i32))) { ((max_pref_width) as i32) } else { ((peer_supportd_max_bw) as i32) })) as u16);
    if (((((wlan_reg_is_6ghz_chan_freq((((*(peer)).pref_off_chan_freq) as u16))) as i32)) != 0) && (((((peer_supportd_max_bw) as i32)) < ((160 as i32))))) {
        tdls_fill_peer_pref_offchan_bw(peer, peer_supportd_max_bw);
    } else {
        if (((((wlan_reg_is_5ghz_ch_freq((*(peer)).pref_off_chan_freq)) as i32)) != 0) && (((((peer_supportd_max_bw) as i32)) < ((80 as i32))))) {
            tdls_fill_peer_pref_offchan_bw(peer, peer_supportd_max_bw);
        }
    }
    if (((((wlan_reg_is_5ghz_ch_freq((*(peer)).pref_off_chan_freq)) as i32)) != 0) && (((((((*(peer)).pref_off_chan_width) as i32)) & ((8 as i32)))) != 0)) {
        { let __lp = ((&raw mut (*(peer)).pref_off_chan_width)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((8 as i32)))) as u8))); *__lp = __nv; __nv };
    }
    (*(peer)).op_class_for_pref_off_chan = tdls_get_opclass_from_bandwidth((*(vdev_obj)).vdev, (*(peer)).pref_off_chan_freq, (*(peer)).pref_off_chan_width, (((&raw mut (reg_bw_offset))) as *mut u8));
    __qdf_trace_noop((0 as u32), ((b"Updated preff offchannel freq %d width %d opclass %d\0".as_ptr()) as *const u8), (*(peer)).pref_off_chan_freq, (((*(peer)).pref_off_chan_width) as i32), (((*(peer)).op_class_for_pref_off_chan) as i32));
}

// source line 1051
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_set_peer_caps(mut vdev_obj: *mut tdls_vdev_priv_obj, mut macaddr: *const u8, mut req_info: *mut tdls_update_peer_params) {
    let mut is_buffer_sta: u8 = (0 as u8);
    let mut is_off_channel_supported: u8 = (0 as u8);
    let mut is_qos_wmm_sta: u8 = (0 as u8);
    let mut soc_obj: *mut tdls_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_soc_priv_obj);
    let mut curr_peer: *mut tdls_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_peer);
    let mut feature: u32 = 0 as u32;
    soc_obj = wlan_vdev_get_tdls_soc_obj((*(vdev_obj)).vdev);
    if (!(!(soc_obj).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: NULL psoc object\0".as_ptr()) as *const u8), ((b"tdls_set_peer_caps\0".as_ptr()) as *const u8));
        return;
    }
    curr_peer = tdls_find_peer(vdev_obj, macaddr);
    if (!(!(curr_peer).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: NULL tdls peer\0".as_ptr()) as *const u8), ((b"tdls_set_peer_caps\0".as_ptr()) as *const u8));
        return;
    }
    feature = ((*(soc_obj)).tdls_configs).tdls_feature_flags;
    if ((((16 as i32)) & ((((*((((&raw mut (*(req_info)).extn_capability)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32)))) != 0 {
        is_buffer_sta = (((1 as i32)) as u8);
    }
    if ((((64 as i32)) & ((((*((((&raw mut (*(req_info)).extn_capability)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32)))) != 0 {
        is_off_channel_supported = (((1 as i32)) as u8);
    }
    if (((((feature) & ((((2 as i32)) as u32)))) != 0) && (((((*(req_info)).is_qos_wmm_sta) as i32)) != 0)) {
        is_qos_wmm_sta = (((1 as i32)) as u8);
    }
    (*(curr_peer)).uapsd_queues = (*(req_info)).uapsd_queues;
    (*(curr_peer)).max_sp = (*(req_info)).max_sp;
    (*(curr_peer)).buf_sta_capable = is_buffer_sta;
    (*(curr_peer)).off_channel_capable = is_off_channel_supported;
    qdf_mem_copy((((((&raw mut (*(curr_peer)).supported_chan_freq)) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut (*(req_info)).supported_chan_freq)) as *mut u32)) as *const core::ffi::c_void), (((((4u64)).wrapping_mul((((*(req_info)).supported_channels_len) as u64)))) as u32));
    (*(curr_peer)).supported_channels_len = (*(req_info)).supported_channels_len;
    qdf_mem_copy((((((&raw mut (*(curr_peer)).supported_oper_classes)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(req_info)).supported_oper_classes)) as *mut u8)) as *const core::ffi::c_void), (((*(req_info)).supported_oper_classes_len) as u32));
    (*(curr_peer)).supported_oper_classes_len = (*(req_info)).supported_oper_classes_len;
    (*(curr_peer)).qos = is_qos_wmm_sta;
    tdls_update_off_chan_peer_caps(vdev_obj, soc_obj, curr_peer);
}

// source line 1107
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_set_valid(mut vdev_obj: *mut tdls_vdev_priv_obj, mut macaddr: *const u8) -> u32 {
    let mut peer: *mut tdls_peer = tdls_find_peer(vdev_obj, macaddr);
    if (!(!(peer).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: peer is NULL\0".as_ptr()) as *const u8), ((b"tdls_set_valid\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(peer)).valid_entry = ((1 as i32)) != 0;
    return (0 as u32);
}

// source line 1123
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_set_force_peer(mut vdev_obj: *mut tdls_vdev_priv_obj, mut macaddr: *const u8, mut forcepeer: bool) -> u32 {
    let mut peer: *mut tdls_peer = tdls_find_peer(vdev_obj, macaddr);
    if (!(!(peer).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: peer is NULL\0".as_ptr()) as *const u8), ((b"tdls_set_force_peer\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(peer)).is_forced_peer = forcepeer;
    return (0 as u32);
}

// source line 1138
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_set_callback(mut peer: *mut tdls_peer, mut callback: Option<unsafe extern "C" fn(*const u8, u32, u32, u32, i32, *mut core::ffi::c_void) -> i32>) -> u32 {
    if (!(!(peer).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: peer is NULL\0".as_ptr()) as *const u8), ((b"tdls_set_callback\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(peer)).state_change_notification = callback;
    return (0 as u32);
}

// source line 1150
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_set_extctrl_param(mut peer: *mut tdls_peer, mut ch_freq: u32, mut max_latency: u32, mut op_class: u32, mut min_bandwidth: u32) -> u32 {
    if (!(!(peer).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: peer is NULL\0".as_ptr()) as *const u8), ((b"tdls_set_extctrl_param\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(peer)).op_class_for_pref_off_chan = ((op_class) as u8);
    (*(peer)).pref_off_chan_freq = ch_freq;
    return (0 as u32);
}

// source line 1164
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_update_peer_kickout_count(mut vdev: *mut wlan_objmgr_vdev, mut macaddr: *mut u8) -> u32 {
    let mut soc_obj: *mut tdls_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_soc_priv_obj);
    let mut vdev_obj: *mut tdls_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_vdev_priv_obj);
    let mut curr_peer: *mut tdls_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_peer);
    let mut status: u32 = tdls_get_vdev_objects(vdev, (((&raw mut (vdev_obj))) as *mut *mut tdls_vdev_priv_obj), (((&raw mut (soc_obj))) as *mut *mut tdls_soc_priv_obj));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: Error getting TDLS priv objects\0".as_ptr()) as *const u8), ((b"tdls_update_peer_kickout_count\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    curr_peer = tdls_find_peer(vdev_obj, ((macaddr) as *const u8));
    if (!(!(curr_peer).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: tdls peer not found for mac:\0".as_ptr()) as *const u8), ((b"tdls_update_peer_kickout_count\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    { let __lp = ((&raw mut (*(curr_peer)).sta_kickout_count)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    __qdf_trace_noop((0 as u32), ((b"vdev:%d TDLS peer: %pM\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), macaddr);
    return (0 as u32);
}

// source line 1191
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_reset_peer(mut vdev_obj: *mut tdls_vdev_priv_obj, mut macaddr: *const u8) -> u32 {
    let mut soc_obj: *mut tdls_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_soc_priv_obj);
    let mut curr_peer: *mut tdls_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_peer);
    let mut config: *mut tdls_user_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_user_config);
    let mut reg_bw_offset: u8 = 0 as u8;
    soc_obj = wlan_vdev_get_tdls_soc_obj((*(vdev_obj)).vdev);
    if (!(!(soc_obj).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: NULL psoc object\0".as_ptr()) as *const u8), ((b"tdls_reset_peer\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    curr_peer = tdls_find_peer(vdev_obj, macaddr);
    if (!(!(curr_peer).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: NULL tdls peer\0".as_ptr()) as *const u8), ((b"tdls_reset_peer\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (!((*(curr_peer)).is_forced_peer)) {
        config = (((&raw mut (*(soc_obj)).tdls_configs)) as *mut tdls_user_config);
        tdls_fill_pref_off_chan_info(vdev_obj, soc_obj, curr_peer);
        (*(curr_peer)).op_class_for_pref_off_chan = tdls_get_opclass_from_bandwidth((*(vdev_obj)).vdev, (*(curr_peer)).pref_off_chan_freq, (*(curr_peer)).pref_off_chan_width, (((&raw mut (reg_bw_offset))) as *mut u8));
    }
    if (*(curr_peer)).is_peer_idle_timer_initialised {
        __qdf_trace_noop((0 as u32), ((b"%pM: destroy  idle timer \0".as_ptr()) as *const u8), (((&raw mut ((*(curr_peer)).peer_mac).bytes)) as *mut u8));
        qdf_mc_timer_stop((((&raw mut (*(curr_peer)).peer_idle_timer)) as *mut qdf_mc_timer_s));
        qdf_mc_timer_destroy((((&raw mut (*(curr_peer)).peer_idle_timer)) as *mut qdf_mc_timer_s));
        (*(curr_peer)).is_peer_idle_timer_initialised = ((0 as i32)) != 0;
    }
    tdls_set_peer_link_status(curr_peer, (0 as u32), ((-1i128) as i32));
    (*(curr_peer)).valid_entry = ((0 as i32)) != 0;
    return (0 as u32);
}

// source line 1236
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_peer_idle_timers_destroy(mut vdev_obj: *mut tdls_vdev_priv_obj) {
    let mut i: u16 = 0 as u16;
    let mut peer: *mut tdls_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_peer);
    let mut head: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut p_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut status: u32 = 0 as u32;
    if (!(!(vdev_obj).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: NULL tdls vdev object\0".as_ptr()) as *const u8), ((b"tdls_peer_idle_timers_destroy\0".as_ptr()) as *const u8));
        return;
    }
    {
        i = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((16 as i32)))) { break '__kf_loop_1; }
            head = (((((((&raw mut (*(vdev_obj)).peer_list)) as *mut qdf_list_s)).wrapping_offset((i) as isize))) as *mut qdf_list_s);
            status = qdf_list_peek_front(head, (((&raw mut (p_node))) as *mut *mut list_head));
            '__kf_loop_2: while (((0 as u32)) == (status)) {
                peer = { {
}
(((((((p_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut tdls_peer) };
                if ((!(peer).is_null()) && (((((*(peer)).is_peer_idle_timer_initialised) as i32)) != 0)) {
                    __qdf_trace_noop((0 as u32), ((b"%pM: destroy  idle timer \0".as_ptr()) as *const u8), (((&raw mut ((*(peer)).peer_mac).bytes)) as *mut u8));
                    qdf_mc_timer_stop((((&raw mut (*(peer)).peer_idle_timer)) as *mut qdf_mc_timer_s));
                    qdf_mc_timer_destroy((((&raw mut (*(peer)).peer_idle_timer)) as *mut qdf_mc_timer_s));
                }
                status = qdf_list_peek_next(head, p_node, (((&raw mut (p_node))) as *mut *mut list_head));
            }
        }
    }
}

// source line 1268
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_free_peer_list(mut vdev_obj: *mut tdls_vdev_priv_obj) {
    let mut i: u16 = 0 as u16;
    let mut peer: *mut tdls_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_peer);
    let mut head: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut p_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    if (!(!(vdev_obj).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: NULL tdls vdev object\0".as_ptr()) as *const u8), ((b"tdls_free_peer_list\0".as_ptr()) as *const u8));
        return;
    }
    {
        i = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((16 as i32)))) { break '__kf_loop_1; }
            head = (((((((&raw mut (*(vdev_obj)).peer_list)) as *mut qdf_list_s)).wrapping_offset((i) as isize))) as *mut qdf_list_s);
            '__kf_loop_2: while (((0 as u32)) == (qdf_list_remove_front(head, (((&raw mut (p_node))) as *mut *mut list_head)))) {
                peer = { {
}
(((((((p_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut tdls_peer) };
                __qdf_mem_free(((peer) as *mut core::ffi::c_void));
            }
            qdf_list_destroy(head);
        }
    }
}

