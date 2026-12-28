// ===========================================================================
// LAYER 1: Module Core Logic — ipa_rm_dependency_graph
// Source: qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_rm_dependency_graph.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 10
unsafe extern "C" fn ipa_rm_dep_get_index(mut resource_name: u32) -> i32 {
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

// source line 28
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_rm_dep_graph_create(mut dep_graph: *mut *mut ipa_rm_dep_graph) -> i32 {
    let mut result: i32 = (0 as i32);
    (*(dep_graph)) = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((176u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((176u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_rm_dep_graph);
    if (!(!((*(dep_graph))).is_null())) {
        result = ((12 as i32)).wrapping_neg();
    }
    return result;
}

// source line 44
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_rm_dep_graph_delete(mut graph: *mut ipa_rm_dep_graph) {
    let mut resource_index: i32 = 0 as i32;
    if (!(!(graph).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa_rm %s:%d invalid params\n\0".as_ptr()) as *const u8), ((b"ipa_rm_dep_graph_delete\0".as_ptr()) as *const u8), (49 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_rm %s:%d invalid params\n\0".as_ptr()) as *const u8), ((b"ipa_rm_dep_graph_delete\0".as_ptr()) as *const u8), (49 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d invalid params\n\0".as_ptr()) as *const u8), ((b"ipa_rm_dep_graph_delete\0".as_ptr()) as *const u8), (49 as i32));
                }
            }
        }
        return;
    }
    {
        resource_index = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = resource_index; let __nv = (__old).wrapping_add(1); resource_index = __nv; __old }; }
            if !(((resource_index) < ((22 as i32)))) { break '__kf_loop_1; }
            kfree((((*((((&raw mut (*(graph)).resource_table)) as *mut *mut ipa_rm_resource)).wrapping_offset((resource_index) as isize))) as *const core::ffi::c_void));
        }
    }
    memset((((((&raw mut (*(graph)).resource_table)) as *mut *mut ipa_rm_resource)) as *mut core::ffi::c_void), (0 as i32), (176u64));
}

// source line 67
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_rm_dep_graph_get_resource(mut graph: *mut ipa_rm_dep_graph, mut resource_name: u32, mut resource: *mut *mut ipa_rm_resource) -> i32 {
    let mut result: i32 = 0 as i32;
    let mut resource_index: i32 = 0 as i32;
    '__lbl_bail: {
        if (!(!(graph).is_null())) {
            result = ((22 as i32)).wrapping_neg();
            break '__lbl_bail;
        }
        resource_index = ipa_rm_dep_get_index(resource_name);
        if ((resource_index) == (((1 as i32)).wrapping_neg())) {
            result = ((22 as i32)).wrapping_neg();
            break '__lbl_bail;
        }
        (*(resource)) = (*((((&raw mut (*(graph)).resource_table)) as *mut *mut ipa_rm_resource)).wrapping_offset((resource_index) as isize));
        if (!(!((*(resource))).is_null())) {
            result = ((22 as i32)).wrapping_neg();
            break '__lbl_bail;
        }
        result = (0 as i32);
    } // label: bail
    return result;
    0 as i32
}

// source line 101
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_rm_dep_graph_add(mut graph: *mut ipa_rm_dep_graph, mut resource: *mut ipa_rm_resource) -> i32 {
    let mut result: i32 = 0 as i32;
    let mut resource_index: i32 = 0 as i32;
    '__lbl_bail: {
        result = (0 as i32);
        if (((!(!(graph).is_null()))) || ((!(!(resource).is_null())))) {
            result = ((22 as i32)).wrapping_neg();
            break '__lbl_bail;
        }
        resource_index = ipa_rm_dep_get_index((*(resource)).name);
        if ((resource_index) == (((1 as i32)).wrapping_neg())) {
            result = ((22 as i32)).wrapping_neg();
            break '__lbl_bail;
        }
        (*((((&raw mut (*(graph)).resource_table)) as *mut *mut ipa_rm_resource)).wrapping_offset((resource_index) as isize)) = resource;
    } // label: bail
    return result;
    0 as i32
}

// source line 128
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_rm_dep_graph_remove(mut graph: *mut ipa_rm_dep_graph, mut resource_name: u32) -> i32 {
    if (!(!(graph).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    (*((((&raw mut (*(graph)).resource_table)) as *mut *mut ipa_rm_resource)).wrapping_offset((resource_name) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_rm_resource);
    return (0 as i32);
}

// source line 148
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_rm_dep_graph_add_dependency(mut graph: *mut ipa_rm_dep_graph, mut resource_name: u32, mut depends_on_name: u32, mut userspace_dep: bool) -> i32 {
    let mut dependent: *mut ipa_rm_resource = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_rm_resource);
    let mut dependency: *mut ipa_rm_resource = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_rm_resource);
    let mut result: i32 = 0 as i32;
    '__lbl_bail: {
        dependent = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_rm_resource);
        dependency = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_rm_resource);
        if (((((!(!(graph).is_null()))) || ((!(((((resource_name) < ((((22 as i32)) as u32)))) && (((((resource_name) & ((((1 as i32)) as u32)))) == ((0 as u32)))))))))) || ((!(((((depends_on_name) < ((((22 as i32)) as u32)))) && (((((depends_on_name) & ((((1 as i32)) as u32)))) == ((((1 as i32)) as u32))))))))) {
            {
                { {
}
_printk(((b"\x013ipa_rm %s:%d invalid params\n\0".as_ptr()) as *const u8), ((b"ipa_rm_dep_graph_add_dependency\0".as_ptr()) as *const u8), (160 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_rm %s:%d invalid params\n\0".as_ptr()) as *const u8), ((b"ipa_rm_dep_graph_add_dependency\0".as_ptr()) as *const u8), (160 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d invalid params\n\0".as_ptr()) as *const u8), ((b"ipa_rm_dep_graph_add_dependency\0".as_ptr()) as *const u8), (160 as i32));
                    }
                }
            }
            result = ((22 as i32)).wrapping_neg();
            break '__lbl_bail;
        }
        if (ipa_rm_dep_graph_get_resource(graph, resource_name, (((&raw mut (dependent))) as *mut *mut ipa_rm_resource))) != 0 {
            {
                { {
}
_printk(((b"\x013ipa_rm %s:%d %s does not exist\n\0".as_ptr()) as *const u8), ((b"ipa_rm_dep_graph_add_dependency\0".as_ptr()) as *const u8), (168 as i32), ipa_rm_resource_str(resource_name)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_rm %s:%d %s does not exist\n\0".as_ptr()) as *const u8), ((b"ipa_rm_dep_graph_add_dependency\0".as_ptr()) as *const u8), (168 as i32), ipa_rm_resource_str(resource_name));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d %s does not exist\n\0".as_ptr()) as *const u8), ((b"ipa_rm_dep_graph_add_dependency\0".as_ptr()) as *const u8), (168 as i32), ipa_rm_resource_str(resource_name));
                    }
                }
            }
            result = ((22 as i32)).wrapping_neg();
            break '__lbl_bail;
        }
        if (ipa_rm_dep_graph_get_resource(graph, depends_on_name, (((&raw mut (dependency))) as *mut *mut ipa_rm_resource))) != 0 {
            {
                { {
}
_printk(((b"\x013ipa_rm %s:%d %s does not exist\n\0".as_ptr()) as *const u8), ((b"ipa_rm_dep_graph_add_dependency\0".as_ptr()) as *const u8), (176 as i32), ipa_rm_resource_str(depends_on_name)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_rm %s:%d %s does not exist\n\0".as_ptr()) as *const u8), ((b"ipa_rm_dep_graph_add_dependency\0".as_ptr()) as *const u8), (176 as i32), ipa_rm_resource_str(depends_on_name));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d %s does not exist\n\0".as_ptr()) as *const u8), ((b"ipa_rm_dep_graph_add_dependency\0".as_ptr()) as *const u8), (176 as i32), ipa_rm_resource_str(depends_on_name));
                    }
                }
            }
            result = ((22 as i32)).wrapping_neg();
            break '__lbl_bail;
        }
        result = ipa_rm_resource_add_dependency(dependent, dependency, userspace_dep);
    } // label: bail
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_rm %s:%d EXIT with %d\n\0".as_ptr()) as *const u8), ((b"ipa_rm_dep_graph_add_dependency\0".as_ptr()) as *const u8), (183 as i32), result);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d EXIT with %d\n\0".as_ptr()) as *const u8), ((b"ipa_rm_dep_graph_add_dependency\0".as_ptr()) as *const u8), (183 as i32), result);
            }
        }
    }
    return result;
    0 as i32
}

// source line 199
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_rm_dep_graph_delete_dependency(mut graph: *mut ipa_rm_dep_graph, mut resource_name: u32, mut depends_on_name: u32, mut userspace_dep: bool) -> i32 {
    let mut dependent: *mut ipa_rm_resource = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_rm_resource);
    let mut dependency: *mut ipa_rm_resource = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_rm_resource);
    let mut result: i32 = 0 as i32;
    '__lbl_bail: {
        dependent = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_rm_resource);
        dependency = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_rm_resource);
        if (((((!(!(graph).is_null()))) || ((!(((((resource_name) < ((((22 as i32)) as u32)))) && (((((resource_name) & ((((1 as i32)) as u32)))) == ((0 as u32)))))))))) || ((!(((((depends_on_name) < ((((22 as i32)) as u32)))) && (((((depends_on_name) & ((((1 as i32)) as u32)))) == ((((1 as i32)) as u32))))))))) {
            {
                { {
}
_printk(((b"\x013ipa_rm %s:%d invalid params\n\0".as_ptr()) as *const u8), ((b"ipa_rm_dep_graph_delete_dependency\0".as_ptr()) as *const u8), (211 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_rm %s:%d invalid params\n\0".as_ptr()) as *const u8), ((b"ipa_rm_dep_graph_delete_dependency\0".as_ptr()) as *const u8), (211 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d invalid params\n\0".as_ptr()) as *const u8), ((b"ipa_rm_dep_graph_delete_dependency\0".as_ptr()) as *const u8), (211 as i32));
                    }
                }
            }
            result = ((22 as i32)).wrapping_neg();
            break '__lbl_bail;
        }
        if (ipa_rm_dep_graph_get_resource(graph, resource_name, (((&raw mut (dependent))) as *mut *mut ipa_rm_resource))) != 0 {
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_rm %s:%d %s does not exist\n\0".as_ptr()) as *const u8), ((b"ipa_rm_dep_graph_delete_dependency\0".as_ptr()) as *const u8), (220 as i32), ipa_rm_resource_str(resource_name));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d %s does not exist\n\0".as_ptr()) as *const u8), ((b"ipa_rm_dep_graph_delete_dependency\0".as_ptr()) as *const u8), (220 as i32), ipa_rm_resource_str(resource_name));
                    }
                }
            }
            result = ((22 as i32)).wrapping_neg();
            break '__lbl_bail;
        }
        if (ipa_rm_dep_graph_get_resource(graph, depends_on_name, (((&raw mut (dependency))) as *mut *mut ipa_rm_resource))) != 0 {
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_rm %s:%d %s does not exist\n\0".as_ptr()) as *const u8), ((b"ipa_rm_dep_graph_delete_dependency\0".as_ptr()) as *const u8), (229 as i32), ipa_rm_resource_str(depends_on_name));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d %s does not exist\n\0".as_ptr()) as *const u8), ((b"ipa_rm_dep_graph_delete_dependency\0".as_ptr()) as *const u8), (229 as i32), ipa_rm_resource_str(depends_on_name));
                    }
                }
            }
            result = ((22 as i32)).wrapping_neg();
            break '__lbl_bail;
        }
        result = ipa_rm_resource_delete_dependency(dependent, dependency, userspace_dep);
    } // label: bail
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_rm %s:%d EXIT with %d\n\0".as_ptr()) as *const u8), ((b"ipa_rm_dep_graph_delete_dependency\0".as_ptr()) as *const u8), (237 as i32), result);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d EXIT with %d\n\0".as_ptr()) as *const u8), ((b"ipa_rm_dep_graph_delete_dependency\0".as_ptr()) as *const u8), (237 as i32), result);
            }
        }
    }
    return result;
    0 as i32
}

