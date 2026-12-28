// ===========================================================================
// LAYER 1: Module Core Logic — ipa_rm_peers_list
// Source: qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_rm_peers_list.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 20
unsafe extern "C" fn ipa_rm_peers_list_get_resource_index(mut resource_name: u32) -> i32 {
    let mut resource_index: i32 = ((1 as i32)).wrapping_neg();
    if ((((resource_name) < ((((22 as i32)) as u32)))) && (((((resource_name) & ((((1 as i32)) as u32)))) == ((0 as u32))))) {
        resource_index = ipa_rm_prod_index(resource_name);
    } else {
        if ((((resource_name) < ((((22 as i32)) as u32)))) && (((((resource_name) & ((((1 as i32)) as u32)))) == ((((1 as i32)) as u32))))) {
            resource_index = ipa_rm_cons_index(resource_name);
        }
    }
    return resource_index;
}

// source line 33
unsafe extern "C" fn ipa_rm_peers_list_check_index(mut index: i32, mut peers_list: *mut ipa_rm_peers_list) -> bool {
    return (!(((((index) > ((*(peers_list)).max_peers))) || (((index) < ((0 as i32)))))));
}

// source line 47
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_rm_peers_list_create(mut max_peers: i32, mut peers_list: *mut *mut ipa_rm_peers_list) -> i32 {
    let mut result: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_bail: {
        '__lbl_list_alloc_fail: {
            (*(peers_list)) = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((16u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((16u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_rm_peers_list);
            if (!(!((*(peers_list))).is_null())) {
                {
                    { {
}
_printk(((b"\x013ipa_rm %s:%d no mem\n\0".as_ptr()) as *const u8), ((b"ipa_rm_peers_list_create\0".as_ptr()) as *const u8), (54 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_rm %s:%d no mem\n\0".as_ptr()) as *const u8), ((b"ipa_rm_peers_list_create\0".as_ptr()) as *const u8), (54 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d no mem\n\0".as_ptr()) as *const u8), ((b"ipa_rm_peers_list_create\0".as_ptr()) as *const u8), (54 as i32));
                        }
                    }
                }
                result = ((12 as i32)).wrapping_neg();
                break '__lbl_bail;
            }
            (*((*(peers_list)))).max_peers = max_peers;
            (*((*(peers_list)))).peers = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((((((*((*(peers_list)))).max_peers) as u64)).wrapping_mul((16u64))), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((((((*((*(peers_list)))).max_peers) as u64)).wrapping_mul((16u64))), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut ipa_rm_resource_peer);
            if (!(!((*((*(peers_list)))).peers).is_null())) {
                {
                    { {
}
_printk(((b"\x013ipa_rm %s:%d no mem\n\0".as_ptr()) as *const u8), ((b"ipa_rm_peers_list_create\0".as_ptr()) as *const u8), (63 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_rm %s:%d no mem\n\0".as_ptr()) as *const u8), ((b"ipa_rm_peers_list_create\0".as_ptr()) as *const u8), (63 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d no mem\n\0".as_ptr()) as *const u8), ((b"ipa_rm_peers_list_create\0".as_ptr()) as *const u8), (63 as i32));
                        }
                    }
                }
                result = ((12 as i32)).wrapping_neg();
                break '__lbl_list_alloc_fail;
            }
            return (0 as i32);
        } // label: list_alloc_fail
        kfree((((*(peers_list))) as *const core::ffi::c_void));
        (*(peers_list)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_rm_peers_list);
    } // label: bail
    return result;
    0 as i32
}

// source line 83
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_rm_peers_list_delete(mut peers_list: *mut ipa_rm_peers_list) {
    if !(peers_list).is_null() {
        kfree((((*(peers_list)).peers) as *const core::ffi::c_void));
        kfree(((peers_list) as *const core::ffi::c_void));
    }
}

// source line 98
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_rm_peers_list_remove_peer(mut peers_list: *mut ipa_rm_peers_list, mut resource_name: u32) {
    if (!(!(peers_list).is_null())) {
        return;
    }
    ((*((*(peers_list)).peers).wrapping_offset((ipa_rm_peers_list_get_resource_index(resource_name)) as isize))).resource = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_rm_resource);
    ((*((*(peers_list)).peers).wrapping_offset((ipa_rm_peers_list_get_resource_index(resource_name)) as isize))).userspace_dep = ((0 as i32)) != 0;
    { let __lp = ((&raw mut (*(peers_list)).peers_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
}

// source line 119
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_rm_peers_list_add_peer(mut peers_list: *mut ipa_rm_peers_list, mut resource: *mut ipa_rm_resource, mut userspace_dep: bool) {
    if (((!(!(peers_list).is_null()))) || ((!(!(resource).is_null())))) {
        return;
    }
    ((*((*(peers_list)).peers).wrapping_offset((ipa_rm_peers_list_get_resource_index((*(resource)).name)) as isize))).resource = resource;
    ((*((*(peers_list)).peers).wrapping_offset((ipa_rm_peers_list_get_resource_index((*(resource)).name)) as isize))).userspace_dep = userspace_dep;
    { let __lp = ((&raw mut (*(peers_list)).peers_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
}

// source line 142
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_rm_peers_list_is_empty(mut peers_list: *mut ipa_rm_peers_list) -> bool {
    let mut result: bool = false;
    '__lbl_bail: {
        result = ((1 as i32)) != 0;
        if (!(!(peers_list).is_null())) {
            break '__lbl_bail;
        }
        if (((*(peers_list)).peers_count) > ((0 as i32))) {
            result = ((0 as i32)) != 0;
        }
    } // label: bail
    return result;
    false
}

// source line 163
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_rm_peers_list_has_last_peer(mut peers_list: *mut ipa_rm_peers_list) -> bool {
    let mut result: bool = false;
    '__lbl_bail: {
        result = ((0 as i32)) != 0;
        if (!(!(peers_list).is_null())) {
            break '__lbl_bail;
        }
        if (((*(peers_list)).peers_count) == ((1 as i32))) {
            result = ((1 as i32)) != 0;
        }
    } // label: bail
    return result;
    false
}

// source line 189
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_rm_peers_list_check_dependency(mut resource_peers: *mut ipa_rm_peers_list, mut resource_name: u32, mut depends_on_peers: *mut ipa_rm_peers_list, mut depends_on_name: u32, mut userspace_dep: *mut bool) -> bool {
    let mut result: bool = ((0 as i32)) != 0;
    let mut resource_index: i32 = 0 as i32;
    let mut peer_ptr: *mut ipa_rm_resource_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_rm_resource_peer);
    if (((((!(!(resource_peers).is_null()))) || ((!(!(depends_on_peers).is_null()))))) || ((!(!(userspace_dep).is_null())))) {
        return result;
    }
    resource_index = ipa_rm_peers_list_get_resource_index(depends_on_name);
    peer_ptr = (((((*(resource_peers)).peers).wrapping_offset((resource_index) as isize))) as *mut ipa_rm_resource_peer);
    if (((*(peer_ptr)).resource) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_rm_resource))) {
        result = ((1 as i32)) != 0;
        (*(userspace_dep)) = (*(peer_ptr)).userspace_dep;
    }
    resource_index = ipa_rm_peers_list_get_resource_index(resource_name);
    peer_ptr = (((((*(depends_on_peers)).peers).wrapping_offset((resource_index) as isize))) as *mut ipa_rm_resource_peer);
    if (((*(peer_ptr)).resource) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_rm_resource))) {
        result = ((1 as i32)) != 0;
        (*(userspace_dep)) = (*(peer_ptr)).userspace_dep;
    }
    return result;
}

// source line 228
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_rm_peers_list_get_resource(mut resource_index: i32, mut resource_peers: *mut ipa_rm_peers_list) -> *mut ipa_rm_resource {
    let mut result: *mut ipa_rm_resource = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_rm_resource);
    '__lbl_bail: {
        result = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_rm_resource);
        if (!(ipa_rm_peers_list_check_index(resource_index, resource_peers))) {
            break '__lbl_bail;
        }
        result = ((*((*(resource_peers)).peers).wrapping_offset((resource_index) as isize))).resource;
    } // label: bail
    return result;
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_rm_resource)
}

// source line 249
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_rm_peers_list_get_userspace_dep(mut resource_index: i32, mut resource_peers: *mut ipa_rm_peers_list) -> bool {
    let mut result: bool = false;
    '__lbl_bail: {
        result = ((0 as i32)) != 0;
        if (!(ipa_rm_peers_list_check_index(resource_index, resource_peers))) {
            break '__lbl_bail;
        }
        result = ((*((*(resource_peers)).peers).wrapping_offset((resource_index) as isize))).userspace_dep;
    } // label: bail
    return result;
    false
}

// source line 269
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_rm_peers_list_get_size(mut peers_list: *mut ipa_rm_peers_list) -> i32 {
    return (*(peers_list)).max_peers;
}

