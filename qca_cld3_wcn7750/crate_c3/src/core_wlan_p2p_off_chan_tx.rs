// ===========================================================================
// LAYER 1: Module Core Logic — wlan_p2p_off_chan_tx
// Source: qcom/opensource/wlan/qcacld-3.0/components/p2p/core/src/wlan_p2p_off_chan_tx.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 51
#[inline(always)]
unsafe extern "C" fn p2p_psoc_get_tx_ops(mut psoc: *mut wlan_objmgr_psoc) -> *mut wlan_lmac_if_p2p_tx_ops {
    return (((&raw mut (*(((*(psoc)).soc_cb).tx_ops)).p2p)) as *mut wlan_lmac_if_p2p_tx_ops);
}

// source line 64
unsafe extern "C" fn p2p_tx_context_check_valid(mut tx_ctx: *mut tx_action_context) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut p2p_soc_obj: *mut p2p_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_soc_priv_obj);
    if (!(!(tx_ctx).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null tx action context\0".as_ptr()) as *const u8), ((b"p2p_tx_context_check_valid\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    p2p_soc_obj = (*(tx_ctx)).p2p_soc_obj;
    if (!(!(p2p_soc_obj).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null p2p soc private object\0".as_ptr()) as *const u8), ((b"p2p_tx_context_check_valid\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    psoc = (*(p2p_soc_obj)).soc;
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null p2p soc object\0".as_ptr()) as *const u8), ((b"p2p_tx_context_check_valid\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (!(!((*(tx_ctx)).buf).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null tx buffer\0".as_ptr()) as *const u8), ((b"p2p_tx_context_check_valid\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 152
unsafe extern "C" fn p2p_vdev_check_valid(mut tx_ctx: *mut tx_action_context) -> u32 {
    let mut mode: u32 = 0 as u32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut p2p_soc_obj: *mut p2p_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_soc_priv_obj);
    let mut status: u32 = (0 as u32);
    p2p_soc_obj = (*(tx_ctx)).p2p_soc_obj;
    psoc = (*(p2p_soc_obj)).soc;
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (((*(tx_ctx)).vdev_id) as u8), (((15 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null vdev object\0".as_ptr()) as *const u8), ((b"p2p_vdev_check_valid\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    mode = wlan_vdev_mlme_get_opmode(vdev);
    __qdf_trace_noop((((78 as i32)) as u32), ((b"vdev mode:%d\0".as_ptr()) as *const u8), mode);
    if ((((((((mode) == ((0 as u32)))) && (((((*(tx_ctx)).frame_info).sub_type) == ((((5 as i32)) as u32)))))) && ((!((((((*(tx_ctx)).opmode) == ((((7 as i32)) as u32)))) && ((((ucfg_p2p_is_sta_vdev_usage_allowed_for_p2p_dev(psoc)) as i32)) != 0))))))) || (((((((mode) == ((((1 as i32)) as u32)))) || (((mode) == ((((3 as i32)) as u32)))))) && (((((((((*(tx_ctx)).frame_info).sub_type) == ((((5 as i32)) as u32)))) || (((((*(tx_ctx)).frame_info).sub_type) == ((((10 as i32)) as u32)))))) || (((((*(tx_ctx)).frame_info).sub_type) == ((((12 as i32)) as u32))))))))) {
        __qdf_trace_noop((((78 as i32)) as u32), ((b"drop frame, mode:%d, sub type:%d\0".as_ptr()) as *const u8), mode, ((*(tx_ctx)).frame_info).sub_type);
        status = (((16 as i32)) as u32);
    }
    if ((((((((((mode) == ((((1 as i32)) as u32)))) && (((((*(tx_ctx)).frame_info).sub_type) == ((((13 as i32)) as u32)))))) && (((((*(tx_ctx)).frame_info).public_action_type) == ((((17 as i32)) as u32)))))) && (((((*(tx_ctx)).frame_info).action_type) == ((((3 as i32)) as u32)))))) && ((!((((((wlan_vdev_mlme_feat_cap_get(vdev, (((1073741824 as i32)) as u32))) as i32)) != 0) && ((!((*(tx_ctx)).off_chan)))))))) {
        __qdf_trace_noop((((78 as i32)) as u32), ((b"drop action frame for SAP\0".as_ptr()) as *const u8));
        status = (((16 as i32)) as u32);
    }
    wlan_objmgr_vdev_release_ref(vdev, (((15 as i32)) as u32));
    return status;
}

// source line 214
unsafe extern "C" fn p2p_check_and_update_channel(mut tx_ctx: *mut tx_action_context) -> u32 {
    let mut mode: u32 = 0 as u32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut p2p_soc_obj: *mut p2p_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_soc_priv_obj);
    let mut curr_roc_ctx: *mut p2p_roc_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_roc_context);
    if (((!(!(tx_ctx).is_null()))) || (((*(tx_ctx)).chan_freq) != 0)) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL tx ctx or channel valid\0".as_ptr()) as *const u8), ((b"p2p_check_and_update_channel\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    p2p_soc_obj = (*(tx_ctx)).p2p_soc_obj;
    psoc = (*(p2p_soc_obj)).soc;
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (((*(tx_ctx)).vdev_id) as u8), (((15 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null vdev object\0".as_ptr()) as *const u8), ((b"p2p_check_and_update_channel\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    mode = wlan_vdev_mlme_get_opmode(vdev);
    curr_roc_ctx = p2p_find_current_roc_ctx(p2p_soc_obj);
    if ((!(curr_roc_ctx).is_null()) && (((((((mode) == ((((7 as i32)) as u32)))) || (((mode) == ((((2 as i32)) as u32)))))) || (((mode) == ((((3 as i32)) as u32))))))) {
        (*(tx_ctx)).chan_freq = (*(curr_roc_ctx)).chan_freq;
    }
    wlan_objmgr_vdev_release_ref(vdev, (((15 as i32)) as u32));
    return (0 as u32);
}

// source line 259
#[unsafe(no_mangle)]
pub unsafe extern "C" fn p2p_get_p2pie_ptr(mut ie: *const u8, mut ie_len: u16) -> *const u8 {
    return wlan_get_vendor_ie_ptr_from_oui(((b"Po\xef\xbf\xbd\t\0".as_ptr()) as *const u8), (((4 as i32)) as u8), ie, ie_len);
}

// source line 265
#[unsafe(no_mangle)]
pub unsafe extern "C" fn p2p_get_p2p2_ie_ptr(mut ie: *const u8, mut ie_len: u16) -> *const u8 {
    return wlan_get_vendor_ie_ptr_from_oui(((b"Po\xef\xbf\xbd(\0".as_ptr()) as *const u8), (((4 as i32)) as u8), ie, ie_len);
}

// source line 280
unsafe extern "C" fn p2p_get_p2pie_from_probe_rsp(mut tx_ctx: *mut tx_action_context) -> *const u8 {
    let mut ie: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut p2p_ie: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut tmp_p2p_ie: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut ie_len: u16 = 0 as u16;
    if (((*(tx_ctx)).buf_len) <= ((36 as i32))) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid header len for probe response\0".as_ptr()) as *const u8), ((b"p2p_get_p2pie_from_probe_rsp\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    }
    ie = ((((*(tx_ctx)).buf).wrapping_offset(((36 as i32)) as isize)) as *const u8);
    ie_len = (((((*(tx_ctx)).buf_len).wrapping_sub((36 as i32)))) as u16);
    p2p_ie = p2p_get_p2pie_ptr(ie, ie_len);
    '__kf_loop_1: while ((!(p2p_ie).is_null()) && ((((255 as i32)) == ((((*(p2p_ie).wrapping_offset(((1 as i32)) as isize))) as i32))))) {
        ie_len = (((((((*(tx_ctx)).buf_len) as i64)).wrapping_sub(((((((p2p_ie) as usize as isize).wrapping_sub(((*(tx_ctx)).buf) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)))) as u16);
        if ((((ie_len) as i32)) > ((2 as i32))) {
            ie = ((p2p_ie).wrapping_offset(((255 as i32)) as isize)).wrapping_offset(((2 as i32)) as isize);
            tmp_p2p_ie = p2p_get_p2pie_ptr(ie, ie_len);
        }
        if !(tmp_p2p_ie).is_null() {
            p2p_ie = tmp_p2p_ie;
            tmp_p2p_ie = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
        } else {
            break '__kf_loop_1;
        }
    }
    return p2p_ie;
}

// source line 324
unsafe extern "C" fn p2p_get_presence_noa_attr(mut pies: *const u8, mut length: i32) -> *const u8 {
    let mut left: i32 = length;
    let mut ptr: *const u8 = pies;
    let mut elem_id: u8 = 0 as u8;
    let mut elem_len: u16 = 0 as u16;
    __qdf_trace_noop((((78 as i32)) as u32), ((b"pies:%pK, length:%d\0".as_ptr()) as *const u8), pies, length);
    '__kf_loop_1: while ((left) >= ((3 as i32))) {
        elem_id = (*(ptr).wrapping_offset(((0 as i32)) as isize));
        elem_len = (((((((((*(ptr).wrapping_offset(((1 as i32)) as isize))) as u16)) as i32)) | ((((((*(ptr).wrapping_offset(((2 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) as u16);
        { let __old = left; let __nv = __old.wrapping_sub((3 as i32)); left = __nv; __nv };
        if ((((elem_len) as i32)) > (left)) {
            qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ****Invalid IEs, elem_len=%d left=%d*****\0".as_ptr()) as *const u8), ((b"p2p_get_presence_noa_attr\0".as_ptr()) as *const u8), ((elem_len) as i32), left);
            return (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
        }
        if ((((elem_id) as i32)) == ((12 as i32))) {
            return ptr;
        }
        { let __old = left; let __nv = __old.wrapping_sub(((elem_len) as i32)); left = __nv; __nv };
        { let __old = ptr; let __nv = __old.wrapping_offset((((((elem_len) as i32)).wrapping_add((3 as i32)))) as isize); ptr = __nv; __nv };
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
}

// source line 364
unsafe extern "C" fn p2p_get_noa_attr_stream_in_mult_p2p_ies(mut noa_stream: *mut u8, mut noa_len: u8, mut overflow_len: u8) -> u8 {
    let mut overflow_p2p_stream: [u8; 31] = core::mem::zeroed::<[u8; 31]>();
    __qdf_trace_noop((((78 as i32)) as u32), ((b"noa_stream:%pK, noa_len:%d, overflow_len:%d\0".as_ptr()) as *const u8), noa_stream, ((noa_len) as i32), ((overflow_len) as i32));
    if ((((((((noa_len) as i32)) <= ((37 as i32)))) && (((((noa_len) as i32)) >= (((overflow_len) as i32)))))) && (((((overflow_len) as i32)) <= ((31 as i32))))) {
        qdf_mem_copy((((((&raw mut (overflow_p2p_stream))) as *mut u8)) as *mut core::ffi::c_void), ((((noa_stream).wrapping_offset((((noa_len) as i32)) as isize)).wrapping_offset(((((overflow_len) as i32)) as isize).wrapping_neg())) as *const core::ffi::c_void), ((overflow_len) as u32));
        (*(noa_stream).wrapping_offset((((((noa_len) as i32)).wrapping_sub(((overflow_len) as i32)))) as isize)) = (((221 as i32)) as u8);
        (*(noa_stream).wrapping_offset((((((((noa_len) as i32)).wrapping_sub(((overflow_len) as i32)))).wrapping_add((1 as i32)))) as isize)) = ((((((overflow_len) as i32)).wrapping_add((4 as i32)))) as u8);
        qdf_mem_copy((((((noa_stream).wrapping_offset((((noa_len) as i32)) as isize)).wrapping_offset(((((overflow_len) as i32)) as isize).wrapping_neg())).wrapping_offset(((2 as i32)) as isize)) as *mut core::ffi::c_void), ((b"Po\xef\xbf\xbd\t\0".as_ptr()) as *const core::ffi::c_void), (((4 as i32)) as u32));
        qdf_mem_copy(((((((noa_stream).wrapping_offset((((noa_len) as i32)) as isize)).wrapping_offset(((2 as i32)) as isize)).wrapping_offset(((4 as i32)) as isize)).wrapping_offset(((((overflow_len) as i32)) as isize).wrapping_neg())) as *mut core::ffi::c_void), (((((&raw mut (overflow_p2p_stream))) as *mut u8)) as *const core::ffi::c_void), ((overflow_len) as u32));
    }
    return ((((((noa_len) as i32)).wrapping_add((6 as i32)))) as u8);
}

// source line 399
unsafe extern "C" fn p2p_get_vdev_noa_info(mut tx_ctx: *mut tx_action_context) -> *mut p2p_noa_info {
    let mut p2p_vdev_obj: *mut p2p_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_vdev_priv_obj);
    let mut p2p_soc_obj: *mut p2p_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_soc_priv_obj);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut mode: u32 = 0 as u32;
    let mut noa_info: *mut p2p_noa_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_noa_info);
    '__lbl_fail: {
        noa_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_noa_info);
        p2p_soc_obj = (*(tx_ctx)).p2p_soc_obj;
        psoc = (*(p2p_soc_obj)).soc;
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (((*(tx_ctx)).vdev_id) as u8), (((15 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev obj is NULL\0".as_ptr()) as *const u8), ((b"p2p_get_vdev_noa_info\0".as_ptr()) as *const u8));
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_noa_info);
        }
        mode = wlan_vdev_mlme_get_opmode(vdev);
        __qdf_trace_noop((((78 as i32)) as u32), ((b"vdev mode:%d\0".as_ptr()) as *const u8), mode);
        if ((mode) != ((((3 as i32)) as u32))) {
            __qdf_trace_noop((((78 as i32)) as u32), ((b"invalid p2p vdev mode:%d\0".as_ptr()) as *const u8), mode);
            break '__lbl_fail;
        }
        p2p_vdev_obj = ((wlan_objmgr_vdev_get_comp_private_obj(vdev, (((5 as i32)) as u32))) as *mut p2p_vdev_priv_obj);
        if (((!(!(p2p_vdev_obj).is_null()))) || ((!(!((*(p2p_vdev_obj)).noa_info).is_null())))) {
            __qdf_trace_noop((((78 as i32)) as u32), ((b"null noa info\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        noa_info = (*(p2p_vdev_obj)).noa_info;
    } // label: fail
    wlan_objmgr_vdev_release_ref(vdev, (((15 as i32)) as u32));
    return noa_info;
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_noa_info)
}

// source line 450
unsafe extern "C" fn p2p_get_noa_attr_stream(mut tx_ctx: *mut tx_action_context, mut pnoa_stream: *mut u8) -> u8 {
    let mut noa_info: *mut p2p_noa_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_noa_info);
    let mut noa_desc_0: *mut noa_descriptor = (core::ptr::null_mut::<core::ffi::c_void>() as *mut noa_descriptor);
    let mut noa_desc_1: *mut noa_descriptor = (core::ptr::null_mut::<core::ffi::c_void>() as *mut noa_descriptor);
    let mut pbody: *mut u8 = pnoa_stream;
    let mut len: u8 = (0 as u8);
    noa_info = p2p_get_vdev_noa_info(tx_ctx);
    if (!(!(noa_info).is_null())) {
        __qdf_trace_noop((((78 as i32)) as u32), ((b"not valid noa information\0".as_ptr()) as *const u8));
        return (0 as u8);
    }
    noa_desc_0 = (((((((&raw mut (*(noa_info)).noa_desc)) as *mut noa_descriptor)).wrapping_offset(((0 as i32)) as isize))) as *mut noa_descriptor);
    noa_desc_1 = (((((((&raw mut (*(noa_info)).noa_desc)) as *mut noa_descriptor)).wrapping_offset(((1 as i32)) as isize))) as *mut noa_descriptor);
    if (((((!(((*(noa_desc_0)).duration) != 0))) && ((!(((*(noa_desc_1)).duration) != 0))))) && ((!(((*(noa_info)).opps_ps) != 0)))) {
        __qdf_trace_noop((((78 as i32)) as u32), ((b"opps ps and duration are 0\0".as_ptr()) as *const u8));
        return (0 as u8);
    }
    (*(pbody).wrapping_offset(((0 as i32)) as isize)) = (((12 as i32)) as u8);
    (*(pbody).wrapping_offset(((3 as i32)) as isize)) = (((*(noa_info)).index) as u8);
    (*(pbody).wrapping_offset(((4 as i32)) as isize)) = (((((*(noa_info)).ct_window) | ((((*(noa_info)).opps_ps) << (((7 as i32)) as u32))))) as u8);
    len = (((5 as i32)) as u8);
    { let __old = pbody; let __nv = __old.wrapping_offset((((len) as i32)) as isize); pbody = __nv; __nv };
    if ((*(noa_desc_0)).duration) != 0 {
        (*(pbody)) = (((*(noa_desc_0)).type_count) as u8);
        { let __old = pbody; let __nv = __old.wrapping_offset(((1 as i32)) as isize); pbody = __nv; __nv };
        { let __old = len; let __nv = __old.wrapping_add((((1 as i32)) as u8)); len = __nv; __nv };
        (*(((pbody) as *mut u32))) = (*(noa_desc_0)).duration;
        { let __old = pbody; let __nv = __old.wrapping_offset(((4u64)) as isize); pbody = __nv; __nv };
        { let __old = len; let __nv = __old.wrapping_add((((4 as i32)) as u8)); len = __nv; __nv };
        (*(((pbody) as *mut u32))) = (*(noa_desc_0)).interval;
        { let __old = pbody; let __nv = __old.wrapping_offset(((4u64)) as isize); pbody = __nv; __nv };
        { let __old = len; let __nv = __old.wrapping_add((((4 as i32)) as u8)); len = __nv; __nv };
        (*(((pbody) as *mut u32))) = (*(noa_desc_0)).start_time;
        { let __old = pbody; let __nv = __old.wrapping_offset(((4u64)) as isize); pbody = __nv; __nv };
        { let __old = len; let __nv = __old.wrapping_add((((4 as i32)) as u8)); len = __nv; __nv };
    }
    if ((*(noa_desc_1)).duration) != 0 {
        (*(pbody)) = (((*(noa_desc_1)).type_count) as u8);
        { let __old = pbody; let __nv = __old.wrapping_offset(((1 as i32)) as isize); pbody = __nv; __nv };
        { let __old = len; let __nv = __old.wrapping_add((((1 as i32)) as u8)); len = __nv; __nv };
        (*(((pbody) as *mut u32))) = (*(noa_desc_1)).duration;
        { let __old = pbody; let __nv = __old.wrapping_offset(((4u64)) as isize); pbody = __nv; __nv };
        { let __old = len; let __nv = __old.wrapping_add((((4 as i32)) as u8)); len = __nv; __nv };
        (*(((pbody) as *mut u32))) = (*(noa_desc_1)).interval;
        { let __old = pbody; let __nv = __old.wrapping_offset(((4u64)) as isize); pbody = __nv; __nv };
        { let __old = len; let __nv = __old.wrapping_add((((4 as i32)) as u8)); len = __nv; __nv };
        (*(((pbody) as *mut u32))) = (*(noa_desc_1)).start_time;
        { let __old = pbody; let __nv = __old.wrapping_offset(((4u64)) as isize); pbody = __nv; __nv };
        { let __old = len; let __nv = __old.wrapping_add((((4 as i32)) as u8)); len = __nv; __nv };
    }
    pbody = (pnoa_stream).wrapping_offset(((1 as i32)) as isize);
    (*(((pbody) as *mut u16))) = ((((((len) as i32)).wrapping_sub((3 as i32)))) as u16);
    return len;
}

// source line 535
unsafe extern "C" fn p2p_update_noa_stream(mut tx_ctx: *mut tx_action_context, mut p2p_ie: *mut u8, mut noa_attr: *const u8, mut total_len: *mut u32, mut noa_stream: *mut u8) -> u16 {
    let mut noa_len: u16 = 0 as u16;
    let mut overflow_len: u16 = 0 as u16;
    let mut orig_len: u8 = 0 as u8;
    let mut nbytes_copy: u32 = 0 as u32;
    let mut buf_len: u32 = (*(total_len));
    noa_len = ((p2p_get_noa_attr_stream(tx_ctx, noa_stream)) as u16);
    if ((((noa_len) as i32)) <= ((0 as i32))) {
        __qdf_trace_noop((((78 as i32)) as u32), ((b"do not find out noa attr\0".as_ptr()) as *const u8));
        return (0 as u16);
    }
    orig_len = (*(p2p_ie).wrapping_offset(((1 as i32)) as isize));
    if !(noa_attr).is_null() {
        noa_len = (((((((*(noa_attr).wrapping_offset(((1 as i32)) as isize))) as i32)) | ((((((*(noa_attr).wrapping_offset(((2 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) as u16);
        { let __old = orig_len; let __nv = __old.wrapping_sub(((((((((noa_len) as i32)).wrapping_add((1 as i32)))).wrapping_add((2 as i32)))) as u8)); orig_len = __nv; __nv };
        { let __old = buf_len; let __nv = __old.wrapping_sub(((((((((noa_len) as i32)).wrapping_add((1 as i32)))).wrapping_add((2 as i32)))) as u32)); buf_len = __nv; __nv };
        (*(p2p_ie).wrapping_offset(((1 as i32)) as isize)) = orig_len;
    }
    if (((((((*(p2p_ie).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add(((noa_len) as i32)))) > ((255 as i32))) {
        overflow_len = (((((((((*(p2p_ie).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add(((noa_len) as i32)))).wrapping_sub((255 as i32)))) as u16);
        noa_len = ((p2p_get_noa_attr_stream_in_mult_p2p_ies(noa_stream, ((noa_len) as u8), ((overflow_len) as u8))) as u16);
        (*(p2p_ie).wrapping_offset(((1 as i32)) as isize)) = (((255 as i32)) as u8);
    } else {
        { let __lp = (((p2p_ie).wrapping_offset(((1 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = __old.wrapping_add(((((noa_len) as i32)) as u8)); *__lp = __nv; __nv };
    }
    (*(total_len)) = buf_len;
    nbytes_copy = ((((((((((p2p_ie).wrapping_offset((((orig_len) as i32)) as isize)).wrapping_offset(((2 as i32)) as isize)) as usize as isize).wrapping_sub(((*(tx_ctx)).buf) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u32);
    __qdf_trace_noop((((78 as i32)) as u32), ((b"noa_len=%d orig_len=%d p2p_ie=%pK buf_len=%d nbytes copy=%d \0".as_ptr()) as *const u8), ((noa_len) as i32), ((orig_len) as i32), p2p_ie, buf_len, nbytes_copy);
    return noa_len;
}

// source line 588
unsafe extern "C" fn p2p_set_ht_caps(mut tx_ctx: *mut tx_action_context, mut num_bytes: u32) {
}

// source line 603
unsafe extern "C" fn p2p_get_next_seq_num(mut seq_num: *mut u16, mut tx_ctx: *mut tx_action_context, mut ta: *mut u8) -> u16 {
    let mut random_num: u16 = 0 as u16;
    let mut random_num_bitmask: u16 = (((1023 as i32)) as u16);
    let mut new_seq_num: u16 = (0 as u16);
    let mut seq_num_bitmask: u16 = (((4095 as i32)) as u16);
    let mut p2p_vdev_obj: *mut p2p_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_vdev_priv_obj);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut is_new_random_ta: bool = false;
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc((*((*(tx_ctx)).p2p_soc_obj)).soc, (((*(tx_ctx)).vdev_id) as u8), (((15 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        __qdf_trace_noop((((78 as i32)) as u32), ((b"vdev is null\0".as_ptr()) as *const u8));
        return (0 as u16);
    }
    p2p_vdev_obj = ((wlan_objmgr_vdev_get_comp_private_obj(vdev, (((5 as i32)) as u32))) as *mut p2p_vdev_priv_obj);
    if (!(!(p2p_vdev_obj).is_null())) {
        wlan_objmgr_vdev_release_ref(vdev, (((15 as i32)) as u32));
        __qdf_trace_noop((((78 as i32)) as u32), ((b"p2p vdev object is NULL\0".as_ptr()) as *const u8));
        return (0 as u16);
    }
    is_new_random_ta = (qdf_mem_cmp((((((&raw mut (*(p2p_vdev_obj)).prev_action_frame_addr2)) as *mut u8)) as *const core::ffi::c_void), ((ta) as *const core::ffi::c_void), (((6 as i32)) as u64))) != 0;
    if (((((is_new_random_ta) as i32)) != 0) && ((((p2p_param::__bf_get_is_random_seq_num_enabled((((&raw mut (*((*(tx_ctx)).p2p_soc_obj)).param)) as *const p2p_param))) as i32)) != 0)) {
        qdf_get_random_bytes((((((&raw mut (random_num))) as *mut u16)) as *mut core::ffi::c_void), (((2u64)) as i32));
        { let __old = random_num; let __nv = (__old & (((((random_num_bitmask) as i32)) as u16))); random_num = __nv; __nv };
        new_seq_num = (((((((((*(seq_num))) as i32)).wrapping_add(((random_num) as i32)))) & (((seq_num_bitmask) as i32)))) as u16);
        qdf_mem_copy((((((&raw mut (*(p2p_vdev_obj)).prev_action_frame_addr2)) as *mut u8)) as *mut core::ffi::c_void), ((ta) as *const core::ffi::c_void), (((6 as i32)) as u32));
    } else {
        new_seq_num = wlan_peer_mlme_get_next_seq_num(seq_num);
    }
    (*(seq_num)) = new_seq_num;
    wlan_objmgr_vdev_release_ref(vdev, (((15 as i32)) as u32));
    return new_seq_num;
}

// source line 663
unsafe extern "C" fn p2p_populate_mac_header(mut tx_ctx: *mut tx_action_context) -> u32 {
    let mut seq_ctl: *mut wlan_seq_ctl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_seq_ctl);
    let mut wh: *mut wlan_frame_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_frame_hdr);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut mac_addr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut seq_num: u16 = (((4096 as i32)) as u16);
    let mut seq_num_cur: u16 = 0 as u16;
    let mut pdev_id: u8 = 0 as u8;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut opmode: u32 = 0 as u32;
    psoc = (*((*(tx_ctx)).p2p_soc_obj)).soc;
    wh = (((*(tx_ctx)).buf) as *mut wlan_frame_hdr);
    { let __lp = ((((((&raw mut (*(wh)).i_fc)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((64 as i32)))) as u8))); *__lp = __nv; __nv };
    mac_addr = (((((&raw mut (*(wh)).i_addr1)) as *mut u8)) as *mut core::ffi::c_void);
    pdev_id = ((wlan_get_pdev_id_from_vdev_id(psoc, (((*(tx_ctx)).vdev_id) as u8), (((15 as i32)) as u32))) as u8);
    peer = wlan_objmgr_get_peer(psoc, pdev_id, ((mac_addr) as *const u8), (((15 as i32)) as u32));
    if (!(!(peer).is_null())) {
        mac_addr = (((((&raw mut (*(wh)).i_addr2)) as *mut u8)) as *mut core::ffi::c_void);
        peer = wlan_objmgr_get_peer(psoc, pdev_id, ((mac_addr) as *const u8), (((15 as i32)) as u32));
    }
    if (!(!(peer).is_null())) {
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (((*(tx_ctx)).vdev_id) as u8), (((15 as i32)) as u32));
        if !(vdev).is_null() {
            opmode = wlan_vdev_mlme_get_opmode(vdev);
            if ((((opmode) == ((((16 as i32)) as u32)))) || (((((*(tx_ctx)).rand_mac_tx) as i32)) != 0)) {
                mac_addr = ((wlan_vdev_mlme_get_macaddr(vdev)) as *mut core::ffi::c_void);
                peer = wlan_objmgr_get_peer(psoc, pdev_id, ((mac_addr) as *const u8), (((15 as i32)) as u32));
            }
            if (((((*(tx_ctx)).opmode) == ((((7 as i32)) as u32)))) && ((((p2p_is_sta_vdev_usage_allowed_for_p2p_dev(psoc)) as i32)) != 0)) {
                seq_num_cur = mlme_get_p2p_device_seq_num(vdev);
                seq_num = p2p_get_next_seq_num((((&raw mut (seq_num_cur))) as *mut u16), tx_ctx, (((&raw mut (*(wh)).i_addr2)) as *mut u8));
                mlme_set_p2p_device_seq_num(vdev, seq_num_cur);
            }
            wlan_objmgr_vdev_release_ref(vdev, (((15 as i32)) as u32));
        }
    }
    if (((!(!(peer).is_null()))) && (((((seq_num) as i32)) == ((4096 as i32))))) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: no valid peer\0".as_ptr()) as *const u8), ((b"p2p_populate_mac_header\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if !(peer).is_null() {
        seq_num = p2p_get_next_seq_num((((&raw mut ((*(peer)).peer_mlme).seq_num)) as *mut u16), tx_ctx, (((&raw mut (*(wh)).i_addr2)) as *mut u8));
    }
    seq_ctl = ((((*(tx_ctx)).buf).wrapping_offset(((22 as i32)) as isize)) as *mut wlan_seq_ctl);
    wlan_seq_ctl::__bf_set_seq_num_lo(((seq_ctl) as *mut wlan_seq_ctl), ((((((seq_num) as i32)) & ((15 as i32)))) as u8));
    wlan_seq_ctl::__bf_set_seq_num_hi(((seq_ctl) as *mut wlan_seq_ctl), ((((((((seq_num) as i32)) & ((4080 as i32)))) >> (((4 as i32)) as u32))) as u8));
    __qdf_trace_noop((((78 as i32)) as u32), ((b"seq num: %d\0".as_ptr()) as *const u8), ((seq_num) as i32));
    if !(peer).is_null() {
        wlan_objmgr_peer_release_ref(peer, (((15 as i32)) as u32));
    }
    return (0 as u32);
}

// source line 751
unsafe extern "C" fn p2p_get_frame_type_str(mut frame_info: *mut p2p_frame_info) -> *mut u8 {
    if (((*(frame_info)).r#type) == ((((1 as i32)) as u32))) {
        return ((b"Not support frame\0".as_ptr()) as *mut u8);
    }
    if (((*(frame_info)).sub_type) == ((((14 as i32)) as u32))) {
        return ((b"Not support sub frame\0".as_ptr()) as *mut u8);
    }
    if (((*(frame_info)).action_type) == ((((1 as i32)) as u32))) {
        return ((b"P2P action presence request\0".as_ptr()) as *mut u8);
    }
    if (((*(frame_info)).action_type) == ((((2 as i32)) as u32))) {
        return ((b"P2P action presence response\0".as_ptr()) as *mut u8);
    }
    match (((*(frame_info)).public_action_type) as i128) {
        0 => '__kf_sw_1: {
            return ((b"GO negotiation request frame\0".as_ptr()) as *mut u8);
        },
        1 => '__kf_sw_1: {
            return ((b"GO negotiation response frame\0".as_ptr()) as *mut u8);
        },
        2 => '__kf_sw_1: {
            return ((b"GO negotiation confirm frame\0".as_ptr()) as *mut u8);
        },
        3 => '__kf_sw_1: {
            return ((b"P2P invitation request\0".as_ptr()) as *mut u8);
        },
        4 => '__kf_sw_1: {
            return ((b"P2P invitation response\0".as_ptr()) as *mut u8);
        },
        5 => '__kf_sw_1: {
            return ((b"Device discoverability request\0".as_ptr()) as *mut u8);
        },
        6 => '__kf_sw_1: {
            return ((b"Device discoverability response\0".as_ptr()) as *mut u8);
        },
        7 => '__kf_sw_1: {
            return ((b"Provision discovery request\0".as_ptr()) as *mut u8);
        },
        8 => '__kf_sw_1: {
            return ((b"Provision discovery response\0".as_ptr()) as *mut u8);
        },
        10 => '__kf_sw_1: {
            return ((b"GAS init request\0".as_ptr()) as *mut u8);
        },
        11 => '__kf_sw_1: {
            return ((b"GAS init response\0".as_ptr()) as *mut u8);
        },
        12 => '__kf_sw_1: {
            return ((b"GAS come back request\0".as_ptr()) as *mut u8);
        },
        13 => '__kf_sw_1: {
            return ((b"GAS come back response\0".as_ptr()) as *mut u8);
        },
        14 => '__kf_sw_1: {
            return ((b"BTM request\0".as_ptr()) as *mut u8);
        },
        15 => '__kf_sw_1: {
            return ((b"BEACON request\0".as_ptr()) as *mut u8);
        },
        16 => '__kf_sw_1: {
            return ((b"NEIGHBOR response\0".as_ptr()) as *mut u8);
        },
        _ => '__kf_sw_1: {
            return ((b"Other frame\0".as_ptr()) as *mut u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)
}

// source line 810
unsafe extern "C" fn p2p_init_frame_info(mut frame_info: *mut p2p_frame_info) {
    (*(frame_info)).r#type = (((1 as i32)) as u32);
    (*(frame_info)).sub_type = (((14 as i32)) as u32);
    (*(frame_info)).public_action_type = (((17 as i32)) as u32);
    (*(frame_info)).action_type = (((3 as i32)) as u32);
}

// source line 829
#[unsafe(no_mangle)]
pub unsafe extern "C" fn p2p_get_frame_info(mut data_buf: *mut u8, mut length: u32, mut frame_info: *mut p2p_frame_info) -> u32 {
    let mut r#type: u8 = 0 as u8;
    let mut sub_type: u8 = 0 as u8;
    let mut action_type: u8 = 0 as u8;
    let mut buf: *mut u8 = data_buf;
    p2p_init_frame_info(frame_info);
    if ((length) < ((((25 as i32)) as u32))) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid p2p mgmt hdr len\0".as_ptr()) as *const u8), ((b"p2p_get_frame_info\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    r#type = (((((((((*(buf).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((15 as i32)))) >> (((2 as i32)) as u32))) as u8);
    sub_type = (((((((((*(buf).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((240 as i32)))) >> (((4 as i32)) as u32))) as u8);
    if ((((r#type) as i32)) != ((0 as i32))) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: just support mgmt frame\0".as_ptr()) as *const u8), ((b"p2p_get_frame_info\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(frame_info)).r#type = ((r#type) as u32);
    (*(frame_info)).sub_type = ((sub_type) as u32);
    if ((((sub_type) as i32)) != ((13 as i32))) {
        return (0 as u32);
    }
    { let __old = buf; let __nv = __old.wrapping_offset(((24 as i32)) as isize); buf = __nv; __nv };
    if ((length) > ((((30 as i32)) as u32))) {
        match (((((*(buf).wrapping_offset(((0 as i32)) as isize))) as i32)) as i128) {
            4 => '__kf_sw_1: {
                if (((((((*(buf).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((9 as i32)))) && ((!((qdf_mem_cmp(((((((buf).wrapping_offset(((2 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), ((b"Po\xef\xbf\xbd\t\0".as_ptr()) as *const core::ffi::c_void), (((4 as i32)) as u64))) != 0)))) {
                    buf = (data_buf).wrapping_offset(((30 as i32)) as isize);
                    action_type = (*(buf).wrapping_offset(((0 as i32)) as isize));
                    if ((((action_type) as i32)) > ((8 as i32))) {
                        (*(frame_info)).public_action_type = (((17 as i32)) as u32);
                    } else {
                        (*(frame_info)).public_action_type = ((action_type) as u32);
                    }
                }
                break '__kf_sw_1;
            },
            10 => '__kf_sw_1: {
                if (((((*(buf).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((7 as i32))) {
                    action_type = (*(buf).wrapping_offset(((0 as i32)) as isize));
                    (*(frame_info)).public_action_type = (((14 as i32)) as u32);
                }
                break '__kf_sw_1;
            },
            5 => '__kf_sw_1: {
                if (((((*(buf).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((0 as i32))) {
                    action_type = (*(buf).wrapping_offset(((0 as i32)) as isize));
                    (*(frame_info)).public_action_type = (((15 as i32)) as u32);
                } else {
                    if (((((*(buf).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((5 as i32))) {
                        action_type = (*(buf).wrapping_offset(((0 as i32)) as isize));
                        (*(frame_info)).public_action_type = (((16 as i32)) as u32);
                    }
                }
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                break '__kf_sw_1;
            },
        }
    } else {
        if ((((((length) > ((((29 as i32)) as u32)))) && ((((((*(buf).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((127 as i32)))))) && ((!((qdf_mem_cmp(((((((buf).wrapping_offset(((1 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), ((b"Po\xef\xbf\xbd\t\0".as_ptr()) as *const core::ffi::c_void), (((4 as i32)) as u64))) != 0)))) {
            buf = (data_buf).wrapping_offset(((29 as i32)) as isize);
            action_type = (*(buf).wrapping_offset(((0 as i32)) as isize));
            if ((((action_type) as i32)) == ((1 as i32))) {
                (*(frame_info)).action_type = (((1 as i32)) as u32);
            }
            if ((((action_type) as i32)) == ((2 as i32))) {
                (*(frame_info)).action_type = (((2 as i32)) as u32);
            }
        } else {
            __qdf_trace_noop((((78 as i32)) as u32), ((b"this is not vendor specific p2p action frame\0".as_ptr()) as *const u8));
            return (0 as u32);
        }
    }
    __qdf_trace_noop((((78 as i32)) as u32), ((b"%s\0".as_ptr()) as *const u8), p2p_get_frame_type_str(frame_info));
    return (0 as u32);
}

// source line 917
#[unsafe(no_mangle)]
pub unsafe extern "C" fn p2p_is_action_frame_of_p2p_type(mut data_buf: *mut u8, mut length: u32) -> bool {
    let mut frame_info: p2p_frame_info = { let mut __init: p2p_frame_info = core::mem::zeroed();
__init.r#type = (0 as u32);
__init };
    let mut status: u32 = p2p_get_frame_info(data_buf, length, (((&raw mut (frame_info))) as *mut p2p_frame_info));
    if (((0 as u32)) != (status)) {
        return ((0 as i32)) != 0;
    }
    if (((((frame_info).public_action_type) != ((((17 as i32)) as u32)))) || ((((frame_info).action_type) != ((((3 as i32)) as u32))))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 945
unsafe extern "C" fn p2p_tx_update_connection_status(mut p2p_soc_obj: *mut p2p_soc_priv_obj, mut tx_frame_info: *mut p2p_frame_info, mut mac_to: *mut u8) -> u32 {
    if (((((!(!(p2p_soc_obj).is_null()))) || ((!(!(tx_frame_info).is_null()))))) || ((!(!(mac_to).is_null())))) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid p2p_soc_obj:%pK or tx_frame_info:%pK or mac_to:%pK\0".as_ptr()) as *const u8), ((b"p2p_tx_update_connection_status\0".as_ptr()) as *const u8), p2p_soc_obj, tx_frame_info, mac_to);
        return (((4 as i32)) as u32);
    }
    if (((*(tx_frame_info)).public_action_type) != ((((17 as i32)) as u32))) {
        __qdf_trace_noop((((78 as i32)) as u32), ((b"%s ---> OTA to %pM\0".as_ptr()) as *const u8), p2p_get_frame_type_str(tx_frame_info), mac_to);
    }
    if (((((((((*(tx_frame_info)).public_action_type) == ((((7 as i32)) as u32)))) || ((((*(tx_frame_info)).public_action_type) == ((((3 as i32)) as u32)))))) || ((((*(tx_frame_info)).public_action_type) == ((0 as u32)))))) || ((((*(tx_frame_info)).public_action_type) == ((((1 as i32)) as u32))))) {
        p2p_status_update(p2p_soc_obj, (((1 as i32)) as u32));
        __qdf_trace_noop((((78 as i32)) as u32), ((b"[P2P State]Inactive state to GO negotiation progress state\0".as_ptr()) as *const u8));
    } else {
        if (((((*(tx_frame_info)).public_action_type) == ((((2 as i32)) as u32)))) || ((((*(tx_frame_info)).public_action_type) == ((((4 as i32)) as u32))))) {
            p2p_status_update(p2p_soc_obj, (((2 as i32)) as u32));
            __qdf_trace_noop((((78 as i32)) as u32), ((b"[P2P State]GO nego progress to GO nego completed state\0".as_ptr()) as *const u8));
        }
    }
    return (0 as u32);
}

// source line 994
unsafe extern "C" fn p2p_rx_update_connection_status(mut p2p_soc_obj: *mut p2p_soc_priv_obj, mut rx_frame_info: *mut p2p_frame_info, mut mac_from: *mut u8) -> u32 {
    if (((((!(!(p2p_soc_obj).is_null()))) || ((!(!(rx_frame_info).is_null()))))) || ((!(!(mac_from).is_null())))) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid p2p_soc_obj:%pK or rx_frame_info:%pK, mac_from:%pK\0".as_ptr()) as *const u8), ((b"p2p_rx_update_connection_status\0".as_ptr()) as *const u8), p2p_soc_obj, rx_frame_info, mac_from);
        return (((4 as i32)) as u32);
    }
    if (((*(rx_frame_info)).public_action_type) != ((((17 as i32)) as u32))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((78 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: %s <--- OTA from %pM\0".as_ptr()) as *const u8), ((b"p2p_rx_update_connection_status\0".as_ptr()) as *const u8), p2p_get_frame_type_str(rx_frame_info), mac_from);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
    }
    if (((((((*(rx_frame_info)).public_action_type) == ((((7 as i32)) as u32)))) || ((((*(rx_frame_info)).public_action_type) == ((0 as u32)))))) || ((((*(rx_frame_info)).public_action_type) == ((((1 as i32)) as u32))))) {
        p2p_status_update(p2p_soc_obj, (((1 as i32)) as u32));
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((78 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: [P2P State]Inactive state to GO negotiation progress state\0".as_ptr()) as *const u8), ((b"p2p_rx_update_connection_status\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
    } else {
        if (((((((*(rx_frame_info)).public_action_type) == ((((2 as i32)) as u32)))) || ((((*(rx_frame_info)).public_action_type) == ((((4 as i32)) as u32)))))) && ((((*(p2p_soc_obj)).connection_status) == ((((1 as i32)) as u32))))) {
            p2p_status_update(p2p_soc_obj, (((2 as i32)) as u32));
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((78 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: [P2P State]GO negotiation progress to GO negotiation completed state\0".as_ptr()) as *const u8), ((b"p2p_rx_update_connection_status\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        } else {
            if (((((*(rx_frame_info)).public_action_type) == ((((3 as i32)) as u32)))) && ((((*(p2p_soc_obj)).connection_status) == ((0 as u32))))) {
                p2p_status_update(p2p_soc_obj, (((2 as i32)) as u32));
                { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((78 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: [P2P State]Inactive state to GO negotiation completed state Autonomous GO formation\0".as_ptr()) as *const u8), ((b"p2p_rx_update_connection_status\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            }
        }
    }
    return (0 as u32);
}

// source line 1064
unsafe extern "C" fn p2p_packet_alloc(mut size: u16, mut data: *mut *mut core::ffi::c_void, mut ppPacket: *mut *mut sk_buff) -> u32 {
    let mut status: u32 = (((16 as i32)) as u32);
    let mut nbuf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    nbuf = qdf_nbuf_alloc_fl((core::ptr::null_mut::<core::ffi::c_void>() as *mut __qdf_device), (({ let mut __y: i32 = (4 as i32);
(({ let __a: i32 = ((((((size) as i32)).wrapping_add((64 as i32)))).wrapping_add(((__y).wrapping_sub((1 as i32))))); let __b: i32 = __y; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(__y)) }) as u64), (64 as i32), (((4u64)) as i32), (0 as i32), ((b"p2p_packet_alloc\0".as_ptr()) as *const u8), (((1073 as i32)) as u32));
    if !(nbuf).is_null() {
        qdf_nbuf_put_tail(nbuf, ((size) as u64));
        qdf_nbuf_set_protocol(nbuf, (((22 as i32)) as u16));
        (*(ppPacket)) = nbuf;
        (*(data)) = ((qdf_nbuf_data(nbuf)) as *mut core::ffi::c_void);
        qdf_mem_zero((*(data)), ((size) as u32));
        status = (0 as u32);
    }
    return status;
}

// source line 1096
unsafe extern "C" fn p2p_send_tx_conf(mut tx_ctx: *mut tx_action_context, mut status: bool) -> u32 {
    let mut tx_cnf: p2p_tx_cnf = core::mem::zeroed::<p2p_tx_cnf>();
    let mut p2p_soc_obj: *mut p2p_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_soc_priv_obj);
    let mut start_param: *mut p2p_start_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_start_param);
    p2p_soc_obj = (*(tx_ctx)).p2p_soc_obj;
    if (((!(!(p2p_soc_obj).is_null()))) || ((!(!((*(p2p_soc_obj)).start_param).is_null())))) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid p2p soc object or start parameters\0".as_ptr()) as *const u8), ((b"p2p_send_tx_conf\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    start_param = (*(p2p_soc_obj)).start_param;
    if (!(((*(start_param)).tx_cnf_cb).is_some())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: no tx confirm callback\0".as_ptr()) as *const u8), ((b"p2p_send_tx_conf\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (*(tx_ctx)).no_ack {
        (tx_cnf).action_cookie = (0 as u64);
    } else {
        (tx_cnf).action_cookie = (((*(tx_ctx)).id) as u64);
    }
    (tx_cnf).vdev_id = (((*(tx_ctx)).vdev_id) as u32);
    (tx_cnf).buf = (*(tx_ctx)).buf;
    (tx_cnf).buf_len = (((*(tx_ctx)).buf_len) as u32);
    (tx_cnf).status = (((if (((status) as i32)) != 0 { (0 as i32) } else { (1 as i32) })) as u32);
    __qdf_trace_noop((((78 as i32)) as u32), ((b"soc:%pK, vdev_id:%d, action_cookie:%llx, len:%d, status:%d, buf:%pK\0".as_ptr()) as *const u8), (*(p2p_soc_obj)).soc, (tx_cnf).vdev_id, (tx_cnf).action_cookie, (tx_cnf).buf_len, (tx_cnf).status, (tx_cnf).buf);
    p2p_rand_mac_tx_done((*(p2p_soc_obj)).soc, tx_ctx);
    (((*(start_param)).tx_cnf_cb).unwrap_unchecked())((*(start_param)).tx_cnf_cb_data, (((&raw mut (tx_cnf))) as *mut p2p_tx_cnf));
    return (0 as u32);
}

// source line 1148
unsafe extern "C" fn p2p_get_hw_retry_count(mut psoc: *mut wlan_objmgr_psoc, mut tx_ctx: *mut tx_action_context) -> u8 {
    if ((((*(tx_ctx)).frame_info).r#type) != ((0 as u32))) {
        return (0 as u8);
    }
    if ((((*(tx_ctx)).frame_info).sub_type) != ((((13 as i32)) as u32))) {
        return (0 as u8);
    }
    match ((((*(tx_ctx)).frame_info).public_action_type) as i128) {
        0 => '__kf_sw_1: {
            return wlan_mlme_get_mgmt_hw_tx_retry_count(psoc, (0 as u32));
        },
        3 => '__kf_sw_1: {
            return wlan_mlme_get_mgmt_hw_tx_retry_count(psoc, (((1 as i32)) as u32));
        },
        7 => '__kf_sw_1: {
            return wlan_mlme_get_mgmt_hw_tx_retry_count(psoc, (((2 as i32)) as u32));
        },
        _ => '__kf_sw_1: {
            return (0 as u8);
        },
    }
    0 as u8
}

// source line 1189
unsafe extern "C" fn p2p_mgmt_set_hw_retry_count(mut psoc: *mut wlan_objmgr_psoc, mut tx_ctx: *mut tx_action_context, mut mgmt_param: *mut wmi_mgmt_params) {
    let mut retry_count: u8 = p2p_get_hw_retry_count(psoc, tx_ctx);
    tx_send_params::__bf_set_retry_limit((((&raw mut (*(mgmt_param)).tx_param)) as *mut tx_send_params), ((((((retry_count) as i32)) & ((15 as i32)))) as u32));
    tx_send_params::__bf_set_retry_limit_ext((((&raw mut (*(mgmt_param)).tx_param)) as *mut tx_send_params), ((((((((retry_count) as i32)) >> (((4 as i32)) as u32))) & ((7 as i32)))) as u32));
    if (((((tx_send_params::__bf_get_retry_limit((((&raw mut (*(mgmt_param)).tx_param)) as *const tx_send_params))) as i32)) != 0) || ((((tx_send_params::__bf_get_retry_limit_ext((((&raw mut (*(mgmt_param)).tx_param)) as *const tx_send_params))) as i32)) != 0)) {
        (*(mgmt_param)).tx_params_valid = ((1 as i32)) != 0;
    }
}

// source line 1214
unsafe extern "C" fn p2p_mgmt_tx(mut tx_ctx: *mut tx_action_context, mut buf_len: u32, mut packet: *mut sk_buff, mut frame: *mut u8) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut tx_comp_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut sk_buff, bool) -> u32> = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut sk_buff, bool) -> u32>::None);
    let mut tx_ota_comp_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut sk_buff, u32, *mut core::ffi::c_void) -> u32> = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut sk_buff, u32, *mut core::ffi::c_void) -> u32>::None);
    let mut wh: *mut wlan_frame_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_frame_hdr);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut mgmt_param: wmi_mgmt_params = { let mut __init: wmi_mgmt_params = core::mem::zeroed();
__init.tx_frame = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init };
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut mac_addr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut pdev_id: u8 = 0 as u8;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut opmode: u32 = 0 as u32;
    let mut mlo_link_agnostic: bool = false;
    psoc = (*((*(tx_ctx)).p2p_soc_obj)).soc;
    (mgmt_param).tx_frame = ((packet) as *mut core::ffi::c_void);
    (mgmt_param).frm_len = ((buf_len) as u16);
    (mgmt_param).vdev_id = (((*(tx_ctx)).vdev_id) as u8);
    (mgmt_param).pdata = ((frame) as *mut core::ffi::c_void);
    (mgmt_param).chanfreq = (((*(tx_ctx)).chan_freq) as u16);
    (mgmt_param).qdf_ctx = ((wlan_psoc_get_qdf_dev(psoc)) as *mut core::ffi::c_void);
    if (!(!((mgmt_param).qdf_ctx).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: qdf ctx is null\0".as_ptr()) as *const u8), ((b"p2p_mgmt_tx\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    p2p_mgmt_set_hw_retry_count(psoc, tx_ctx, (((&raw mut (mgmt_param))) as *mut wmi_mgmt_params));
    wh = ((frame) as *mut wlan_frame_hdr);
    mac_addr = (((((&raw mut (*(wh)).i_addr1)) as *mut u8)) as *mut core::ffi::c_void);
    pdev_id = ((wlan_get_pdev_id_from_vdev_id(psoc, (((*(tx_ctx)).vdev_id) as u8), (((15 as i32)) as u32))) as u8);
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (((*(tx_ctx)).vdev_id) as u8), (((15 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV null\0".as_ptr()) as *const u8), ((b"p2p_mgmt_tx\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    mlo_link_agnostic = wlan_get_mlo_link_agnostic_flag(vdev, ((mac_addr) as *mut u8));
    peer = wlan_objmgr_get_peer(psoc, pdev_id, ((mac_addr) as *const u8), (((15 as i32)) as u32));
    if (!(!(peer).is_null())) {
        mac_addr = (((((&raw mut (*(wh)).i_addr2)) as *mut u8)) as *mut core::ffi::c_void);
        peer = wlan_objmgr_get_peer(psoc, pdev_id, ((mac_addr) as *const u8), (((15 as i32)) as u32));
    }
    if (!(!(peer).is_null())) {
        opmode = wlan_vdev_mlme_get_opmode(vdev);
        if ((((opmode) == ((((16 as i32)) as u32)))) || (((((*(tx_ctx)).rand_mac_tx) as i32)) != 0)) {
            mac_addr = ((wlan_vdev_mlme_get_mldaddr(vdev)) as *mut core::ffi::c_void);
            if qdf_is_macaddr_zero(((((mac_addr) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
                mac_addr = ((wlan_vdev_mlme_get_macaddr(vdev)) as *mut core::ffi::c_void);
            }
            peer = wlan_objmgr_get_peer(psoc, pdev_id, ((mac_addr) as *const u8), (((15 as i32)) as u32));
        }
    }
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: no valid peer\0".as_ptr()) as *const u8), ((b"p2p_mgmt_tx\0".as_ptr()) as *const u8));
        wlan_objmgr_vdev_release_ref(vdev, (((15 as i32)) as u32));
        return (((4 as i32)) as u32);
    }
    if (*(tx_ctx)).no_ack {
        tx_comp_cb = Some(tgt_p2p_mgmt_download_comp_cb);
        tx_ota_comp_cb = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut sk_buff, u32, *mut core::ffi::c_void) -> u32>::None);
    } else {
        tx_comp_cb = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut sk_buff, bool) -> u32>::None);
        tx_ota_comp_cb = Some(tgt_p2p_mgmt_ota_comp_cb);
    }
    __qdf_trace_noop((((78 as i32)) as u32), ((b"length:%d, chanfreq:%d retry count:%d(%d, %d)\0".as_ptr()) as *const u8), (((mgmt_param).frm_len) as i32), (((mgmt_param).chanfreq) as i32), ((((((tx_send_params::__bf_get_retry_limit_ext((((&raw mut (mgmt_param).tx_param)) as *const tx_send_params))) as i32)) << (((4 as i32)) as u32))) | (((tx_send_params::__bf_get_retry_limit((((&raw mut (mgmt_param).tx_param)) as *const tx_send_params))) as i32))), ((tx_send_params::__bf_get_retry_limit((((&raw mut (mgmt_param).tx_param)) as *const tx_send_params))) as i32), ((tx_send_params::__bf_get_retry_limit_ext((((&raw mut (mgmt_param).tx_param)) as *const tx_send_params))) as i32));
    (*(tx_ctx)).nbuf = packet;
    if (((((((((mlo_is_mld_sta(vdev)) as i32)) != 0) && (((((*(tx_ctx)).frame_info).r#type) == ((0 as u32)))))) && (((((*(tx_ctx)).frame_info).sub_type) == ((((13 as i32)) as u32)))))) && ((((mlo_link_agnostic) as i32)) != 0)) {
        (mgmt_param).mlo_link_agnostic = (((1 as i32)) as u8);
    }
    status = wlan_mgmt_txrx_mgmt_frame_tx(peer, (((*(tx_ctx)).p2p_soc_obj) as *mut core::ffi::c_void), packet, tx_comp_cb, tx_ota_comp_cb, (((5 as i32)) as u32), (((((&raw mut (mgmt_param))) as *mut wmi_mgmt_params)) as *mut core::ffi::c_void));
    wlan_objmgr_peer_release_ref(peer, (((15 as i32)) as u32));
    wlan_objmgr_vdev_release_ref(vdev, (((15 as i32)) as u32));
    return status;
}

// source line 1327
unsafe extern "C" fn p2p_roc_req_for_tx_action(mut tx_ctx: *mut tx_action_context) -> u32 {
    let mut p2p_soc_obj: *mut p2p_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_soc_priv_obj);
    let mut roc_ctx: *mut p2p_roc_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_roc_context);
    let mut status: u32 = 0 as u32;
    roc_ctx = ((__qdf_mem_malloc((224u64), ((b"p2p_roc_req_for_tx_action\0".as_ptr()) as *const u8), (((1334 as i32)) as u32))) as *mut p2p_roc_context);
    if (!(!(roc_ctx).is_null())) {
        return (((2 as i32)) as u32);
    }
    p2p_soc_obj = (*(tx_ctx)).p2p_soc_obj;
    (*(roc_ctx)).p2p_soc_obj = p2p_soc_obj;
    (*(roc_ctx)).vdev_id = (((*(tx_ctx)).vdev_id) as u32);
    (*(roc_ctx)).chan_freq = (*(tx_ctx)).chan_freq;
    (*(roc_ctx)).duration = (*(tx_ctx)).duration;
    (*(roc_ctx)).roc_state = (0 as u32);
    (*(roc_ctx)).roc_type = (((1 as i32)) as u32);
    (*(roc_ctx)).tx_ctx = ((tx_ctx) as *mut core::ffi::c_void);
    (*(roc_ctx)).id = (*(tx_ctx)).id;
    (*(tx_ctx)).roc_cookie = ((roc_ctx) as u64);
    __qdf_trace_noop((((78 as i32)) as u32), ((b"create roc request for off channel tx, tx ctx:%pK, roc ctx:%pK\0".as_ptr()) as *const u8), tx_ctx, roc_ctx);
    status = p2p_process_roc_req(roc_ctx);
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: request roc for tx action frrame fail\0".as_ptr()) as *const u8), ((b"p2p_roc_req_for_tx_action\0".as_ptr()) as *const u8));
        return status;
    }
    status = qdf_list_insert_back((((&raw mut (*(p2p_soc_obj)).tx_q_roc)) as *mut qdf_list_s), (((&raw mut (*(tx_ctx)).node)) as *mut list_head));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to insert off chan tx context to wait roc req queue\0".as_ptr()) as *const u8), ((b"p2p_roc_req_for_tx_action\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 1377
unsafe extern "C" fn p2p_find_tx_ctx(mut p2p_soc_obj: *mut p2p_soc_priv_obj, mut cookie: u64, mut is_roc_q: *mut bool, mut is_ack_q: *mut bool) -> *mut tx_action_context {
    let mut cur_tx_ctx: *mut tx_action_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tx_action_context);
    let mut p_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut status: u32 = 0 as u32;
    (*(is_roc_q)) = ((0 as i32)) != 0;
    (*(is_ack_q)) = ((0 as i32)) != 0;
    __qdf_trace_noop((((78 as i32)) as u32), ((b"Start to find tx ctx, p2p soc_obj:%pK, cookie:%llx\0".as_ptr()) as *const u8), p2p_soc_obj, cookie);
    status = qdf_list_peek_front((((&raw mut (*(p2p_soc_obj)).tx_q_roc)) as *mut qdf_list_s), (((&raw mut (p_node))) as *mut *mut list_head));
    '__kf_loop_1: while (((0 as u32)) == (status)) {
        cur_tx_ctx = { {
}
(((((((p_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut tx_action_context) };
        if ((((cur_tx_ctx) as u64)) == (cookie)) {
            (*(is_roc_q)) = ((1 as i32)) != 0;
            __qdf_trace_noop((((78 as i32)) as u32), ((b"find tx ctx, cookie:%llx\0".as_ptr()) as *const u8), cookie);
            return cur_tx_ctx;
        }
        status = qdf_list_peek_next((((&raw mut (*(p2p_soc_obj)).tx_q_roc)) as *mut qdf_list_s), p_node, (((&raw mut (p_node))) as *mut *mut list_head));
    }
    status = qdf_list_peek_front((((&raw mut (*(p2p_soc_obj)).tx_q_ack)) as *mut qdf_list_s), (((&raw mut (p_node))) as *mut *mut list_head));
    '__kf_loop_2: while (((0 as u32)) == (status)) {
        cur_tx_ctx = { {
}
(((((((p_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut tx_action_context) };
        if ((((cur_tx_ctx) as u64)) == (cookie)) {
            (*(is_ack_q)) = ((1 as i32)) != 0;
            __qdf_trace_noop((((78 as i32)) as u32), ((b"find tx ctx, cookie:%llx\0".as_ptr()) as *const u8), cookie);
            return cur_tx_ctx;
        }
        status = qdf_list_peek_next((((&raw mut (*(p2p_soc_obj)).tx_q_ack)) as *mut qdf_list_s), p_node, (((&raw mut (p_node))) as *mut *mut list_head));
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut tx_action_context);
}

// source line 1428
unsafe extern "C" fn p2p_find_tx_ctx_by_roc(mut p2p_soc_obj: *mut p2p_soc_priv_obj, mut cookie: u64) -> *mut tx_action_context {
    let mut cur_tx_ctx: *mut tx_action_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tx_action_context);
    let mut p_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut status: u32 = 0 as u32;
    __qdf_trace_noop((((78 as i32)) as u32), ((b"Start to find tx ctx, p2p soc_obj:%pK, cookie:%llx\0".as_ptr()) as *const u8), p2p_soc_obj, cookie);
    status = qdf_list_peek_front((((&raw mut (*(p2p_soc_obj)).tx_q_roc)) as *mut qdf_list_s), (((&raw mut (p_node))) as *mut *mut list_head));
    '__kf_loop_1: while (((0 as u32)) == (status)) {
        cur_tx_ctx = { {
}
(((((((p_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut tx_action_context) };
        if (((*(cur_tx_ctx)).roc_cookie) == (cookie)) {
            __qdf_trace_noop((((78 as i32)) as u32), ((b"find tx ctx, cookie:%llx\0".as_ptr()) as *const u8), cookie);
            return cur_tx_ctx;
        }
        status = qdf_list_peek_next((((&raw mut (*(p2p_soc_obj)).tx_q_roc)) as *mut qdf_list_s), p_node, (((&raw mut (p_node))) as *mut *mut list_head));
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut tx_action_context);
}

// source line 1461
unsafe extern "C" fn p2p_move_tx_context_to_ack_queue(mut tx_ctx: *mut tx_action_context) -> u32 {
    let mut is_roc_q: bool = ((0 as i32)) != 0;
    let mut is_ack_q: bool = ((0 as i32)) != 0;
    let mut p2p_soc_obj: *mut p2p_soc_priv_obj = (*(tx_ctx)).p2p_soc_obj;
    let mut cur_tx_ctx: *mut tx_action_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tx_action_context);
    let mut status: u32 = 0 as u32;
    cur_tx_ctx = p2p_find_tx_ctx(p2p_soc_obj, ((tx_ctx) as u64), (((&raw mut (is_roc_q))) as *mut bool), (((&raw mut (is_ack_q))) as *mut bool));
    if !(cur_tx_ctx).is_null() {
        if is_roc_q {
            __qdf_trace_noop((((78 as i32)) as u32), ((b"find in wait for roc queue\0".as_ptr()) as *const u8));
            status = qdf_list_remove_node((((&raw mut (*(p2p_soc_obj)).tx_q_roc)) as *mut qdf_list_s), ((tx_ctx) as *mut list_head));
            if ((status) != ((0 as u32))) {
                qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to remove off chan tx context from wait roc req queue\0".as_ptr()) as *const u8), ((b"p2p_move_tx_context_to_ack_queue\0".as_ptr()) as *const u8));
            }
        }
        if is_ack_q {
            __qdf_trace_noop((((78 as i32)) as u32), ((b"Already in waiting for ack queue\0".as_ptr()) as *const u8));
            return (0 as u32);
        }
    }
    status = qdf_list_insert_back((((&raw mut (*(p2p_soc_obj)).tx_q_ack)) as *mut qdf_list_s), (((&raw mut (*(tx_ctx)).node)) as *mut list_head));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to insert off chan tx context to wait ack req queue\0".as_ptr()) as *const u8), ((b"p2p_move_tx_context_to_ack_queue\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 1506
unsafe extern "C" fn p2p_extend_roc_timer(mut p2p_soc_obj: *mut p2p_soc_priv_obj, mut frame_info: *mut p2p_frame_info) -> u32 {
    let mut curr_roc_ctx: *mut p2p_roc_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_roc_context);
    let mut extend_time: u32 = 0 as u32;
    curr_roc_ctx = p2p_find_current_roc_ctx(p2p_soc_obj);
    if (!(!(curr_roc_ctx).is_null())) {
        __qdf_trace_noop((((78 as i32)) as u32), ((b"no running roc request currently\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    if (!(!(frame_info).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid frame information\0".as_ptr()) as *const u8), ((b"p2p_extend_roc_timer\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    match (((*(frame_info)).public_action_type) as i128) {
        0 | 1 => '__kf_sw_1: {
            extend_time = (((400 as i32)) as u32);
            break '__kf_sw_1;
        },
        3 | 5 => '__kf_sw_1: {
            extend_time = (((200 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            extend_time = (0 as u32);
            break '__kf_sw_1;
        },
    }
    if (extend_time) != 0 {
        __qdf_trace_noop((((78 as i32)) as u32), ((b"extend roc timer, duration:%d\0".as_ptr()) as *const u8), extend_time);
        (*(curr_roc_ctx)).duration = extend_time;
        return p2p_restart_roc_timer(curr_roc_ctx);
    }
    return (0 as u32);
}

// source line 1555
unsafe extern "C" fn p2p_adjust_tx_wait(mut tx_ctx: *mut tx_action_context) {
    let mut frame_info: *mut p2p_frame_info = (((&raw mut (*(tx_ctx)).frame_info)) as *mut p2p_frame_info);
    match (((*(frame_info)).public_action_type) as i128) {
        1 | 8 => '__kf_sw_1: {
            { let __lp = ((&raw mut (*(tx_ctx)).duration)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((500 as i32)) as u32)); *__lp = __nv; __nv };
            break '__kf_sw_1;
        },
        2 | 4 => '__kf_sw_1: {
            { let __lp = ((&raw mut (*(tx_ctx)).duration)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((300 as i32)) as u32)); *__lp = __nv; __nv };
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
}

// source line 1583
unsafe extern "C" fn p2p_remove_tx_context(mut tx_ctx: *mut tx_action_context) -> u32 {
    let mut is_roc_q: bool = false;
    let mut is_ack_q: bool = false;
    let mut cur_tx_ctx: *mut tx_action_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tx_action_context);
    let mut cookie: u64 = 0 as u64;
    let mut p2p_soc_obj: *mut p2p_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_soc_priv_obj);
    let mut status: u32 = 0 as u32;
    '__lbl_end: {
        is_roc_q = ((0 as i32)) != 0;
        is_ack_q = ((0 as i32)) != 0;
        cookie = ((tx_ctx) as u64);
        p2p_soc_obj = (*(tx_ctx)).p2p_soc_obj;
        status = (((16 as i32)) as u32);
        __qdf_trace_noop((((78 as i32)) as u32), ((b"tx context:%pK\0".as_ptr()) as *const u8), tx_ctx);
        cur_tx_ctx = p2p_find_tx_ctx(p2p_soc_obj, cookie, (((&raw mut (is_roc_q))) as *mut bool), (((&raw mut (is_ack_q))) as *mut bool));
        if (!(!(cur_tx_ctx).is_null())) {
            __qdf_trace_noop((((78 as i32)) as u32), ((b"Do not find tx context from queue\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        if is_roc_q {
            status = qdf_list_remove_node((((&raw mut (*(p2p_soc_obj)).tx_q_roc)) as *mut qdf_list_s), ((cur_tx_ctx) as *mut list_head));
            if ((status) != ((0 as u32))) {
                qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to  tx context from wait roc req queue\0".as_ptr()) as *const u8), ((b"p2p_remove_tx_context\0".as_ptr()) as *const u8));
            }
        }
        if is_ack_q {
            status = qdf_list_remove_node((((&raw mut (*(p2p_soc_obj)).tx_q_ack)) as *mut qdf_list_s), ((cur_tx_ctx) as *mut list_head));
            if ((status) != ((0 as u32))) {
                qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to  tx context from wait ack req queue\0".as_ptr()) as *const u8), ((b"p2p_remove_tx_context\0".as_ptr()) as *const u8));
            }
        }
    } // label: end
    if (!(((*(tx_ctx)).roc_cookie) != 0)) {
        qdf_idr_remove((((&raw mut (*(p2p_soc_obj)).p2p_idr)) as *mut __qdf_idr_s), (*(tx_ctx)).id);
    }
    __qdf_mem_free((((*(tx_ctx)).buf) as *mut core::ffi::c_void));
    __qdf_mem_free(((tx_ctx) as *mut core::ffi::c_void));
    return status;
    0 as u32
}

// source line 1637
unsafe extern "C" fn p2p_tx_timeout(mut pdata: *mut core::ffi::c_void) {
    let mut status: u32 = 0 as u32;
    let mut ret: u32 = 0 as u32;
    let mut p_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut tx_ctx: *mut tx_action_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tx_action_context);
    let mut p2p_soc_obj: *mut p2p_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_soc_priv_obj);
    qdf_trace_msg((((78 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: pdata:%pK\0".as_ptr()) as *const u8), ((b"p2p_tx_timeout\0".as_ptr()) as *const u8), pdata);
    p2p_soc_obj = ((pdata) as *mut p2p_soc_priv_obj);
    if (!(!(p2p_soc_obj).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null p2p soc obj\0".as_ptr()) as *const u8), ((b"p2p_tx_timeout\0".as_ptr()) as *const u8));
        return;
    }
    status = qdf_list_peek_front((((&raw mut (*(p2p_soc_obj)).tx_q_ack)) as *mut qdf_list_s), (((&raw mut (p_node))) as *mut *mut list_head));
    '__kf_loop_1: while (((0 as u32)) == (status)) {
        tx_ctx = { {
}
(((((((p_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut tx_action_context) };
        status = qdf_list_peek_next((((&raw mut (*(p2p_soc_obj)).tx_q_ack)) as *mut qdf_list_s), p_node, (((&raw mut (p_node))) as *mut *mut list_head));
        if (((((19 as i32)) as u32)) == (qdf_mc_timer_get_current_state((((&raw mut (*(tx_ctx)).tx_timer)) as *mut qdf_mc_timer_s)))) {
            ret = qdf_list_remove_node((((&raw mut (*(p2p_soc_obj)).tx_q_ack)) as *mut qdf_list_s), (((&raw mut (*(tx_ctx)).node)) as *mut list_head));
            if ((ret) == ((0 as u32))) {
                qdf_mc_timer_destroy((((&raw mut (*(tx_ctx)).tx_timer)) as *mut qdf_mc_timer_s));
                p2p_send_tx_conf(tx_ctx, ((0 as i32)) != 0);
                __qdf_mem_free((((*(tx_ctx)).buf) as *mut core::ffi::c_void));
                __qdf_mem_free(((tx_ctx) as *mut core::ffi::c_void));
            } else {
                qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: remove %pK from roc_q fail\0".as_ptr()) as *const u8), ((b"p2p_tx_timeout\0".as_ptr()) as *const u8), tx_ctx);
            }
        }
    }
}

// source line 1681
unsafe extern "C" fn p2p_enable_tx_timer(mut tx_ctx: *mut tx_action_context) -> u32 {
    let mut status: u32 = qdf_mc_timer_init((((&raw mut (*(tx_ctx)).tx_timer)) as *mut qdf_mc_timer_s), (0 as u32), Some(p2p_tx_timeout), (((*(tx_ctx)).p2p_soc_obj) as *mut core::ffi::c_void));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to init tx timer tx_ctx:%pK\0".as_ptr()) as *const u8), ((b"p2p_enable_tx_timer\0".as_ptr()) as *const u8), tx_ctx);
        return status;
    }
    status = qdf_mc_timer_start((((&raw mut (*(tx_ctx)).tx_timer)) as *mut qdf_mc_timer_s), (((2000 as i32)) as u32));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx timer start failed tx_ctx:%pK\0".as_ptr()) as *const u8), ((b"p2p_enable_tx_timer\0".as_ptr()) as *const u8), tx_ctx);
    }
    return status;
}

// source line 1709
unsafe extern "C" fn p2p_disable_tx_timer(mut tx_ctx: *mut tx_action_context) -> u32 {
    let mut status: u32 = 0 as u32;
    __qdf_trace_noop((((78 as i32)) as u32), ((b"tx context:%pK\0".as_ptr()) as *const u8), tx_ctx);
    status = qdf_mc_timer_stop((((&raw mut (*(tx_ctx)).tx_timer)) as *mut qdf_mc_timer_s));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to stop tx timer, status:%d\0".as_ptr()) as *const u8), ((b"p2p_disable_tx_timer\0".as_ptr()) as *const u8), status);
    }
    status = qdf_mc_timer_destroy((((&raw mut (*(tx_ctx)).tx_timer)) as *mut qdf_mc_timer_s));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to destroy tx timer, status:%d\0".as_ptr()) as *const u8), ((b"p2p_disable_tx_timer\0".as_ptr()) as *const u8), status);
    }
    return status;
}

// source line 1738
unsafe extern "C" fn p2p_populate_rmf_field(mut tx_ctx: *mut tx_action_context, mut size: *mut u32, mut ppbuf: *mut *mut u8, mut ppkt: *mut *mut sk_buff) -> u32 {
    let mut wh: *mut wlan_frame_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_frame_hdr);
    let mut rmf_wh: *mut wlan_frame_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_frame_hdr);
    let mut action_hdr: *mut action_frm_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut action_frm_hdr);
    let mut status: u32 = (0 as u32);
    let mut pkt: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut frame: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut frame_len: u32 = 0 as u32;
    let mut p2p_soc_obj: *mut p2p_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_soc_priv_obj);
    let mut action_category: u8 = 0 as u8;
    p2p_soc_obj = (*(tx_ctx)).p2p_soc_obj;
    if ((((((*(tx_ctx)).frame_info).sub_type) != ((((13 as i32)) as u32)))) || ((!((((*(p2p_soc_obj)).p2p_cb).is_mgmt_protected).is_some())))) {
        return (0 as u32);
    }
    if (((((*(size))) as u64)) < ((26 as u64))) {
        return (((4 as i32)) as u32);
    }
    wh = (((*(ppbuf))) as *mut wlan_frame_hdr);
    action_hdr = ((((*(ppbuf))).wrapping_offset(((24u64)) as isize)) as *mut action_frm_hdr);
    action_category = (((((((*(action_hdr)).action_category) as i32)) & ((127 as i32)))) as u8);
    if (!(wlan_mgmt_is_rmf_mgmt_action_frame(action_category))) {
        __qdf_trace_noop((((78 as i32)) as u32), ((b"non rmf act frame 0x%x category %x\0".as_ptr()) as *const u8), ((*(tx_ctx)).frame_info).sub_type, (((*(action_hdr)).action_category) as i32));
        return (0 as u32);
    }
    if (!(((((*(p2p_soc_obj)).p2p_cb).is_mgmt_protected).unwrap_unchecked())((((*(tx_ctx)).vdev_id) as u32), (((((&raw mut (*(wh)).i_addr1)) as *mut u8)) as *const u8)))) {
        __qdf_trace_noop((((78 as i32)) as u32), ((b"non rmf connection vdev %d %pM\0".as_ptr()) as *const u8), (*(tx_ctx)).vdev_id, (((&raw mut (*(wh)).i_addr1)) as *mut u8));
        return (0 as u32);
    }
    if (((!(qdf_is_macaddr_group((((((&raw mut (*(wh)).i_addr1)) as *mut u8)) as *mut qdf_mac_addr))))) && ((!(qdf_is_macaddr_broadcast((((((((&raw mut (*(wh)).i_addr1)) as *mut u8)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)))))) {
        let mut mic_len: u8 = 0 as u8;
        let mut mic_hdr_len: u8 = 0 as u8;
        let mut pdev_id: u8 = 0 as u8;
        pdev_id = ((wlan_get_pdev_id_from_vdev_id((*((*(tx_ctx)).p2p_soc_obj)).soc, (((*(tx_ctx)).vdev_id) as u8), (((15 as i32)) as u32))) as u8);
        status = mlme_get_peer_mic_len((*(p2p_soc_obj)).soc, pdev_id, (((&raw mut (*(wh)).i_addr1)) as *mut u8), (((&raw mut (mic_len))) as *mut u8), (((&raw mut (mic_hdr_len))) as *mut u8));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get peer mic length.\0".as_ptr()) as *const u8), ((b"p2p_populate_rmf_field\0".as_ptr()) as *const u8));
            return status;
        }
        frame_len = (((((*(size))).wrapping_add(((mic_hdr_len) as u32)))).wrapping_add(((mic_len) as u32)));
        status = p2p_packet_alloc(((frame_len) as u16), (((((&raw mut (frame))) as *mut *mut u8)) as *mut *mut core::ffi::c_void), (((&raw mut (pkt))) as *mut *mut sk_buff));
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to allocate %d bytes for rmf frame.\0".as_ptr()) as *const u8), ((b"p2p_populate_rmf_field\0".as_ptr()) as *const u8), frame_len);
            return (((2 as i32)) as u32);
        }
        qdf_mem_copy(((frame) as *mut core::ffi::c_void), ((wh) as *const core::ffi::c_void), (((24u64)) as u32));
        qdf_mem_copy(((((frame).wrapping_offset(((24u64)) as isize)).wrapping_offset((((mic_hdr_len) as i32)) as isize)) as *mut core::ffi::c_void), ((((*(ppbuf))).wrapping_offset(((24u64)) as isize)) as *const core::ffi::c_void), (((((((*(size))) as u64)).wrapping_sub((24u64)))) as u32));
        rmf_wh = ((frame) as *mut wlan_frame_hdr);
        { let __lp = ((((((&raw mut (*(rmf_wh)).i_fc)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old | ((((64 as i32)) as u8))); *__lp = __nv; __nv };
        __qdf_trace_noop((((78 as i32)) as u32), ((b"set protection 0x%x cat %d %pM\0".as_ptr()) as *const u8), ((*(tx_ctx)).frame_info).sub_type, (((*(action_hdr)).action_category) as i32), (((&raw mut (*(wh)).i_addr1)) as *mut u8));
        qdf_nbuf_free((*(ppkt)));
        (*(ppbuf)) = frame;
        (*(ppkt)) = pkt;
        (*(size)) = frame_len;
        __anon_rec_45135910445a::__bf_set_bi_map((((&raw mut (((((*((((((&raw mut (*(pkt)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).tx).dev).priv_cb_m).dma_option)) as *mut __anon_rec_45135910445a), (((1 as i32)) as u8));
    }
    return status;
}

// source line 1842
unsafe extern "C" fn p2p_execute_tx_action_frame(mut tx_ctx: *mut tx_action_context) -> u32 {
    let mut frame: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut packet: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut status: u32 = 0 as u32;
    let mut noa_len: u8 = (0 as u8);
    let mut noa_stream: [u8; 43] = core::mem::zeroed::<[u8; 43]>();
    let mut orig_len: u8 = (0 as u8);
    let mut ie: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut ie_len: u8 = 0 as u8;
    let mut p2p_ie: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut presence_noa_attr: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut nbytes_copy: u32 = 0 as u32;
    let mut buf_len: u32 = (((*(tx_ctx)).buf_len) as u32);
    let mut frame_info: *mut p2p_frame_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_frame_info);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    frame_info = (((&raw mut (*(tx_ctx)).frame_info)) as *mut p2p_frame_info);
    if (((*(frame_info)).sub_type) == ((((5 as i32)) as u32))) {
        p2p_ie = ((p2p_get_p2pie_from_probe_rsp(tx_ctx)) as *mut u8);
    } else {
        if (((*(frame_info)).action_type) == ((((2 as i32)) as u32))) {
            ie = ((((*(tx_ctx)).buf).wrapping_offset(((30 as i32)) as isize)) as *const u8);
            ie_len = (((((*(tx_ctx)).buf_len).wrapping_sub((30 as i32)))) as u8);
            p2p_ie = ((p2p_get_p2pie_ptr(ie, ((ie_len) as u16))) as *mut u8);
            if !(p2p_ie).is_null() {
                ie = (((p2p_ie).wrapping_offset(((6 as i32)) as isize)) as *const u8);
                ie_len = (*(p2p_ie).wrapping_offset(((1 as i32)) as isize));
                presence_noa_attr = p2p_get_presence_noa_attr(ie, ((ie_len) as i32));
            }
        } else {
            if (((((*(frame_info)).r#type) == ((0 as u32)))) && ((((*(frame_info)).sub_type) == ((((13 as i32)) as u32))))) {
                vdev = wlan_objmgr_get_vdev_by_id_from_psoc((*((*(tx_ctx)).p2p_soc_obj)).soc, (((*(tx_ctx)).vdev_id) as u8), (((15 as i32)) as u32));
                if !(vdev).is_null() {
                    wlan_mlo_update_action_frame_from_user(vdev, (*(tx_ctx)).buf, (((*(tx_ctx)).buf_len) as u32));
                    wlan_objmgr_vdev_release_ref(vdev, (((15 as i32)) as u32));
                }
            }
        }
    }
    if (((((*(frame_info)).sub_type) != ((((14 as i32)) as u32)))) && (!(p2p_ie).is_null())) {
        orig_len = (*(p2p_ie).wrapping_offset(((1 as i32)) as isize));
        noa_len = ((p2p_update_noa_stream(tx_ctx, p2p_ie, presence_noa_attr, (((&raw mut (buf_len))) as *mut u32), (((&raw mut (noa_stream))) as *mut u8))) as u8);
        { let __old = buf_len; let __nv = __old.wrapping_add(((noa_len) as u32)); buf_len = __nv; __nv };
    }
    if (((*(frame_info)).sub_type) == ((((5 as i32)) as u32))) {
        p2p_set_ht_caps(tx_ctx, buf_len);
    }
    status = p2p_packet_alloc(((buf_len) as u16), (((((&raw mut (frame))) as *mut *mut u8)) as *mut *mut core::ffi::c_void), (((&raw mut (packet))) as *mut *mut sk_buff));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to allocate %d bytes for a Probe Request.\0".as_ptr()) as *const u8), ((b"p2p_execute_tx_action_frame\0".as_ptr()) as *const u8), buf_len);
        return status;
    }
    p2p_populate_mac_header(tx_ctx);
    if ((((((((noa_len) as i32)) > ((0 as i32)))) && (!(p2p_ie).is_null()))) && (((((noa_len) as i32)) < ((37 as i32))))) {
        nbytes_copy = ((((((((((p2p_ie).wrapping_offset((((orig_len) as i32)) as isize)).wrapping_offset(((2 as i32)) as isize)) as usize as isize).wrapping_sub(((*(tx_ctx)).buf) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u32);
        qdf_mem_copy(((frame) as *mut core::ffi::c_void), (((*(tx_ctx)).buf) as *const core::ffi::c_void), nbytes_copy);
        qdf_mem_copy((((frame).wrapping_offset((nbytes_copy) as isize)) as *mut core::ffi::c_void), (((((&raw mut (noa_stream))) as *mut u8)) as *const core::ffi::c_void), ((noa_len) as u32));
        qdf_mem_copy(((((frame).wrapping_offset((nbytes_copy) as isize)).wrapping_offset((((noa_len) as i32)) as isize)) as *mut core::ffi::c_void), ((((*(tx_ctx)).buf).wrapping_offset((nbytes_copy) as isize)) as *const core::ffi::c_void), ((((buf_len).wrapping_sub(nbytes_copy))).wrapping_sub(((noa_len) as u32))));
    } else {
        qdf_mem_copy(((frame) as *mut core::ffi::c_void), (((*(tx_ctx)).buf) as *const core::ffi::c_void), buf_len);
    }
    status = p2p_populate_rmf_field(tx_ctx, (((&raw mut (buf_len))) as *mut u32), (((&raw mut (frame))) as *mut *mut u8), (((&raw mut (packet))) as *mut *mut sk_buff));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to populate rmf frame\0".as_ptr()) as *const u8), ((b"p2p_execute_tx_action_frame\0".as_ptr()) as *const u8));
        qdf_nbuf_free(packet);
        return status;
    }
    status = p2p_mgmt_tx(tx_ctx, buf_len, packet, frame);
    if ((status) == ((0 as u32))) {
        if (*(tx_ctx)).no_ack {
            p2p_send_tx_conf(tx_ctx, ((1 as i32)) != 0);
            p2p_remove_tx_context(tx_ctx);
        } else {
            p2p_enable_tx_timer(tx_ctx);
            p2p_move_tx_context_to_ack_queue(tx_ctx);
        }
    } else {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to tx mgmt frame\0".as_ptr()) as *const u8), ((b"p2p_execute_tx_action_frame\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        qdf_nbuf_free(packet);
    }
    return status;
}

// source line 1958
#[unsafe(no_mangle)]
pub unsafe extern "C" fn p2p_find_tx_ctx_by_nbuf(mut p2p_soc_obj: *mut p2p_soc_priv_obj, mut nbuf: *mut core::ffi::c_void) -> *mut tx_action_context {
    let mut cur_tx_ctx: *mut tx_action_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tx_action_context);
    let mut p_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut status: u32 = 0 as u32;
    if (!(!(p2p_soc_obj).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid p2p soc object\0".as_ptr()) as *const u8), ((b"p2p_find_tx_ctx_by_nbuf\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut tx_action_context);
    }
    status = qdf_list_peek_front((((&raw mut (*(p2p_soc_obj)).tx_q_ack)) as *mut qdf_list_s), (((&raw mut (p_node))) as *mut *mut list_head));
    '__kf_loop_1: while (((0 as u32)) == (status)) {
        cur_tx_ctx = { {
}
(((((((p_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut tx_action_context) };
        if (((*(cur_tx_ctx)).nbuf) == (((nbuf) as *mut sk_buff))) {
            __qdf_trace_noop((((78 as i32)) as u32), ((b"find tx ctx, nbuf:%pK\0".as_ptr()) as *const u8), nbuf);
            return cur_tx_ctx;
        }
        status = qdf_list_peek_next((((&raw mut (*(p2p_soc_obj)).tx_q_ack)) as *mut qdf_list_s), p_node, (((&raw mut (p_node))) as *mut *mut list_head));
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut tx_action_context);
}

// source line 1985
#[unsafe(no_mangle)]
pub unsafe extern "C" fn p2p_dump_tx_queue(mut p2p_soc_obj: *mut p2p_soc_priv_obj) {
    let mut tx_ctx: *mut tx_action_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tx_action_context);
    let mut p_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut status: u32 = 0 as u32;
    __qdf_trace_noop((((78 as i32)) as u32), ((b"dump tx queue wait for roc, p2p soc obj:%pK, size:%d\0".as_ptr()) as *const u8), p2p_soc_obj, qdf_list_size((((&raw mut (*(p2p_soc_obj)).tx_q_roc)) as *mut qdf_list_s)));
    status = qdf_list_peek_front((((&raw mut (*(p2p_soc_obj)).tx_q_roc)) as *mut qdf_list_s), (((&raw mut (p_node))) as *mut *mut list_head));
    '__kf_loop_1: while (((0 as u32)) == (status)) {
        tx_ctx = { {
}
(((((((p_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut tx_action_context) };
        __qdf_trace_noop((((78 as i32)) as u32), ((b"p2p soc object:%pK, tx ctx:%pK, vdev_id:%d, scan_id:%d, roc_cookie:%llx, freq:%d, buf:%pK, len:%d, off_chan:%d, cck:%d, ack:%d, duration:%d\0".as_ptr()) as *const u8), p2p_soc_obj, tx_ctx, (*(tx_ctx)).vdev_id, (*(tx_ctx)).scan_id, (*(tx_ctx)).roc_cookie, (*(tx_ctx)).chan_freq, (*(tx_ctx)).buf, (*(tx_ctx)).buf_len, (((*(tx_ctx)).off_chan) as i32), (((*(tx_ctx)).no_cck) as i32), (((*(tx_ctx)).no_ack) as i32), (*(tx_ctx)).duration);
        status = qdf_list_peek_next((((&raw mut (*(p2p_soc_obj)).tx_q_roc)) as *mut qdf_list_s), p_node, (((&raw mut (p_node))) as *mut *mut list_head));
    }
    __qdf_trace_noop((((78 as i32)) as u32), ((b"dump tx queue wait for ack, size:%d\0".as_ptr()) as *const u8), qdf_list_size((((&raw mut (*(p2p_soc_obj)).tx_q_ack)) as *mut qdf_list_s)));
    status = qdf_list_peek_front((((&raw mut (*(p2p_soc_obj)).tx_q_ack)) as *mut qdf_list_s), (((&raw mut (p_node))) as *mut *mut list_head));
    '__kf_loop_2: while (((0 as u32)) == (status)) {
        tx_ctx = { {
}
(((((((p_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut tx_action_context) };
        __qdf_trace_noop((((78 as i32)) as u32), ((b"p2p soc object:%pK, tx_ctx:%pK, vdev_id:%d, scan_id:%d, roc_cookie:%llx, freq:%d, buf:%pK, len:%d, off_chan:%d, cck:%d, ack:%d, duration:%d\0".as_ptr()) as *const u8), p2p_soc_obj, tx_ctx, (*(tx_ctx)).vdev_id, (*(tx_ctx)).scan_id, (*(tx_ctx)).roc_cookie, (*(tx_ctx)).chan_freq, (*(tx_ctx)).buf, (*(tx_ctx)).buf_len, (((*(tx_ctx)).off_chan) as i32), (((*(tx_ctx)).no_cck) as i32), (((*(tx_ctx)).no_ack) as i32), (*(tx_ctx)).duration);
        status = qdf_list_peek_next((((&raw mut (*(p2p_soc_obj)).tx_q_ack)) as *mut qdf_list_s), p_node, (((&raw mut (p_node))) as *mut *mut list_head));
    }
}

// source line 2033
#[unsafe(no_mangle)]
pub unsafe extern "C" fn p2p_ready_to_tx_frame(mut p2p_soc_obj: *mut p2p_soc_priv_obj, mut cookie: u64) -> u32 {
    let mut cur_tx_ctx: *mut tx_action_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tx_action_context);
    let mut status: u32 = (0 as u32);
    cur_tx_ctx = p2p_find_tx_ctx_by_roc(p2p_soc_obj, cookie);
    '__kf_loop_1: while !(cur_tx_ctx).is_null() {
        __qdf_trace_noop((((78 as i32)) as u32), ((b"tx_ctx:%pK\0".as_ptr()) as *const u8), cur_tx_ctx);
        status = p2p_execute_tx_action_frame(cur_tx_ctx);
        if ((status) != ((0 as u32))) {
            p2p_send_tx_conf(cur_tx_ctx, ((0 as i32)) != 0);
            p2p_remove_tx_context(cur_tx_ctx);
        }
        cur_tx_ctx = p2p_find_tx_ctx_by_roc(p2p_soc_obj, cookie);
    }
    return status;
}

// source line 2055
#[unsafe(no_mangle)]
pub unsafe extern "C" fn p2p_cancel_tx_frame_by_roc(mut p2p_soc_obj: *mut p2p_soc_priv_obj, mut cookie: u64) -> u32 {
    let mut cur_tx_ctx: *mut tx_action_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tx_action_context);
    let mut status: u32 = (0 as u32);
    cur_tx_ctx = p2p_find_tx_ctx_by_roc(p2p_soc_obj, cookie);
    '__kf_loop_1: while !(cur_tx_ctx).is_null() {
        __qdf_trace_noop((((78 as i32)) as u32), ((b"tx_ctx:%pK\0".as_ptr()) as *const u8), cur_tx_ctx);
        p2p_send_tx_conf(cur_tx_ctx, ((0 as i32)) != 0);
        p2p_remove_tx_context(cur_tx_ctx);
        cur_tx_ctx = p2p_find_tx_ctx_by_roc(p2p_soc_obj, cookie);
    }
    return status;
}

// source line 2073
#[unsafe(no_mangle)]
pub unsafe extern "C" fn p2p_cleanup_tx_sync(mut p2p_soc_obj: *mut p2p_soc_priv_obj, mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut param: *mut p2p_cleanup_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_cleanup_param);
    let mut status: u32 = 0 as u32;
    let mut vdev_id: u32 = 0 as u32;
    if (!(!(p2p_soc_obj).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: p2p soc context is NULL\0".as_ptr()) as *const u8), ((b"p2p_cleanup_tx_sync\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    __qdf_trace_noop((((78 as i32)) as u32), ((b"p2p_soc_obj:%pK, vdev:%pK\0".as_ptr()) as *const u8), p2p_soc_obj, vdev);
    param = ((__qdf_mem_malloc((16u64), ((b"p2p_cleanup_tx_sync\0".as_ptr()) as *const u8), (((2088 as i32)) as u32))) as *mut p2p_cleanup_param);
    if (!(!(param).is_null())) {
        return (((2 as i32)) as u32);
    }
    (*(param)).p2p_soc_obj = p2p_soc_obj;
    if !(vdev).is_null() {
        vdev_id = ((wlan_vdev_get_id(vdev)) as u32);
    } else {
        vdev_id = (4294967295 as u32);
    }
    (*(param)).vdev_id = vdev_id;
    qdf_event_reset((((&raw mut (*(p2p_soc_obj)).cleanup_tx_done)) as *mut qdf_evt));
    (msg).r#type = (((5 as i32)) as u16);
    (msg).bodyptr = ((param) as *mut core::ffi::c_void);
    (msg).callback = Some(p2p_process_cmd);
    status = scheduler_post_message_debug((((78 as i32)) as u32), (((78 as i32)) as u32), (((72 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (2104 as i32), ((b"p2p_cleanup_tx_sync\0".as_ptr()) as *const u8));
    if ((status) != ((0 as u32))) {
        __qdf_mem_free(((param) as *mut core::ffi::c_void));
        return status;
    }
    status = qdf_wait_single_event((((&raw mut (*(p2p_soc_obj)).cleanup_tx_done)) as *mut qdf_evt), (((2000 as i32)) as u32));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wait for cleanup tx timeout, %d\0".as_ptr()) as *const u8), ((b"p2p_cleanup_tx_sync\0".as_ptr()) as *const u8), status);
    }
    return status;
}

// source line 2120
#[unsafe(no_mangle)]
pub unsafe extern "C" fn p2p_process_cleanup_tx_queue(mut param: *mut p2p_cleanup_param) -> u32 {
    let mut curr_tx_ctx: *mut tx_action_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tx_action_context);
    let mut p_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut p2p_soc_obj: *mut p2p_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_soc_priv_obj);
    let mut vdev_id: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut ret: u32 = 0 as u32;
    if (((!(!(param).is_null()))) || ((!(!((*(param)).p2p_soc_obj).is_null())))) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid cleanup param\0".as_ptr()) as *const u8), ((b"p2p_process_cleanup_tx_queue\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    p2p_soc_obj = (*(param)).p2p_soc_obj;
    vdev_id = (*(param)).vdev_id;
    __qdf_trace_noop((((78 as i32)) as u32), ((b"clean up tx queue wait for roc, size:%d, vdev_id:%d\0".as_ptr()) as *const u8), qdf_list_size((((&raw mut (*(p2p_soc_obj)).tx_q_roc)) as *mut qdf_list_s)), vdev_id);
    status = qdf_list_peek_front((((&raw mut (*(p2p_soc_obj)).tx_q_roc)) as *mut qdf_list_s), (((&raw mut (p_node))) as *mut *mut list_head));
    '__kf_loop_1: while (((0 as u32)) == (status)) {
        curr_tx_ctx = { {
}
(((((((p_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut tx_action_context) };
        status = qdf_list_peek_next((((&raw mut (*(p2p_soc_obj)).tx_q_roc)) as *mut qdf_list_s), p_node, (((&raw mut (p_node))) as *mut *mut list_head));
        if ((((vdev_id) == ((4294967295 as u32)))) || (((vdev_id) == ((((*(curr_tx_ctx)).vdev_id) as u32))))) {
            ret = qdf_list_remove_node((((&raw mut (*(p2p_soc_obj)).tx_q_roc)) as *mut qdf_list_s), (((&raw mut (*(curr_tx_ctx)).node)) as *mut list_head));
            if ((ret) == ((0 as u32))) {
                p2p_send_tx_conf(curr_tx_ctx, ((0 as i32)) != 0);
                __qdf_mem_free((((*(curr_tx_ctx)).buf) as *mut core::ffi::c_void));
                __qdf_mem_free(((curr_tx_ctx) as *mut core::ffi::c_void));
            } else {
                qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: remove %pK from roc_q fail\0".as_ptr()) as *const u8), ((b"p2p_process_cleanup_tx_queue\0".as_ptr()) as *const u8), curr_tx_ctx);
            }
        }
    }
    __qdf_trace_noop((((78 as i32)) as u32), ((b"clean up tx queue wait for ack, size:%d\0".as_ptr()) as *const u8), qdf_list_size((((&raw mut (*(p2p_soc_obj)).tx_q_ack)) as *mut qdf_list_s)));
    status = qdf_list_peek_front((((&raw mut (*(p2p_soc_obj)).tx_q_ack)) as *mut qdf_list_s), (((&raw mut (p_node))) as *mut *mut list_head));
    '__kf_loop_2: while (((0 as u32)) == (status)) {
        curr_tx_ctx = { {
}
(((((((p_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut tx_action_context) };
        status = qdf_list_peek_next((((&raw mut (*(p2p_soc_obj)).tx_q_ack)) as *mut qdf_list_s), p_node, (((&raw mut (p_node))) as *mut *mut list_head));
        if ((((vdev_id) == ((4294967295 as u32)))) || (((vdev_id) == ((((*(curr_tx_ctx)).vdev_id) as u32))))) {
            ret = qdf_list_remove_node((((&raw mut (*(p2p_soc_obj)).tx_q_ack)) as *mut qdf_list_s), (((&raw mut (*(curr_tx_ctx)).node)) as *mut list_head));
            if ((ret) == ((0 as u32))) {
                p2p_disable_tx_timer(curr_tx_ctx);
                p2p_send_tx_conf(curr_tx_ctx, ((0 as i32)) != 0);
                __qdf_mem_free((((*(curr_tx_ctx)).buf) as *mut core::ffi::c_void));
                __qdf_mem_free(((curr_tx_ctx) as *mut core::ffi::c_void));
            } else {
                qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: remove %pK from roc_q fail\0".as_ptr()) as *const u8), ((b"p2p_process_cleanup_tx_queue\0".as_ptr()) as *const u8), curr_tx_ctx);
            }
        }
    }
    qdf_event_set((((&raw mut (*(p2p_soc_obj)).cleanup_tx_done)) as *mut qdf_evt));
    return (0 as u32);
}

// source line 2188
#[unsafe(no_mangle)]
pub unsafe extern "C" fn p2p_check_random_mac(mut soc: *mut wlan_objmgr_psoc, mut vdev_id: u32, mut random_mac_addr: *mut u8) -> bool {
    let mut i: u32 = (0 as u32);
    let mut p2p_vdev_obj: *mut p2p_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_vdev_priv_obj);
    let mut vdev: *mut wlan_objmgr_vdev = wlan_objmgr_get_vdev_by_id_from_psoc(soc, ((vdev_id) as u8), (((15 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        __qdf_trace_noop((((78 as i32)) as u32), ((b"vdev is null\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    p2p_vdev_obj = ((wlan_objmgr_vdev_get_comp_private_obj(vdev, (((5 as i32)) as u32))) as *mut p2p_vdev_priv_obj);
    if (!(!(p2p_vdev_obj).is_null())) {
        wlan_objmgr_vdev_release_ref(vdev, (((15 as i32)) as u32));
        __qdf_trace_noop((((78 as i32)) as u32), ((b"p2p vdev object is NULL\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    qdf_spin_lock((((&raw mut (*(p2p_vdev_obj)).random_mac_lock)) as *mut qdf_spinlock), ((b"p2p_check_random_mac\0".as_ptr()) as *const u8));
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            if (((((((*((((&raw mut (*(p2p_vdev_obj)).random_mac)) as *mut action_frame_random_mac)).wrapping_offset((i) as isize))).in_use) as i32)) != 0) && ((!((qdf_mem_cmp((((((&raw mut ((*((((&raw mut (*(p2p_vdev_obj)).random_mac)) as *mut action_frame_random_mac)).wrapping_offset((i) as isize))).addr)) as *mut u8)) as *const core::ffi::c_void), ((random_mac_addr) as *const core::ffi::c_void), (((6 as i32)) as u64))) != 0)))) {
                qdf_spin_unlock((((&raw mut (*(p2p_vdev_obj)).random_mac_lock)) as *mut qdf_spinlock));
                wlan_objmgr_vdev_release_ref(vdev, (((15 as i32)) as u32));
                return ((1 as i32)) != 0;
            }
        }
    }
    qdf_spin_unlock((((&raw mut (*(p2p_vdev_obj)).random_mac_lock)) as *mut qdf_spinlock));
    wlan_objmgr_vdev_release_ref(vdev, (((15 as i32)) as u32));
    return ((0 as i32)) != 0;
}

// source line 2234
unsafe extern "C" fn find_action_frame_cookie(mut cookie_list: *mut qdf_list_s, mut rnd_cookie: u64) -> *mut action_frame_cookie {
    let mut action_cookie: *mut action_frame_cookie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut action_frame_cookie);
    {
        action_cookie = { {
}
((((((((*((((&raw mut (*(cookie_list)).anchor)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut action_frame_cookie) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut action_frame_cookie = { {
}
(((((((((*(action_cookie)).cookie_node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut action_frame_cookie) }; action_cookie = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(action_cookie)).cookie_node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(cookie_list)).anchor)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(action_cookie)).cookie) == (rnd_cookie)) {
                return action_cookie;
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut action_frame_cookie);
}

// source line 2256
unsafe extern "C" fn allocate_action_frame_cookie(mut cookie_list: *mut qdf_list_s, mut rnd_cookie: u64) -> *mut action_frame_cookie {
    let mut action_cookie: *mut action_frame_cookie = ((__qdf_mem_malloc((24u64), ((b"allocate_action_frame_cookie\0".as_ptr()) as *const u8), (((2260 as i32)) as u32))) as *mut action_frame_cookie);
    if (!(!(action_cookie).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut action_frame_cookie);
    }
    (*(action_cookie)).cookie = rnd_cookie;
    qdf_list_insert_front(cookie_list, (((&raw mut (*(action_cookie)).cookie_node)) as *mut list_head));
    return action_cookie;
}

// source line 2281
unsafe extern "C" fn delete_action_frame_cookie(mut cookie_list: *mut qdf_list_s, mut action_cookie: *mut action_frame_cookie) {
    qdf_list_remove_node(cookie_list, (((&raw mut (*(action_cookie)).cookie_node)) as *mut list_head));
    __qdf_mem_free(((action_cookie) as *mut core::ffi::c_void));
}

// source line 2297
unsafe extern "C" fn delete_all_action_frame_cookie(mut cookie_list: *mut qdf_list_s) {
    let mut node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    __qdf_trace_noop((((78 as i32)) as u32), ((b"Delete cookie list %pK, size %d\0".as_ptr()) as *const u8), cookie_list, qdf_list_size(cookie_list));
    '__kf_loop_1: while (!(qdf_list_empty(cookie_list))) {
        qdf_list_remove_front(cookie_list, (((&raw mut (node))) as *mut *mut list_head));
        __qdf_mem_free(((node) as *mut core::ffi::c_void));
    }
}

// source line 2322
unsafe extern "C" fn append_action_frame_cookie(mut cookie_list: *mut qdf_list_s, mut rnd_cookie: u64) -> bool {
    let mut action_cookie: *mut action_frame_cookie = find_action_frame_cookie(cookie_list, rnd_cookie);
    if !(action_cookie).is_null() {
        return ((1 as i32)) != 0;
    }
    action_cookie = allocate_action_frame_cookie(cookie_list, rnd_cookie);
    if (!(!(action_cookie).is_null())) {
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 2360
unsafe extern "C" fn p2p_add_random_mac(mut soc: *mut wlan_objmgr_psoc, mut vdev_id: u32, mut mac: *mut u8, mut freq: u32, mut rnd_cookie: u64) -> u32 {
    let mut i: u32 = 0 as u32;
    let mut first_unused: u32 = (((4 as i32)) as u32);
    let mut action_cookie: *mut action_frame_cookie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut action_frame_cookie);
    let mut append_ret: i32 = 0 as i32;
    let mut p2p_vdev_obj: *mut p2p_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_vdev_priv_obj);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    __qdf_trace_noop((((78 as i32)) as u32), ((b"random_mac:vdev %d mac_addr:%pM rnd_cookie=%llu freq = %u\0".as_ptr()) as *const u8), vdev_id, mac, rnd_cookie, freq);
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(soc, ((vdev_id) as u8), (((15 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        __qdf_trace_noop((((78 as i32)) as u32), ((b"vdev is null\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    p2p_vdev_obj = ((wlan_objmgr_vdev_get_comp_private_obj(vdev, (((5 as i32)) as u32))) as *mut p2p_vdev_priv_obj);
    if (!(!(p2p_vdev_obj).is_null())) {
        __qdf_trace_noop((((78 as i32)) as u32), ((b"random_mac:p2p vdev object is NULL\0".as_ptr()) as *const u8));
        wlan_objmgr_vdev_release_ref(vdev, (((15 as i32)) as u32));
        return (((4 as i32)) as u32);
    }
    qdf_spin_lock((((&raw mut (*(p2p_vdev_obj)).random_mac_lock)) as *mut qdf_spinlock), ((b"p2p_add_random_mac\0".as_ptr()) as *const u8));
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            if (!(((*((((&raw mut (*(p2p_vdev_obj)).random_mac)) as *mut action_frame_random_mac)).wrapping_offset((i) as isize))).in_use)) {
                if ((first_unused) == ((((4 as i32)) as u32))) {
                    first_unused = i;
                }
                continue '__kf_loop_1;
            }
            if (!((qdf_mem_cmp((((((&raw mut ((*((((&raw mut (*(p2p_vdev_obj)).random_mac)) as *mut action_frame_random_mac)).wrapping_offset((i) as isize))).addr)) as *mut u8)) as *const core::ffi::c_void), ((mac) as *const core::ffi::c_void), (((6 as i32)) as u64))) != 0)) {
                break '__kf_loop_1;
            }
        }
    }
    if ((i) != ((((4 as i32)) as u32))) {
        append_ret = ((append_action_frame_cookie((((&raw mut ((*((((&raw mut (*(p2p_vdev_obj)).random_mac)) as *mut action_frame_random_mac)).wrapping_offset((i) as isize))).cookie_list)) as *mut qdf_list_s), rnd_cookie)) as i32);
        qdf_spin_unlock((((&raw mut (*(p2p_vdev_obj)).random_mac_lock)) as *mut qdf_spinlock));
        wlan_objmgr_vdev_release_ref(vdev, (((15 as i32)) as u32));
        __qdf_trace_noop((((78 as i32)) as u32), ((b"random_mac:append %d vdev %d freq %d %pM rnd_cookie %llu\0".as_ptr()) as *const u8), append_ret, vdev_id, freq, mac, rnd_cookie);
        if (!((append_ret) != 0)) {
            __qdf_trace_noop((((78 as i32)) as u32), ((b"random_mac:failed to append rnd_cookie\0".as_ptr()) as *const u8));
            return (((2 as i32)) as u32);
        }
        return (((14 as i32)) as u32);
    }
    if ((first_unused) == ((((4 as i32)) as u32))) {
        qdf_spin_unlock((((&raw mut (*(p2p_vdev_obj)).random_mac_lock)) as *mut qdf_spinlock));
        wlan_objmgr_vdev_release_ref(vdev, (((15 as i32)) as u32));
        __qdf_trace_noop((((78 as i32)) as u32), ((b"random_mac:Reached the limit of Max random addresses\0".as_ptr()) as *const u8));
        return (((1 as i32)) as u32);
    }
    i = first_unused;
    action_cookie = allocate_action_frame_cookie((((&raw mut ((*((((&raw mut (*(p2p_vdev_obj)).random_mac)) as *mut action_frame_random_mac)).wrapping_offset((i) as isize))).cookie_list)) as *mut qdf_list_s), rnd_cookie);
    if (!(!(action_cookie).is_null())) {
        qdf_spin_unlock((((&raw mut (*(p2p_vdev_obj)).random_mac_lock)) as *mut qdf_spinlock));
        wlan_objmgr_vdev_release_ref(vdev, (((15 as i32)) as u32));
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: random_mac:failed to alloc rnd cookie\0".as_ptr()) as *const u8), ((b"p2p_add_random_mac\0".as_ptr()) as *const u8));
        return (((2 as i32)) as u32);
    }
    qdf_mem_copy((((((&raw mut ((*((((&raw mut (*(p2p_vdev_obj)).random_mac)) as *mut action_frame_random_mac)).wrapping_offset((i) as isize))).addr)) as *mut u8)) as *mut core::ffi::c_void), ((mac) as *const core::ffi::c_void), (((6 as i32)) as u32));
    ((*((((&raw mut (*(p2p_vdev_obj)).random_mac)) as *mut action_frame_random_mac)).wrapping_offset((i) as isize))).in_use = ((1 as i32)) != 0;
    ((*((((&raw mut (*(p2p_vdev_obj)).random_mac)) as *mut action_frame_random_mac)).wrapping_offset((i) as isize))).freq = freq;
    qdf_spin_unlock((((&raw mut (*(p2p_vdev_obj)).random_mac_lock)) as *mut qdf_spinlock));
    wlan_objmgr_vdev_release_ref(vdev, (((15 as i32)) as u32));
    __qdf_trace_noop((((78 as i32)) as u32), ((b"random_mac:add vdev %d freq %d %pM rnd_cookie %llu\0".as_ptr()) as *const u8), vdev_id, freq, mac, rnd_cookie);
    return (0 as u32);
}

// source line 2456
#[unsafe(no_mangle)]
pub unsafe extern "C" fn p2p_del_random_mac(mut soc: *mut wlan_objmgr_psoc, mut vdev_id: u32, mut rnd_cookie: u64) -> u32 {
    let mut i: u32 = 0 as u32;
    let mut action_cookie: *mut action_frame_cookie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut action_frame_cookie);
    let mut p2p_vdev_obj: *mut p2p_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_vdev_priv_obj);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    __qdf_trace_noop((((78 as i32)) as u32), ((b"random_mac:vdev %d cookie %llu\0".as_ptr()) as *const u8), vdev_id, rnd_cookie);
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(soc, ((vdev_id) as u8), (((15 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        __qdf_trace_noop((((78 as i32)) as u32), ((b"vdev is null\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    p2p_vdev_obj = ((wlan_objmgr_vdev_get_comp_private_obj(vdev, (((5 as i32)) as u32))) as *mut p2p_vdev_priv_obj);
    if (!(!(p2p_vdev_obj).is_null())) {
        wlan_objmgr_vdev_release_ref(vdev, (((15 as i32)) as u32));
        __qdf_trace_noop((((78 as i32)) as u32), ((b"p2p vdev object is NULL\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    qdf_spin_lock((((&raw mut (*(p2p_vdev_obj)).random_mac_lock)) as *mut qdf_spinlock), ((b"p2p_del_random_mac\0".as_ptr()) as *const u8));
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            let mut random_mac: *mut action_frame_random_mac = (core::ptr::null_mut::<core::ffi::c_void>() as *mut action_frame_random_mac);
            let mut freq: u32 = 0 as u32;
            let mut addr: [u8; 6] = core::mem::zeroed::<[u8; 6]>();
            random_mac = (((((((&raw mut (*(p2p_vdev_obj)).random_mac)) as *mut action_frame_random_mac)).wrapping_offset((i) as isize))) as *mut action_frame_random_mac);
            if (!((*(random_mac)).in_use)) {
                continue '__kf_loop_1;
            }
            action_cookie = find_action_frame_cookie((((&raw mut (*(random_mac)).cookie_list)) as *mut qdf_list_s), rnd_cookie);
            if (!(!(action_cookie).is_null())) {
                continue '__kf_loop_1;
            }
            delete_action_frame_cookie((((&raw mut (*(random_mac)).cookie_list)) as *mut qdf_list_s), action_cookie);
            if qdf_list_empty((((&raw mut (*(random_mac)).cookie_list)) as *mut qdf_list_s)) {
                (*(random_mac)).in_use = ((0 as i32)) != 0;
                freq = (*(random_mac)).freq;
                qdf_mem_copy((((((&raw mut (addr))) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(random_mac)).addr)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
                qdf_spin_unlock((((&raw mut (*(p2p_vdev_obj)).random_mac_lock)) as *mut qdf_spinlock));
                if ((qdf_mc_timer_get_current_state((((&raw mut (*(random_mac)).clear_timer)) as *mut qdf_mc_timer_s))) == ((((21 as i32)) as u32))) {
                    __qdf_trace_noop((((78 as i32)) as u32), ((b"random_mac:stop timer on vdev %d addr %pM\0".as_ptr()) as *const u8), vdev_id, (((&raw mut (addr))) as *mut u8));
                    qdf_mc_timer_stop((((&raw mut (*(random_mac)).clear_timer)) as *mut qdf_mc_timer_s));
                }
                p2p_clear_mac_filter(wlan_vdev_get_psoc((*(p2p_vdev_obj)).vdev), vdev_id, (((&raw mut (addr))) as *mut u8), freq);
                qdf_spin_lock((((&raw mut (*(p2p_vdev_obj)).random_mac_lock)) as *mut qdf_spinlock), ((b"p2p_del_random_mac\0".as_ptr()) as *const u8));
                __qdf_trace_noop((((78 as i32)) as u32), ((b"random_mac:noref on vdev %d addr %pM\0".as_ptr()) as *const u8), vdev_id, (((&raw mut (addr))) as *mut u8));
            }
            break '__kf_loop_1;
        }
    }
    qdf_spin_unlock((((&raw mut (*(p2p_vdev_obj)).random_mac_lock)) as *mut qdf_spinlock));
    wlan_objmgr_vdev_release_ref(vdev, (((15 as i32)) as u32));
    return (0 as u32);
}

// source line 2528
#[unsafe(no_mangle)]
pub unsafe extern "C" fn p2p_random_mac_handle_tx_done(mut soc: *mut wlan_objmgr_psoc, mut vdev_id: u32, mut rnd_cookie: u64, mut duration: u32) -> u32 {
    let mut i: u32 = 0 as u32;
    let mut action_cookie: *mut action_frame_cookie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut action_frame_cookie);
    let mut p2p_vdev_obj: *mut p2p_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_vdev_priv_obj);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    __qdf_trace_noop((((78 as i32)) as u32), ((b"random_mac:vdev %d cookie %llu duration %d\0".as_ptr()) as *const u8), vdev_id, rnd_cookie, duration);
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(soc, ((vdev_id) as u8), (((15 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        __qdf_trace_noop((((78 as i32)) as u32), ((b"vdev is null\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    p2p_vdev_obj = ((wlan_objmgr_vdev_get_comp_private_obj(vdev, (((5 as i32)) as u32))) as *mut p2p_vdev_priv_obj);
    if (!(!(p2p_vdev_obj).is_null())) {
        wlan_objmgr_vdev_release_ref(vdev, (((15 as i32)) as u32));
        __qdf_trace_noop((((78 as i32)) as u32), ((b"p2p vdev object is NULL\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    qdf_spin_lock((((&raw mut (*(p2p_vdev_obj)).random_mac_lock)) as *mut qdf_spinlock), ((b"p2p_random_mac_handle_tx_done\0".as_ptr()) as *const u8));
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            let mut random_mac: *mut action_frame_random_mac = (core::ptr::null_mut::<core::ffi::c_void>() as *mut action_frame_random_mac);
            let mut freq: u32 = 0 as u32;
            let mut addr: [u8; 6] = core::mem::zeroed::<[u8; 6]>();
            random_mac = (((((((&raw mut (*(p2p_vdev_obj)).random_mac)) as *mut action_frame_random_mac)).wrapping_offset((i) as isize))) as *mut action_frame_random_mac);
            if (!((*(random_mac)).in_use)) {
                continue '__kf_loop_1;
            }
            action_cookie = find_action_frame_cookie((((&raw mut (*(random_mac)).cookie_list)) as *mut qdf_list_s), rnd_cookie);
            if (!(!(action_cookie).is_null())) {
                continue '__kf_loop_1;
            }
            if (!((duration) != 0)) {
                delete_action_frame_cookie((((&raw mut (*(random_mac)).cookie_list)) as *mut qdf_list_s), action_cookie);
                __qdf_trace_noop((((78 as i32)) as u32), ((b"random mac:clear mac addr on vdev %d addr %pM\0".as_ptr()) as *const u8), vdev_id, (((&raw mut (*(random_mac)).addr)) as *mut u8));
                if qdf_list_empty((((&raw mut (*(random_mac)).cookie_list)) as *mut qdf_list_s)) {
                    (*(random_mac)).in_use = ((0 as i32)) != 0;
                    freq = (*(random_mac)).freq;
                    qdf_mem_copy((((((&raw mut (addr))) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(random_mac)).addr)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
                    qdf_spin_unlock((((&raw mut (*(p2p_vdev_obj)).random_mac_lock)) as *mut qdf_spinlock));
                    p2p_clear_mac_filter(wlan_vdev_get_psoc((*(p2p_vdev_obj)).vdev), vdev_id, (((&raw mut (addr))) as *mut u8), freq);
                    qdf_spin_lock((((&raw mut (*(p2p_vdev_obj)).random_mac_lock)) as *mut qdf_spinlock), ((b"p2p_random_mac_handle_tx_done\0".as_ptr()) as *const u8));
                }
            } else {
                qdf_mem_copy((((((&raw mut (addr))) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(random_mac)).addr)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
                qdf_spin_unlock((((&raw mut (*(p2p_vdev_obj)).random_mac_lock)) as *mut qdf_spinlock));
                if ((qdf_mc_timer_get_current_state((((&raw mut (*(random_mac)).clear_timer)) as *mut qdf_mc_timer_s))) == ((((21 as i32)) as u32))) {
                    qdf_mc_timer_stop((((&raw mut (*(random_mac)).clear_timer)) as *mut qdf_mc_timer_s));
                }
                qdf_mc_timer_start((((&raw mut (*(random_mac)).clear_timer)) as *mut qdf_mc_timer_s), duration);
                __qdf_trace_noop((((78 as i32)) as u32), ((b"random_mac:start timer on vdev %d addr %pM\0".as_ptr()) as *const u8), vdev_id, (((&raw mut (addr))) as *mut u8));
                qdf_spin_lock((((&raw mut (*(p2p_vdev_obj)).random_mac_lock)) as *mut qdf_spinlock), ((b"p2p_random_mac_handle_tx_done\0".as_ptr()) as *const u8));
            }
        }
    }
    qdf_spin_unlock((((&raw mut (*(p2p_vdev_obj)).random_mac_lock)) as *mut qdf_spinlock));
    wlan_objmgr_vdev_release_ref(vdev, (((15 as i32)) as u32));
    return (0 as u32);
}

// source line 2614
#[unsafe(no_mangle)]
pub unsafe extern "C" fn p2p_del_all_rand_mac_vdev(mut vdev: *mut wlan_objmgr_vdev) {
    let mut i: i32 = 0 as i32;
    let mut freq: u32 = 0 as u32;
    let mut addr: [u8; 6] = core::mem::zeroed::<[u8; 6]>();
    let mut p2p_vdev_obj: *mut p2p_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_vdev_priv_obj);
    if (!(!(vdev).is_null())) {
        return;
    }
    p2p_vdev_obj = ((wlan_objmgr_vdev_get_comp_private_obj(vdev, (((5 as i32)) as u32))) as *mut p2p_vdev_priv_obj);
    if (!(!(p2p_vdev_obj).is_null())) {
        return;
    }
    qdf_spin_lock((((&raw mut (*(p2p_vdev_obj)).random_mac_lock)) as *mut qdf_spinlock), ((b"p2p_del_all_rand_mac_vdev\0".as_ptr()) as *const u8));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            let mut action_cookie: *mut action_frame_cookie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut action_frame_cookie);
            let mut action_cookie_next: *mut action_frame_cookie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut action_frame_cookie);
            if (!(((*((((&raw mut (*(p2p_vdev_obj)).random_mac)) as *mut action_frame_random_mac)).wrapping_offset((i) as isize))).in_use)) {
                continue '__kf_loop_1;
            }
            {
                { { let __v: *mut action_frame_cookie = { {
}
((((((((*((((&raw mut (*((((&raw mut ((*((((&raw mut (*(p2p_vdev_obj)).random_mac)) as *mut action_frame_random_mac)).wrapping_offset((i) as isize))).cookie_list)) as *mut qdf_list_s))).anchor)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut action_frame_cookie) }; action_cookie = __v; __v }; { let __v: *mut action_frame_cookie = { {
}
(((((((((*(action_cookie)).cookie_node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut action_frame_cookie) }; action_cookie_next = __v; __v } };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { { let __v: *mut action_frame_cookie = action_cookie_next; action_cookie = __v; __v }; { let __v: *mut action_frame_cookie = { {
}
(((((((((*(action_cookie_next)).cookie_node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut action_frame_cookie) }; action_cookie_next = __v; __v } }; }
                    if !((!((list_is_head((((((&raw mut (*(action_cookie)).cookie_node)) as *mut list_head)) as *const list_head), (((((&raw mut (*((((&raw mut ((*((((&raw mut (*(p2p_vdev_obj)).random_mac)) as *mut action_frame_random_mac)).wrapping_offset((i) as isize))).cookie_list)) as *mut qdf_list_s))).anchor)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                    qdf_list_remove_node((((&raw mut ((*((((&raw mut (*(p2p_vdev_obj)).random_mac)) as *mut action_frame_random_mac)).wrapping_offset((i) as isize))).cookie_list)) as *mut qdf_list_s), (((&raw mut (*(action_cookie)).cookie_node)) as *mut list_head));
                    __qdf_mem_free(((action_cookie) as *mut core::ffi::c_void));
                }
            }
            ((*((((&raw mut (*(p2p_vdev_obj)).random_mac)) as *mut action_frame_random_mac)).wrapping_offset((i) as isize))).in_use = ((0 as i32)) != 0;
            freq = ((*((((&raw mut (*(p2p_vdev_obj)).random_mac)) as *mut action_frame_random_mac)).wrapping_offset((i) as isize))).freq;
            qdf_mem_copy((((((&raw mut (addr))) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*((((&raw mut (*(p2p_vdev_obj)).random_mac)) as *mut action_frame_random_mac)).wrapping_offset((i) as isize))).addr)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
            qdf_spin_unlock((((&raw mut (*(p2p_vdev_obj)).random_mac_lock)) as *mut qdf_spinlock));
            qdf_mc_timer_stop((((&raw mut ((*((((&raw mut (*(p2p_vdev_obj)).random_mac)) as *mut action_frame_random_mac)).wrapping_offset((i) as isize))).clear_timer)) as *mut qdf_mc_timer_s));
            p2p_clear_mac_filter(wlan_vdev_get_psoc(vdev), ((wlan_vdev_get_id(vdev)) as u32), (((&raw mut (addr))) as *mut u8), freq);
            __qdf_trace_noop((((78 as i32)) as u32), ((b"random_mac:delall vdev %d freq %d addr %pM\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), freq, (((&raw mut (addr))) as *mut u8));
            qdf_spin_lock((((&raw mut (*(p2p_vdev_obj)).random_mac_lock)) as *mut qdf_spinlock), ((b"p2p_del_all_rand_mac_vdev\0".as_ptr()) as *const u8));
        }
    }
    qdf_spin_unlock((((&raw mut (*(p2p_vdev_obj)).random_mac_lock)) as *mut qdf_spinlock));
}

// source line 2663
unsafe extern "C" fn p2p_del_rand_mac_vdev_enum_handler(mut psoc: *mut wlan_objmgr_psoc, mut obj: *mut core::ffi::c_void, mut arg: *mut core::ffi::c_void) {
    let mut vdev: *mut wlan_objmgr_vdev = ((obj) as *mut wlan_objmgr_vdev);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: random_mac:invalid vdev\0".as_ptr()) as *const u8), ((b"p2p_del_rand_mac_vdev_enum_handler\0".as_ptr()) as *const u8));
        return;
    }
    if (!(p2p_is_vdev_support_rand_mac(vdev))) {
        return;
    }
    p2p_del_all_rand_mac_vdev(vdev);
}

// source line 2679
#[unsafe(no_mangle)]
pub unsafe extern "C" fn p2p_del_all_rand_mac_soc(mut soc: *mut wlan_objmgr_psoc) {
    if (!(!(soc).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: random_mac:soc object is NULL\0".as_ptr()) as *const u8), ((b"p2p_del_all_rand_mac_soc\0".as_ptr()) as *const u8));
        return;
    }
    wlan_objmgr_iterate_obj_list(soc, (((2 as i32)) as u32), Some(p2p_del_rand_mac_vdev_enum_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as u8), (((15 as i32)) as u32));
}

// source line 2703
unsafe extern "C" fn p2p_is_random_mac(mut soc: *mut wlan_objmgr_psoc, mut vdev_id: u32, mut mac: *mut u8) -> bool {
    let mut ret: bool = ((0 as i32)) != 0;
    let mut vdev: *mut wlan_objmgr_vdev = wlan_objmgr_get_vdev_by_id_from_psoc(soc, ((vdev_id) as u8), (((15 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        __qdf_trace_noop((((78 as i32)) as u32), ((b"random_mac:vdev is null\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if (qdf_mem_cmp(((wlan_vdev_mlme_get_macaddr(vdev)) as *const core::ffi::c_void), ((mac) as *const core::ffi::c_void), (((6 as i32)) as u64))) != 0 {
        ret = ((1 as i32)) != 0;
    }
    wlan_objmgr_vdev_release_ref(vdev, (((15 as i32)) as u32));
    return ret;
}

// source line 2722
unsafe extern "C" fn p2p_set_mac_filter_callback(mut result: bool, mut context: *mut core::ffi::c_void) {
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut r#priv: *mut random_mac_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut random_mac_priv);
    __qdf_trace_noop((((78 as i32)) as u32), ((b"random_mac:set random mac filter result %d\0".as_ptr()) as *const u8), ((result) as i32));
    request = osif_request_get(context);
    if (!(!(request).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: random_mac:invalid response\0".as_ptr()) as *const u8), ((b"p2p_set_mac_filter_callback\0".as_ptr()) as *const u8));
        return;
    }
    r#priv = ((osif_request_priv(request)) as *mut random_mac_priv);
    (*(r#priv)).result = result;
    osif_request_complete(request);
    osif_request_put(request);
}

// source line 2741
#[unsafe(no_mangle)]
pub unsafe extern "C" fn p2p_process_set_rand_mac_rsp(mut resp: *mut p2p_mac_filter_rsp) -> u32 {
    let mut soc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut p2p_vdev_obj: *mut p2p_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_vdev_priv_obj);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    if (((((!(!(resp).is_null()))) || ((!(!((*(resp)).p2p_soc_obj).is_null()))))) || ((!(!((*((*(resp)).p2p_soc_obj)).soc).is_null())))) {
        __qdf_trace_noop((((78 as i32)) as u32), ((b"random_mac:set_filter_req is null\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    __qdf_trace_noop((((78 as i32)) as u32), ((b"random_mac:process rsp on vdev %d status %d\0".as_ptr()) as *const u8), (*(resp)).vdev_id, (*(resp)).status);
    soc = (*((*(resp)).p2p_soc_obj)).soc;
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(soc, (((*(resp)).vdev_id) as u8), (((15 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        __qdf_trace_noop((((78 as i32)) as u32), ((b"random_mac:vdev is null vdev %d\0".as_ptr()) as *const u8), (*(resp)).vdev_id);
        return (((4 as i32)) as u32);
    }
    p2p_vdev_obj = ((wlan_objmgr_vdev_get_comp_private_obj(vdev, (((5 as i32)) as u32))) as *mut p2p_vdev_priv_obj);
    if (!(!(p2p_vdev_obj).is_null())) {
        wlan_objmgr_vdev_release_ref(vdev, (((15 as i32)) as u32));
        __qdf_trace_noop((((78 as i32)) as u32), ((b"random_mac:p2p_vdev_obj is null vdev %d\0".as_ptr()) as *const u8), (*(resp)).vdev_id);
        return (((4 as i32)) as u32);
    }
    if (!(!(((*(p2p_vdev_obj)).pending_req).soc).is_null())) {
        wlan_objmgr_vdev_release_ref(vdev, (((15 as i32)) as u32));
        __qdf_trace_noop((((78 as i32)) as u32), ((b"random_mac:no pending set req for vdev %d\0".as_ptr()) as *const u8), (*(resp)).vdev_id);
        return (((4 as i32)) as u32);
    }
    __qdf_trace_noop((((78 as i32)) as u32), ((b"random_mac:get pending req on vdev %d set %d mac filter %pM freq %d\0".as_ptr()) as *const u8), ((*(p2p_vdev_obj)).pending_req).vdev_id, ((((*(p2p_vdev_obj)).pending_req).set) as i32), (((&raw mut ((*(p2p_vdev_obj)).pending_req).mac)) as *mut u8), ((*(p2p_vdev_obj)).pending_req).freq);
    if (((*(p2p_vdev_obj)).pending_req).cb).is_some() {
        ((((*(p2p_vdev_obj)).pending_req).cb).unwrap_unchecked())((!((!(((*(resp)).status) != 0)))), ((*(p2p_vdev_obj)).pending_req).req_cookie);
    }
    qdf_mem_zero((((((&raw mut (*(p2p_vdev_obj)).pending_req)) as *mut p2p_set_mac_filter_req)) as *mut core::ffi::c_void), (((48u64)) as u32));
    wlan_objmgr_vdev_release_ref(vdev, (((15 as i32)) as u32));
    return (0 as u32);
}

// source line 2793
#[unsafe(no_mangle)]
pub unsafe extern "C" fn p2p_process_set_rand_mac(mut set_filter_req: *mut p2p_set_mac_filter_req) -> u32 {
    let mut soc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut p2p_ops: *mut wlan_lmac_if_p2p_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_p2p_tx_ops);
    let mut status: u32 = 0 as u32;
    let mut param: set_rx_mac_filter = core::mem::zeroed::<set_rx_mac_filter>();
    let mut p2p_vdev_obj: *mut p2p_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_vdev_priv_obj);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    '__lbl_get_vdev_failed: {
        '__lbl_get_p2p_obj_failed: {
            status = (((16 as i32)) as u32);
            if (((!(!(set_filter_req).is_null()))) || ((!(!((*(set_filter_req)).soc).is_null())))) {
                __qdf_trace_noop((((78 as i32)) as u32), ((b"random_mac:set_filter_req is null\0".as_ptr()) as *const u8));
                return (((4 as i32)) as u32);
            }
            __qdf_trace_noop((((78 as i32)) as u32), ((b"random_mac:vdev %d set %d mac filter %pM freq %d\0".as_ptr()) as *const u8), (*(set_filter_req)).vdev_id, (((*(set_filter_req)).set) as i32), (((&raw mut (*(set_filter_req)).mac)) as *mut u8), (*(set_filter_req)).freq);
            soc = (*(set_filter_req)).soc;
            vdev = wlan_objmgr_get_vdev_by_id_from_psoc(soc, (((*(set_filter_req)).vdev_id) as u8), (((15 as i32)) as u32));
            if (!(!(vdev).is_null())) {
                __qdf_trace_noop((((78 as i32)) as u32), ((b"random_mac:vdev is null vdev %d\0".as_ptr()) as *const u8), (*(set_filter_req)).vdev_id);
                break '__lbl_get_vdev_failed;
            }
            p2p_vdev_obj = ((wlan_objmgr_vdev_get_comp_private_obj(vdev, (((5 as i32)) as u32))) as *mut p2p_vdev_priv_obj);
            if (!(!(p2p_vdev_obj).is_null())) {
                __qdf_trace_noop((((78 as i32)) as u32), ((b"random_mac:p2p_vdev_obj is null vdev %d\0".as_ptr()) as *const u8), (*(set_filter_req)).vdev_id);
                break '__lbl_get_p2p_obj_failed;
            }
            if !(((*(p2p_vdev_obj)).pending_req).soc).is_null() {
                __qdf_trace_noop((((78 as i32)) as u32), ((b"random_mac:Busy on vdev %d set %d mac filter %pM freq %d\0".as_ptr()) as *const u8), ((*(p2p_vdev_obj)).pending_req).vdev_id, ((((*(p2p_vdev_obj)).pending_req).set) as i32), (((&raw mut ((*(p2p_vdev_obj)).pending_req).mac)) as *mut u8), ((*(p2p_vdev_obj)).pending_req).freq);
                break '__lbl_get_p2p_obj_failed;
            }
            p2p_ops = p2p_psoc_get_tx_ops(soc);
            if ((!(p2p_ops).is_null()) && (((*(p2p_ops)).set_mac_addr_rx_filter_cmd).is_some())) {
                qdf_mem_zero((((((&raw mut (param))) as *mut set_rx_mac_filter)) as *mut core::ffi::c_void), (((20u64)) as u32));
                (param).vdev_id = (*(set_filter_req)).vdev_id;
                qdf_mem_copy((((((&raw mut (param).mac)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(set_filter_req)).mac)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
                (param).freq = (*(set_filter_req)).freq;
                (param).set = (*(set_filter_req)).set;
                status = (((*(p2p_ops)).set_mac_addr_rx_filter_cmd).unwrap_unchecked())(soc, (((&raw mut (param))) as *mut set_rx_mac_filter));
                if ((((status) == ((0 as u32)))) && (((((*(set_filter_req)).set) as i32)) != 0)) {
                    qdf_mem_copy((((((&raw mut (*(p2p_vdev_obj)).pending_req)) as *mut p2p_set_mac_filter_req)) as *mut core::ffi::c_void), ((set_filter_req) as *const core::ffi::c_void), (((48u64)) as u32));
                }
                __qdf_trace_noop((((78 as i32)) as u32), ((b"random_mac:p2p set mac addr rx filter, status:%d\0".as_ptr()) as *const u8), status);
            }
        } // label: get_p2p_obj_failed
        wlan_objmgr_vdev_release_ref(vdev, (((15 as i32)) as u32));
    } // label: get_vdev_failed
    if ((((status) != ((0 as u32)))) && (((*(set_filter_req)).cb).is_some())) {
        (((*(set_filter_req)).cb).unwrap_unchecked())(((0 as i32)) != 0, (*(set_filter_req)).req_cookie);
    }
    return status;
    0 as u32
}

// source line 2878
unsafe extern "C" fn p2p_set_mac_filter(mut soc: *mut wlan_objmgr_psoc, mut vdev_id: u32, mut mac: *mut u8, mut freq: u32, mut set: bool, mut cb: Option<unsafe extern "C" fn(bool, *mut core::ffi::c_void)>, mut req_cookie: *mut core::ffi::c_void) -> u32 {
    let mut set_filter_req: *mut p2p_set_mac_filter_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_set_mac_filter_req);
    let mut msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut status: u32 = 0 as u32;
    __qdf_trace_noop((((78 as i32)) as u32), ((b"random_mac:vdev %d freq %d set %d %pM\0".as_ptr()) as *const u8), vdev_id, freq, ((set) as i32), mac);
    set_filter_req = ((__qdf_mem_malloc((48u64), ((b"p2p_set_mac_filter\0".as_ptr()) as *const u8), (((2889 as i32)) as u32))) as *mut p2p_set_mac_filter_req);
    if (!(!(set_filter_req).is_null())) {
        return (((2 as i32)) as u32);
    }
    (*(set_filter_req)).soc = soc;
    (*(set_filter_req)).vdev_id = vdev_id;
    (*(set_filter_req)).freq = freq;
    qdf_mem_copy((((((&raw mut (*(set_filter_req)).mac)) as *mut u8)) as *mut core::ffi::c_void), ((mac) as *const core::ffi::c_void), (((6 as i32)) as u32));
    (*(set_filter_req)).set = set;
    (*(set_filter_req)).cb = cb;
    (*(set_filter_req)).req_cookie = req_cookie;
    (msg).r#type = (((6 as i32)) as u16);
    (msg).bodyptr = ((set_filter_req) as *mut core::ffi::c_void);
    (msg).callback = Some(p2p_process_cmd);
    status = scheduler_post_message_debug((((78 as i32)) as u32), (((78 as i32)) as u32), (((72 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (2905 as i32), ((b"p2p_set_mac_filter\0".as_ptr()) as *const u8));
    if ((status) != ((0 as u32))) {
        __qdf_mem_free(((set_filter_req) as *mut core::ffi::c_void));
    }
    return status;
}

// source line 2913
#[unsafe(no_mangle)]
pub unsafe extern "C" fn p2p_clear_mac_filter(mut soc: *mut wlan_objmgr_psoc, mut vdev_id: u32, mut mac: *mut u8, mut freq: u32) -> u32 {
    return p2p_set_mac_filter(soc, vdev_id, mac, freq, ((0 as i32)) != 0, (Option::<unsafe extern "C" fn(bool, *mut core::ffi::c_void)>::None), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 2920
#[unsafe(no_mangle)]
pub unsafe extern "C" fn p2p_is_vdev_support_rand_mac(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut mode: u32 = wlan_vdev_mlme_get_opmode(vdev);
    if ((((((((mode) == ((0 as u32)))) || (((mode) == ((((2 as i32)) as u32)))))) || (((mode) == ((((7 as i32)) as u32)))))) || (((mode) == ((((16 as i32)) as u32))))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 2943
unsafe extern "C" fn p2p_is_vdev_support_rand_mac_by_id(mut soc: *mut wlan_objmgr_psoc, mut vdev_id: u32) -> bool {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut ret: bool = ((0 as i32)) != 0;
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(soc, ((vdev_id) as u8), (((15 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        return ((0 as i32)) != 0;
    }
    ret = p2p_is_vdev_support_rand_mac(vdev);
    wlan_objmgr_vdev_release_ref(vdev, (((15 as i32)) as u32));
    return ret;
}

// source line 2973
unsafe extern "C" fn p2p_set_rand_mac(mut soc: *mut wlan_objmgr_psoc, mut vdev_id: u32, mut mac: *mut u8, mut freq: u32, mut rnd_cookie: u64) -> bool {
    let mut ret: bool = ((0 as i32)) != 0;
    let mut err: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    static params: osif_request_params = unsafe { { let mut __init: osif_request_params = core::mem::zeroed();
__init.priv_size = (((1u64)) as u32);
__init.timeout_ms = (((1000 as i32)) as u32);
__init } };
    let mut req_cookie: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut r#priv: *mut random_mac_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut random_mac_priv);
    request = osif_request_alloc((((&raw const (params))) as *const osif_request_params));
    if (!(!(request).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Request allocation failure\0".as_ptr()) as *const u8), ((b"p2p_set_rand_mac\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    req_cookie = osif_request_cookie(request);
    status = p2p_set_mac_filter(soc, vdev_id, mac, freq, ((1 as i32)) != 0, Some(p2p_set_mac_filter_callback), req_cookie);
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: random_mac:set mac filter failure %d\0".as_ptr()) as *const u8), ((b"p2p_set_rand_mac\0".as_ptr()) as *const u8), status);
    } else {
        err = osif_request_wait_for_response(request);
        if (err) != 0 {
            qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: random_mac:timeout for set mac filter %d\0".as_ptr()) as *const u8), ((b"p2p_set_rand_mac\0".as_ptr()) as *const u8), err);
        } else {
            r#priv = ((osif_request_priv(request)) as *mut random_mac_priv);
            ret = (*(r#priv)).result;
            __qdf_trace_noop((((78 as i32)) as u32), ((b"random_mac:vdev %d freq %d result %d %pM rnd_cookie %llu\0".as_ptr()) as *const u8), vdev_id, freq, (((*(r#priv)).result) as i32), mac, rnd_cookie);
        }
    }
    osif_request_put(request);
    return ret;
}

// source line 3026
unsafe extern "C" fn p2p_mac_clear_timeout(mut context: *mut core::ffi::c_void) {
    let mut random_mac: *mut action_frame_random_mac = ((context) as *mut action_frame_random_mac);
    let mut p2p_vdev_obj: *mut p2p_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_vdev_priv_obj);
    let mut freq: u32 = 0 as u32;
    let mut addr: [u8; 6] = core::mem::zeroed::<[u8; 6]>();
    let mut vdev_id: u32 = 0 as u32;
    let mut p2p_dev_mac: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut is_p2p_go_running: bool = false;
    if (((!(!(random_mac).is_null()))) || ((!(!((*(random_mac)).p2p_vdev_obj).is_null())))) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid context for mac_clear timeout\0".as_ptr()) as *const u8), ((b"p2p_mac_clear_timeout\0".as_ptr()) as *const u8));
        return;
    }
    p2p_vdev_obj = (*(random_mac)).p2p_vdev_obj;
    if (((!(!(p2p_vdev_obj).is_null()))) || ((!(!((*(p2p_vdev_obj)).vdev).is_null())))) {
        return;
    }
    is_p2p_go_running = (policy_mgr_mode_specific_connection_count(wlan_vdev_get_psoc((*(p2p_vdev_obj)).vdev), (((3 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) != 0;
    qdf_spin_lock((((&raw mut (*(p2p_vdev_obj)).random_mac_lock)) as *mut qdf_spinlock), ((b"p2p_mac_clear_timeout\0".as_ptr()) as *const u8));
    if (((((((((p2p_is_sta_vdev_usage_allowed_for_p2p_dev(wlan_vdev_get_psoc((*(p2p_vdev_obj)).vdev))) as i32)) != 0) && ((((is_p2p_go_running) as i32)) != 0))) && ((!((wlan_mlme_get_p2p_device_mac_addr((*(p2p_vdev_obj)).vdev, (((&raw mut (p2p_dev_mac))) as *mut qdf_mac_addr))) != 0))))) && ((!((qdf_mem_cmp((((((&raw mut (p2p_dev_mac).bytes)) as *mut u8)) as *const core::ffi::c_void), (((((&raw mut (*(random_mac)).addr)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u64))) != 0)))) {
        __qdf_trace_noop((((78 as i32)) as u32), ((b"Skip random mac timeout as this address is used for P2P device on P2P-GO channel\0".as_ptr()) as *const u8));
        qdf_spin_unlock((((&raw mut (*(p2p_vdev_obj)).random_mac_lock)) as *mut qdf_spinlock));
        return;
    }
    delete_all_action_frame_cookie((((&raw mut (*(random_mac)).cookie_list)) as *mut qdf_list_s));
    (*(random_mac)).in_use = ((0 as i32)) != 0;
    freq = (*(random_mac)).freq;
    qdf_mem_copy((((((&raw mut (addr))) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(random_mac)).addr)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    qdf_spin_unlock((((&raw mut (*(p2p_vdev_obj)).random_mac_lock)) as *mut qdf_spinlock));
    vdev_id = ((wlan_vdev_get_id((*(p2p_vdev_obj)).vdev)) as u32);
    __qdf_trace_noop((((78 as i32)) as u32), ((b"random_mac:clear timeout vdev %d %pM freq %d\0".as_ptr()) as *const u8), vdev_id, (((&raw mut (addr))) as *mut u8), freq);
    p2p_clear_mac_filter(wlan_vdev_get_psoc((*(p2p_vdev_obj)).vdev), vdev_id, (((&raw mut (addr))) as *mut u8), freq);
}

// source line 3079
#[unsafe(no_mangle)]
pub unsafe extern "C" fn p2p_request_random_mac(mut soc: *mut wlan_objmgr_psoc, mut vdev_id: u32, mut mac: *mut u8, mut freq: u32, mut rnd_cookie: u64, mut duration: u32) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut p2p_vdev_obj: *mut p2p_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_vdev_priv_obj);
    status = p2p_add_random_mac(soc, vdev_id, mac, freq, rnd_cookie);
    if ((status) == ((((14 as i32)) as u32))) {
        return (0 as u32);
    } else {
        if ((status) != ((0 as u32))) {
            return status;
        }
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(soc, ((vdev_id) as u8), (((15 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        __qdf_trace_noop((((78 as i32)) as u32), ((b"vdev is null\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    p2p_vdev_obj = ((wlan_objmgr_vdev_get_comp_private_obj(vdev, (((5 as i32)) as u32))) as *mut p2p_vdev_priv_obj);
    if (!(!(p2p_vdev_obj).is_null())) {
        __qdf_trace_noop((((78 as i32)) as u32), ((b"random_mac:p2p vdev object is NULL\0".as_ptr()) as *const u8));
        wlan_objmgr_vdev_release_ref(vdev, (((15 as i32)) as u32));
        return (((4 as i32)) as u32);
    }
    if (!(p2p_set_rand_mac(soc, vdev_id, mac, freq, rnd_cookie))) {
        __qdf_trace_noop((((78 as i32)) as u32), ((b"random mac: failed to set rand mac address\0".as_ptr()) as *const u8));
        qdf_spin_lock((((&raw mut (*(p2p_vdev_obj)).random_mac_lock)) as *mut qdf_spinlock), ((b"p2p_request_random_mac\0".as_ptr()) as *const u8));
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
                if (!((qdf_mem_cmp((((((&raw mut ((*((((&raw mut (*(p2p_vdev_obj)).random_mac)) as *mut action_frame_random_mac)).wrapping_offset((i) as isize))).addr)) as *mut u8)) as *const core::ffi::c_void), ((mac) as *const core::ffi::c_void), (((6 as i32)) as u64))) != 0)) {
                    qdf_spin_unlock((((&raw mut (*(p2p_vdev_obj)).random_mac_lock)) as *mut qdf_spinlock));
                    p2p_mac_clear_timeout((((((((((&raw mut (*(p2p_vdev_obj)).random_mac)) as *mut action_frame_random_mac)).wrapping_offset((i) as isize))) as *mut action_frame_random_mac)) as *mut core::ffi::c_void));
                    status = (0 as u32);
                    qdf_spin_lock((((&raw mut (*(p2p_vdev_obj)).random_mac_lock)) as *mut qdf_spinlock), ((b"p2p_request_random_mac\0".as_ptr()) as *const u8));
                    break '__kf_loop_1;
                }
            }
        }
        qdf_spin_unlock((((&raw mut (*(p2p_vdev_obj)).random_mac_lock)) as *mut qdf_spinlock));
    }
    wlan_objmgr_vdev_release_ref(vdev, (((15 as i32)) as u32));
    return status;
}

// source line 3131
#[unsafe(no_mangle)]
pub unsafe extern "C" fn p2p_rand_mac_tx(mut pdev: *mut wlan_objmgr_pdev, mut tx_action: *mut tx_action_context) {
    let mut soc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut status: u32 = 0 as u32;
    let mut is_vdev_up: bool = false;
    let mut is_p2p_dev_frame: bool = false;
    if (((((!(!(tx_action).is_null()))) || ((!(!((*(tx_action)).p2p_soc_obj).is_null()))))) || ((!(!((*((*(tx_action)).p2p_soc_obj)).soc).is_null())))) {
        return;
    }
    soc = (*((*(tx_action)).p2p_soc_obj)).soc;
    vdev = wlan_objmgr_get_vdev_by_id_from_pdev(pdev, (((*(tx_action)).vdev_id) as u8), (((15 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null id:%d\0".as_ptr()) as *const u8), ((b"p2p_rand_mac_tx\0".as_ptr()) as *const u8), (*(tx_action)).vdev_id);
        return;
    }
    is_vdev_up = (((0 as u32)) == (wlan_vdev_is_up(vdev)));
    is_p2p_dev_frame = (((((*(tx_action)).opmode) == ((((7 as i32)) as u32)))) && ((((ucfg_p2p_is_sta_vdev_usage_allowed_for_p2p_dev(soc)) as i32)) != 0));
    if (((((((((((!((*(tx_action)).no_ack))) || ((((is_p2p_dev_frame) as i32)) != 0))) && (((*(tx_action)).chan_freq) != 0))) && ((((*(tx_action)).buf_len) > ((24 as i32)))))) && ((((p2p_is_vdev_support_rand_mac_by_id(soc, (((*(tx_action)).vdev_id) as u32))) as i32)) != 0))) && ((((((((p2p_is_random_mac(soc, (((*(tx_action)).vdev_id) as u32), (((((*(tx_action)).buf).wrapping_offset(((10 as i32)) as isize))) as *mut u8))) as i32)) != 0) || ((((is_p2p_dev_frame) as i32)) != 0))) || ((!(is_vdev_up)))))) {
        status = p2p_request_random_mac(soc, (((*(tx_action)).vdev_id) as u32), (((((*(tx_action)).buf).wrapping_offset(((10 as i32)) as isize))) as *mut u8), (*(tx_action)).chan_freq, (((*(tx_action)).id) as u64), (*(tx_action)).duration);
        if ((status) == ((0 as u32))) {
            (*(tx_action)).rand_mac_tx = ((1 as i32)) != 0;
        } else {
            (*(tx_action)).rand_mac_tx = ((0 as i32)) != 0;
        }
    }
    wlan_objmgr_vdev_release_ref(vdev, (((15 as i32)) as u32));
}

// source line 3182
#[unsafe(no_mangle)]
pub unsafe extern "C" fn p2p_rand_mac_tx_done(mut soc: *mut wlan_objmgr_psoc, mut tx_ctx: *mut tx_action_context) {
    if (((((!(!(tx_ctx).is_null()))) || ((!((*(tx_ctx)).rand_mac_tx))))) || ((!(!(soc).is_null())))) {
        return;
    }
    p2p_random_mac_handle_tx_done(soc, (((*(tx_ctx)).vdev_id) as u32), (((*(tx_ctx)).id) as u64), (*(tx_ctx)).duration);
}

// source line 3192
#[unsafe(no_mangle)]
pub unsafe extern "C" fn p2p_init_random_mac_vdev(mut p2p_vdev_obj: *mut p2p_vdev_priv_obj) {
    let mut i: i32 = 0 as i32;
    qdf_spinlock_create((((&raw mut (*(p2p_vdev_obj)).random_mac_lock)) as *mut qdf_spinlock), ((b"p2p_init_random_mac_vdev\0".as_ptr()) as *const u8), (3196 as i32));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            qdf_mem_zero((((((((((&raw mut (*(p2p_vdev_obj)).random_mac)) as *mut action_frame_random_mac)).wrapping_offset((i) as isize))) as *mut action_frame_random_mac)) as *mut core::ffi::c_void), (((192u64)) as u32));
            ((*((((&raw mut (*(p2p_vdev_obj)).random_mac)) as *mut action_frame_random_mac)).wrapping_offset((i) as isize))).in_use = ((0 as i32)) != 0;
            ((*((((&raw mut (*(p2p_vdev_obj)).random_mac)) as *mut action_frame_random_mac)).wrapping_offset((i) as isize))).p2p_vdev_obj = p2p_vdev_obj;
            qdf_list_create((((&raw mut ((*((((&raw mut (*(p2p_vdev_obj)).random_mac)) as *mut action_frame_random_mac)).wrapping_offset((i) as isize))).cookie_list)) as *mut qdf_list_s), (0 as u32));
            qdf_mc_timer_init((((&raw mut ((*((((&raw mut (*(p2p_vdev_obj)).random_mac)) as *mut action_frame_random_mac)).wrapping_offset((i) as isize))).clear_timer)) as *mut qdf_mc_timer_s), (0 as u32), Some(p2p_mac_clear_timeout), (((((((((&raw mut (*(p2p_vdev_obj)).random_mac)) as *mut action_frame_random_mac)).wrapping_offset((i) as isize))) as *mut action_frame_random_mac)) as *mut core::ffi::c_void));
        }
    }
}

// source line 3209
#[unsafe(no_mangle)]
pub unsafe extern "C" fn p2p_deinit_random_mac_vdev(mut p2p_vdev_obj: *mut p2p_vdev_priv_obj) {
    let mut i: i32 = 0 as i32;
    p2p_del_all_rand_mac_vdev((*(p2p_vdev_obj)).vdev);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            qdf_mc_timer_destroy((((&raw mut ((*((((&raw mut (*(p2p_vdev_obj)).random_mac)) as *mut action_frame_random_mac)).wrapping_offset((i) as isize))).clear_timer)) as *mut qdf_mc_timer_s));
            qdf_list_destroy((((&raw mut ((*((((&raw mut (*(p2p_vdev_obj)).random_mac)) as *mut action_frame_random_mac)).wrapping_offset((i) as isize))).cookie_list)) as *mut qdf_list_s));
        }
    }
    qdf_spinlock_destroy((((&raw mut (*(p2p_vdev_obj)).random_mac_lock)) as *mut qdf_spinlock));
}

// source line 3221
#[unsafe(no_mangle)]
pub unsafe extern "C" fn p2p_process_mgmt_tx(mut tx_ctx: *mut tx_action_context) -> u32 {
    let mut p2p_soc_obj: *mut p2p_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_soc_priv_obj);
    let mut curr_roc_ctx: *mut p2p_roc_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_roc_context);
    let mut mac_to: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut mode: u32 = 0 as u32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut status: u32 = 0 as u32;
    let mut is_vdev_connected: bool = false;
    let mut src_macaddr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut __ticks: u64 = 0 as u64;
    let mut rate_limited: bool = false;
    '__lbl_fail: {
        is_vdev_connected = ((0 as i32)) != 0;
        status = p2p_tx_context_check_valid(tx_ctx);
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid tx action context\0".as_ptr()) as *const u8), ((b"p2p_process_mgmt_tx\0".as_ptr()) as *const u8));
            if !(tx_ctx).is_null() {
                if !((*(tx_ctx)).buf).is_null() {
                    p2p_send_tx_conf(tx_ctx, ((0 as i32)) != 0);
                    __qdf_mem_free((((*(tx_ctx)).buf) as *mut core::ffi::c_void));
                }
                __qdf_mem_free(((tx_ctx) as *mut core::ffi::c_void));
            }
            return (((4 as i32)) as u32);
        }
        p2p_soc_obj = (*(tx_ctx)).p2p_soc_obj;
        __qdf_trace_noop((((78 as i32)) as u32), ((b"soc:%pK, tx_ctx:%pK, vdev_id:%d, scan_id:%d, roc_cookie:%llx, freq:%d, buf:%pK, len:%d, off_chan:%d, cck:%d, ack:%d, duration:%d\0".as_ptr()) as *const u8), (*(p2p_soc_obj)).soc, tx_ctx, (*(tx_ctx)).vdev_id, (*(tx_ctx)).scan_id, (*(tx_ctx)).roc_cookie, (*(tx_ctx)).chan_freq, (*(tx_ctx)).buf, (*(tx_ctx)).buf_len, (((*(tx_ctx)).off_chan) as i32), (((*(tx_ctx)).no_cck) as i32), (((*(tx_ctx)).no_ack) as i32), (*(tx_ctx)).duration);
        status = p2p_get_frame_info((*(tx_ctx)).buf, (((*(tx_ctx)).buf_len) as u32), (((&raw mut (*(tx_ctx)).frame_info)) as *mut p2p_frame_info));
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unsupported frame\0".as_ptr()) as *const u8), ((b"p2p_process_mgmt_tx\0".as_ptr()) as *const u8));
            status = (((4 as i32)) as u32);
            break '__lbl_fail;
        }
        mac_to = (((((*(tx_ctx)).buf).wrapping_offset(((4 as i32)) as isize))) as *mut u8);
        p2p_tx_update_connection_status(p2p_soc_obj, (((&raw mut (*(tx_ctx)).frame_info)) as *mut p2p_frame_info), mac_to);
        status = p2p_vdev_check_valid(tx_ctx);
        if ((status) != ((0 as u32))) {
            __qdf_trace_noop((((78 as i32)) as u32), ((b"invalid vdev or vdev mode\0".as_ptr()) as *const u8));
            status = (((4 as i32)) as u32);
            break '__lbl_fail;
        }
        if ((((((*(tx_ctx)).frame_info).sub_type) == ((((5 as i32)) as u32)))) && ((!((*(tx_ctx)).no_ack)))) {
            __qdf_trace_noop((((78 as i32)) as u32), ((b"Force set no ack to 1\0".as_ptr()) as *const u8));
            (*(tx_ctx)).no_ack = ((1 as i32)) != 0;
        }
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc((*(p2p_soc_obj)).soc, (((*(tx_ctx)).vdev_id) as u8), (((15 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null vdev object\0".as_ptr()) as *const u8), ((b"p2p_process_mgmt_tx\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        mode = wlan_vdev_mlme_get_opmode(vdev);
        if ((((mode) == ((0 as u32)))) && ((((*(tx_ctx)).opmode) != ((((7 as i32)) as u32))))) {
            is_vdev_connected = wlan_cm_is_vdev_connected(vdev);
        }
        wlan_objmgr_vdev_release_ref(vdev, (((15 as i32)) as u32));
        if (((!((*(tx_ctx)).off_chan))) || ((!(((*(tx_ctx)).chan_freq) != 0)))) {
            if (!(((*(tx_ctx)).chan_freq) != 0)) {
                p2p_check_and_update_channel(tx_ctx);
            }
            if (((((!(((*(tx_ctx)).chan_freq) != 0))) && (((mode) == ((0 as u32)))))) && ((!(is_vdev_connected)))) {
                __qdf_trace_noop((((78 as i32)) as u32), ((b"chan freq is zero, drop tx mgmt frame\0".as_ptr()) as *const u8));
                break '__lbl_fail;
            }
            status = p2p_execute_tx_action_frame(tx_ctx);
            if ((status) != ((0 as u32))) {
                { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: execute tx fail\0".as_ptr()) as *const u8), ((b"p2p_process_mgmt_tx\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                break '__lbl_fail;
            } else {
                return (0 as u32);
            }
        }
        curr_roc_ctx = p2p_find_current_roc_ctx(p2p_soc_obj);
        if ((!(curr_roc_ctx).is_null()) && ((((*(curr_roc_ctx)).chan_freq) == ((*(tx_ctx)).chan_freq)))) {
            if (((((*(curr_roc_ctx)).roc_state) == ((((1 as i32)) as u32)))) || ((((*(curr_roc_ctx)).roc_state) == ((((2 as i32)) as u32))))) {
                (*(tx_ctx)).roc_cookie = ((curr_roc_ctx) as u64);
                status = qdf_list_insert_back((((&raw mut (*(p2p_soc_obj)).tx_q_roc)) as *mut qdf_list_s), (((&raw mut (*(tx_ctx)).node)) as *mut list_head));
                if ((status) != ((0 as u32))) {
                    qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to insert off chan tx context to wait roc req queue\0".as_ptr()) as *const u8), ((b"p2p_process_mgmt_tx\0".as_ptr()) as *const u8));
                    break '__lbl_fail;
                } else {
                    return (0 as u32);
                }
            } else {
                if (((*(curr_roc_ctx)).roc_state) == ((((3 as i32)) as u32))) {
                    p2p_adjust_tx_wait(tx_ctx);
                    if (((*(curr_roc_ctx)).duration) < ((*(tx_ctx)).duration)) {
                        (*(curr_roc_ctx)).duration = (*(tx_ctx)).duration;
                    }
                    status = p2p_restart_roc_timer(curr_roc_ctx);
                    (*(curr_roc_ctx)).tx_ctx = ((tx_ctx) as *mut core::ffi::c_void);
                    if ((status) != ((0 as u32))) {
                        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: restart roc timer fail\0".as_ptr()) as *const u8), ((b"p2p_process_mgmt_tx\0".as_ptr()) as *const u8));
                        break '__lbl_fail;
                    }
                    status = p2p_execute_tx_action_frame(tx_ctx);
                    if ((status) != ((0 as u32))) {
                        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: execute tx fail\0".as_ptr()) as *const u8), ((b"p2p_process_mgmt_tx\0".as_ptr()) as *const u8));
                        break '__lbl_fail;
                    } else {
                        return (0 as u32);
                    }
                }
            }
        }
        curr_roc_ctx = p2p_find_roc_by_chan_freq(p2p_soc_obj, (*(tx_ctx)).chan_freq);
        if ((!(curr_roc_ctx).is_null()) && ((((*(curr_roc_ctx)).roc_state) == ((0 as u32))))) {
            (*(tx_ctx)).roc_cookie = ((curr_roc_ctx) as u64);
            status = qdf_list_insert_back((((&raw mut (*(p2p_soc_obj)).tx_q_roc)) as *mut qdf_list_s), (((&raw mut (*(tx_ctx)).node)) as *mut list_head));
            if ((status) != ((0 as u32))) {
                qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to insert off chan tx context to wait roc req queue\0".as_ptr()) as *const u8), ((b"p2p_process_mgmt_tx\0".as_ptr()) as *const u8));
                break '__lbl_fail;
            } else {
                return (0 as u32);
            }
        }
        if (!(((*(tx_ctx)).duration) != 0)) {
            (*(tx_ctx)).duration = (((200 as i32)) as u32);
            __qdf_trace_noop((((78 as i32)) as u32), ((b"use default wait %d\0".as_ptr()) as *const u8), (200 as i32));
        }
        src_macaddr = (((((*(tx_ctx)).buf).wrapping_offset(((10 as i32)) as isize))) as *mut u8);
        if ((!(curr_roc_ctx).is_null()) && (!(src_macaddr).is_null())) {
            qdf_mem_copy((((((&raw mut ((*(curr_roc_ctx)).tx_mgmt_mac_addr).bytes)) as *mut u8)) as *mut core::ffi::c_void), ((src_macaddr) as *const core::ffi::c_void), (((6 as i32)) as u32));
        }
        status = p2p_roc_req_for_tx_action(tx_ctx);
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to request roc before off chan tx\0".as_ptr()) as *const u8), ((b"p2p_process_mgmt_tx\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        return (0 as u32);
    } // label: fail
    p2p_send_tx_conf(tx_ctx, ((0 as i32)) != 0);
    qdf_idr_remove((((&raw mut (*(p2p_soc_obj)).p2p_idr)) as *mut __qdf_idr_s), (*(tx_ctx)).id);
    __qdf_mem_free((((*(tx_ctx)).buf) as *mut core::ffi::c_void));
    __qdf_mem_free(((tx_ctx) as *mut core::ffi::c_void));
    return status;
    0 as u32
}

// source line 3388
#[unsafe(no_mangle)]
pub unsafe extern "C" fn p2p_process_mgmt_tx_cancel(mut cancel_tx: *mut cancel_roc_context) -> u32 {
    let mut is_roc_q: bool = ((0 as i32)) != 0;
    let mut is_ack_q: bool = ((0 as i32)) != 0;
    let mut cur_tx_ctx: *mut tx_action_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tx_action_context);
    let mut cur_roc_ctx: *mut p2p_roc_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_roc_context);
    let mut cancel_roc: cancel_roc_context = core::mem::zeroed::<cancel_roc_context>();
    if (((!(!(cancel_tx).is_null()))) || ((!(((*(cancel_tx)).cookie) != 0)))) {
        qdf_trace_msg((((78 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: invalid cancel info\0".as_ptr()) as *const u8), ((b"p2p_process_mgmt_tx_cancel\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    cur_tx_ctx = p2p_find_tx_ctx((*(cancel_tx)).p2p_soc_obj, (*(cancel_tx)).cookie, (((&raw mut (is_roc_q))) as *mut bool), (((&raw mut (is_ack_q))) as *mut bool));
    if !(cur_tx_ctx).is_null() {
        if is_roc_q {
            (cancel_roc).p2p_soc_obj = (*(cancel_tx)).p2p_soc_obj;
            (cancel_roc).cookie = (*(cur_tx_ctx)).roc_cookie;
            p2p_remove_tx_context(cur_tx_ctx);
            return p2p_process_cancel_roc_req((((&raw mut (cancel_roc))) as *mut cancel_roc_context));
        }
        if is_ack_q {
            __qdf_trace_noop((((78 as i32)) as u32), ((b"Waiting for ack, cookie %llx\0".as_ptr()) as *const u8), (*(cancel_tx)).cookie);
        }
    } else {
        __qdf_trace_noop((((78 as i32)) as u32), ((b"Failed to find tx ctx by cookie, cookie %llx\0".as_ptr()) as *const u8), (*(cancel_tx)).cookie);
        cur_roc_ctx = p2p_find_roc_by_tx_ctx((*(cancel_tx)).p2p_soc_obj, (*(cancel_tx)).cookie);
        if !(cur_roc_ctx).is_null() {
            __qdf_trace_noop((((78 as i32)) as u32), ((b"tx ctx:%llx, roc:%pK\0".as_ptr()) as *const u8), (*(cancel_tx)).cookie, cur_roc_ctx);
            (cancel_roc).p2p_soc_obj = (*(cancel_tx)).p2p_soc_obj;
            (cancel_roc).cookie = ((cur_roc_ctx) as u64);
            return p2p_process_cancel_roc_req((((&raw mut (cancel_roc))) as *mut cancel_roc_context));
        }
        __qdf_trace_noop((((78 as i32)) as u32), ((b"Failed to find roc by tx ctx\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 3440
#[unsafe(no_mangle)]
pub unsafe extern "C" fn p2p_process_mgmt_tx_ack_cnf(mut tx_cnf_event: *mut p2p_tx_conf_event) -> u32 {
    let mut tx_cnf: p2p_tx_cnf = core::mem::zeroed::<p2p_tx_cnf>();
    let mut tx_ctx: *mut tx_action_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tx_action_context);
    let mut p2p_soc_obj: *mut p2p_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_soc_priv_obj);
    let mut start_param: *mut p2p_start_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_start_param);
    p2p_soc_obj = (*(tx_cnf_event)).p2p_soc_obj;
    if (((!(!(p2p_soc_obj).is_null()))) || ((!(!((*(p2p_soc_obj)).start_param).is_null())))) {
        qdf_nbuf_free((*(tx_cnf_event)).nbuf);
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid p2p soc object or start parameters\0".as_ptr()) as *const u8), ((b"p2p_process_mgmt_tx_ack_cnf\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    tx_ctx = p2p_find_tx_ctx_by_nbuf(p2p_soc_obj, (((*(tx_cnf_event)).nbuf) as *mut core::ffi::c_void));
    qdf_nbuf_free((*(tx_cnf_event)).nbuf);
    if (!(!(tx_ctx).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: can't find tx_ctx, tx ack comes late\0".as_ptr()) as *const u8), ((b"p2p_process_mgmt_tx_ack_cnf\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    p2p_disable_tx_timer(tx_ctx);
    (tx_cnf).vdev_id = (((*(tx_ctx)).vdev_id) as u32);
    (tx_cnf).action_cookie = (((*(tx_ctx)).id) as u64);
    (tx_cnf).buf = (*(tx_ctx)).buf;
    (tx_cnf).buf_len = (((*(tx_ctx)).buf_len) as u32);
    (tx_cnf).status = (*(tx_cnf_event)).status;
    (tx_cnf).opmode = (*(tx_ctx)).opmode;
    __qdf_trace_noop((((78 as i32)) as u32), ((b"soc:%pK, vdev_id:%d, action_cookie:%llx, len:%d, status:%d, buf:%pK\0".as_ptr()) as *const u8), (*(p2p_soc_obj)).soc, (tx_cnf).vdev_id, (tx_cnf).action_cookie, (tx_cnf).buf_len, (tx_cnf).status, (tx_cnf).buf);
    p2p_rand_mac_tx_done((*(p2p_soc_obj)).soc, tx_ctx);
    start_param = (*(p2p_soc_obj)).start_param;
    if ((*(start_param)).tx_cnf_cb).is_some() {
        (((*(start_param)).tx_cnf_cb).unwrap_unchecked())((*(start_param)).tx_cnf_cb_data, (((&raw mut (tx_cnf))) as *mut p2p_tx_cnf));
    } else {
        __qdf_trace_noop((((78 as i32)) as u32), ((b"Got tx conf, but no valid up layer callback\0".as_ptr()) as *const u8));
    }
    p2p_remove_tx_context(tx_ctx);
    return (0 as u32);
}

// source line 3495
#[unsafe(no_mangle)]
pub unsafe extern "C" fn p2p_process_rx_mgmt(mut rx_mgmt_event: *mut p2p_rx_mgmt_event) -> u32 {
    let mut rx_mgmt: *mut p2p_rx_mgmt_frame = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_rx_mgmt_frame);
    let mut p2p_soc_obj: *mut p2p_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_soc_priv_obj);
    let mut start_param: *mut p2p_start_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_start_param);
    let mut frame_info: p2p_frame_info = core::mem::zeroed::<p2p_frame_info>();
    let mut mac_from: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    p2p_soc_obj = (*(rx_mgmt_event)).p2p_soc_obj;
    rx_mgmt = (*(rx_mgmt_event)).rx_mgmt;
    if (((!(!(p2p_soc_obj).is_null()))) || ((!(!((*(p2p_soc_obj)).start_param).is_null())))) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid psoc object or start parameters\0".as_ptr()) as *const u8), ((b"p2p_process_rx_mgmt\0".as_ptr()) as *const u8));
        __qdf_mem_free(((rx_mgmt) as *mut core::ffi::c_void));
        return (((4 as i32)) as u32);
    }
    __qdf_trace_noop((((78 as i32)) as u32), ((b"soc:%pK, frame_len:%d, rx_freq:%d, vdev_id:%d, frm_type:%d, rx_rssi:%d, buf:%pK\0".as_ptr()) as *const u8), (*(p2p_soc_obj)).soc, (*(rx_mgmt)).frame_len, (*(rx_mgmt)).rx_freq, (*(rx_mgmt)).vdev_id, (*(rx_mgmt)).frm_type, (*(rx_mgmt)).rx_rssi, (((&raw mut (*(rx_mgmt)).buf)) as *mut u8));
    if (((*(rx_mgmt)).frm_type) == ((((31 as i32)) as u32))) {
        p2p_get_frame_info((((&raw mut (*(rx_mgmt)).buf)) as *mut u8), (*(rx_mgmt)).frame_len, (((&raw mut (frame_info))) as *mut p2p_frame_info));
        mac_from = (((((((&raw mut (*(rx_mgmt)).buf)) as *mut u8)).wrapping_offset(((10 as i32)) as isize))) as *mut u8);
        p2p_rx_update_connection_status(p2p_soc_obj, (((&raw mut (frame_info))) as *mut p2p_frame_info), mac_from);
        __qdf_trace_noop((((78 as i32)) as u32), ((b"action_sub_type %u, action_type %d\0".as_ptr()) as *const u8), (frame_info).public_action_type, (frame_info).action_type);
        if (((((frame_info).public_action_type) == ((((17 as i32)) as u32)))) && ((((frame_info).action_type) == ((((3 as i32)) as u32))))) {
            __qdf_trace_noop((((78 as i32)) as u32), ((b"non-p2p frame, drop it\0".as_ptr()) as *const u8));
            __qdf_mem_free(((rx_mgmt) as *mut core::ffi::c_void));
            return (0 as u32);
        } else {
            __qdf_trace_noop((((78 as i32)) as u32), ((b"p2p frame, extend roc accordingly\0".as_ptr()) as *const u8));
            p2p_extend_roc_timer(p2p_soc_obj, (((&raw mut (frame_info))) as *mut p2p_frame_info));
        }
        if (((((((frame_info).public_action_type) == ((0 as u32)))) && ((((wlan_reg_is_24ghz_ch_freq((*(rx_mgmt)).rx_freq)) as i32)) != 0))) && ((!((((((((*(rx_mgmt)).rx_freq) == ((((2412 as i32)) as u32)))) || ((((*(rx_mgmt)).rx_freq) == ((((2437 as i32)) as u32)))))) || ((((*(rx_mgmt)).rx_freq) == ((((2462 as i32)) as u32))))))))) {
            __qdf_trace_noop((((78 as i32)) as u32), ((b"Drop P2P Negotiation Req due to non-Social channel: %d\0".as_ptr()) as *const u8), (*(rx_mgmt)).rx_freq);
            __qdf_mem_free(((rx_mgmt) as *mut core::ffi::c_void));
            return (0 as u32);
        }
    }
    if (((*(rx_mgmt)).frm_type) == ((((28 as i32)) as u32))) {
        p2p_get_frame_info((((&raw mut (*(rx_mgmt)).buf)) as *mut u8), (*(rx_mgmt)).frame_len, (((&raw mut (frame_info))) as *mut p2p_frame_info));
    }
    start_param = (*(p2p_soc_obj)).start_param;
    if ((*(start_param)).rx_cb).is_some() {
        (((*(start_param)).rx_cb).unwrap_unchecked())((*(start_param)).rx_cb_data, rx_mgmt);
    } else {
        __qdf_trace_noop((((78 as i32)) as u32), ((b"rx mgmt, but no valid up layer callback\0".as_ptr()) as *const u8));
    }
    __qdf_mem_free(((rx_mgmt) as *mut core::ffi::c_void));
    return (0 as u32);
}

