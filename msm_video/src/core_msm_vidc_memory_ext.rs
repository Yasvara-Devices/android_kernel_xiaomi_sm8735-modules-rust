// ===========================================================================
// LAYER 1: Module Core Logic — msm_vidc_memory_ext
// Source: qcom/opensource/video-driver/driver/vidc/src/msm_vidc_memory_ext.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_msm_video_t32_trace_msm_vidc_dma_buffer"]
    fn trace_msm_vidc_dma_buffer(buffer_op: *const u8, dmabuf: *mut core::ffi::c_void, size: u8, kvaddr: *mut core::ffi::c_void, buf_name: *const u8, secure: u8, region: u32);
}

// source line 20
unsafe extern "C" fn is_non_secure_buffer(mut dmabuf: *mut dma_buf) -> bool {
    return mem_buf_dma_buf_exclusive_owner(dmabuf);
}

// source line 25
unsafe extern "C" fn msm_vidc_dma_buf_attach_ext(mut core: *mut msm_vidc_core, mut dbuf: *mut dma_buf, mut dev: *mut device) -> *mut dma_buf_attachment {
    let mut rc: i32 = (0 as i32);
    let mut attach: *mut dma_buf_attachment = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf_attachment);
    let mut cb: *mut context_bank_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut context_bank_info);
    if (((!(!(dbuf).is_null()))) || ((!(!(dev).is_null())))) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_dma_buf_attach_ext\0".as_ptr()) as *const u8)) };
            }
        }
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf_attachment);
    }
    cb = msm_vidc_get_context_bank_for_device(core, dev);
    if (!(!(cb).is_null())) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: Failed to get context bank device for %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_dma_buf_attach_ext\0".as_ptr()) as *const u8), dev_name(((dev) as *const device))) };
            }
        }
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf_attachment);
    }
    if (((((*(cb)).region) == ((((1 as i32)) as u32)))) || ((((*(cb)).region) == ((((2 as i32)) as u32))))) {
        if (!(is_non_secure_buffer(dbuf))) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: secure buffer mapping to non-secure region %d not allowed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_dma_buf_attach_ext\0".as_ptr()) as *const u8), (*(cb)).region) };
                }
            }
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf_attachment);
        }
    } else {
        if is_non_secure_buffer(dbuf) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: non-secure buffer mapping to secure region %d not allowed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_dma_buf_attach_ext\0".as_ptr()) as *const u8), (*(cb)).region) };
                }
            }
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf_attachment);
        }
    }
    attach = dma_buf_attach(dbuf, dev);
    if IS_ERR_OR_NULL(((attach) as *const core::ffi::c_void)) {
        rc = (((if (__kforge_ptr_err(((attach) as *const core::ffi::c_void))) != 0 { __kforge_ptr_err(((attach) as *const core::ffi::c_void)) } else { ((((1 as i32)).wrapping_neg()) as i64) })) as i32);
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Failed to attach dmabuf, error %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), rc) };
            }
        }
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf_attachment);
    }
    { let __lp = ((&raw mut (*(attach)).dma_map_attrs)) as *mut u64; let __old = *__lp; let __nv = (__old | ((32 as u64))); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(attach)).dma_map_attrs)) as *mut u64; let __old = *__lp; let __nv = (__old | ((131072 as u64))); *__lp = __nv; __nv };
    if is_sys_cache_present(core) {
        { let __lp = ((&raw mut (*(attach)).dma_map_attrs)) as *mut u64; let __old = *__lp; let __nv = (__old | ((0 as u64))); *__lp = __nv; __nv };
    }
    return attach;
}

// source line 82
unsafe extern "C" fn msm_vidc_memory_free_ext(mut core: *mut msm_vidc_core, mut mem: *mut msm_vidc_mem) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (((!(!(mem).is_null()))) || ((!(!((*(mem)).dmabuf).is_null())))) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_memory_free_ext\0".as_ptr()) as *const u8)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: dmabuf %pK, size %d, kvaddr %pK, buffer_type %s, secure %d, region %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_memory_free_ext\0".as_ptr()) as *const u8), (*(mem)).dmabuf, (*(mem)).size, (*(mem)).kvaddr, buf_name((*(mem)).r#type), ((msm_vidc_mem::__bf_get_secure(((mem) as *const msm_vidc_mem))) as i32), (*(mem)).region) };
        }
    }
    trace_msm_vidc_dma_buffer(((b"FREE\0".as_ptr()) as *const u8), (((*(mem)).dmabuf) as *mut core::ffi::c_void), (((*(mem)).size) as u8), (*(mem)).kvaddr, buf_name((*(mem)).r#type), msm_vidc_mem::__bf_get_secure(((mem) as *const msm_vidc_mem)), (*(mem)).region);
    if !((*(mem)).kvaddr).is_null() {
        dma_buf_vunmap_unlocked((*(mem)).dmabuf, (((&raw mut (*(mem)).dmabuf_map)) as *mut iosys_map));
        (*(mem)).kvaddr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        dma_buf_end_cpu_access((*(mem)).dmabuf, (0 as u32));
    }
    if !((*(mem)).dmabuf).is_null() {
        dma_heap_buffer_free((*(mem)).dmabuf);
        (*(mem)).dmabuf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
    }
    return rc;
}

// source line 119
unsafe extern "C" fn msm_vidc_memory_alloc_ext(mut core: *mut msm_vidc_core, mut mem: *mut msm_vidc_mem) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut size: i32 = 0 as i32;
    let mut heap: *mut dma_heap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_heap);
    let mut heap_name: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut lend_arg: mem_buf_lend_kernel_arg = core::mem::zeroed::<mem_buf_lend_kernel_arg>();
    let mut vmids: [i32; 1] = core::mem::zeroed::<[i32; 1]>();
    let mut perms: [i32; 1] = core::mem::zeroed::<[i32; 1]>();
    '__lbl_error: {
        rc = (0 as i32);
        size = (0 as i32);
        heap_name = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        if (!(!(mem).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_memory_alloc_ext\0".as_ptr()) as *const u8)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        size = (((((((*(mem)).size).wrapping_add((4095 as u32)))) & ((!((4095 as u32)))))) as i32);
        if (msm_vidc_mem::__bf_get_secure(((mem) as *const msm_vidc_mem))) != 0 {
            match (((*(mem)).region) as i128) {
                3 => '__kf_sw_1: {
                    heap_name = ((b"qcom,secure-pixel\0".as_ptr()) as *mut u8);
                    break '__kf_sw_1;
                },
                4 => '__kf_sw_1: {
                    heap_name = ((b"qcom,secure-non-pixel\0".as_ptr()) as *mut u8);
                    break '__kf_sw_1;
                },
                5 => '__kf_sw_1: {
                    heap_name = ((b"qcom,system\0".as_ptr()) as *mut u8);
                    break '__kf_sw_1;
                },
                _ => '__kf_sw_1: {
                    {
                        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: invalid secure region : %#x\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), (*(mem)).region) };
                        }
                    }
                    return ((22 as i32)).wrapping_neg();
                },
            }
        } else {
            heap_name = ((b"qcom,system\0".as_ptr()) as *mut u8);
        }
        heap = dma_heap_find(((heap_name) as *const u8));
        if IS_ERR_OR_NULL(((heap) as *const core::ffi::c_void)) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: dma heap %s find failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_memory_alloc_ext\0".as_ptr()) as *const u8), heap_name) };
                }
            }
            heap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_heap);
            rc = ((12 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        (*(mem)).dmabuf = dma_heap_buffer_alloc(heap, ((size) as u64), (0 as u32), (0 as u64));
        if IS_ERR_OR_NULL((((*(mem)).dmabuf) as *const core::ffi::c_void)) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: dma heap %s alloc failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_memory_alloc_ext\0".as_ptr()) as *const u8), heap_name) };
                }
            }
            (*(mem)).dmabuf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
            rc = ((12 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        if (((((msm_vidc_mem::__bf_get_secure(((mem) as *const msm_vidc_mem))) as i32)) != 0) && ((((*(mem)).r#type) == ((((7 as i32)) as u32))))) {
            (*((((&raw mut (vmids))) as *mut i32)).wrapping_offset(((0 as i32)) as isize)) = (9 as i32);
            (*((((&raw mut (perms))) as *mut i32)).wrapping_offset(((0 as i32)) as isize)) = (6 as i32);
            (lend_arg).nr_acl_entries = (((1 as u64)) as u32);
            (lend_arg).vmids = (((&raw mut (vmids))) as *mut i32);
            (lend_arg).perms = (((&raw mut (perms))) as *mut i32);
            rc = mem_buf_lend((*(mem)).dmabuf, (((&raw mut (lend_arg))) as *mut mem_buf_lend_kernel_arg));
            if (rc) != 0 {
                {
                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: BIN dmabuf %pK LEND failed, rc %d heap %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_memory_alloc_ext\0".as_ptr()) as *const u8), (*(mem)).dmabuf, rc, heap_name) };
                    }
                }
                break '__lbl_error;
            }
        }
        if (msm_vidc_mem::__bf_get_map_kernel(((mem) as *const msm_vidc_mem))) != 0 {
            dma_buf_begin_cpu_access((*(mem)).dmabuf, (0 as u32));
            rc = dma_buf_vmap_unlocked((*(mem)).dmabuf, (((&raw mut (*(mem)).dmabuf_map)) as *mut iosys_map));
            if (rc) != 0 {
                {
                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: kernel map failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_memory_alloc_ext\0".as_ptr()) as *const u8)) };
                    }
                }
                rc = ((5 as i32)).wrapping_neg();
                break '__lbl_error;
            }
            (*(mem)).kvaddr = ((*(mem)).dmabuf_map).vaddr;
        }
        {
            if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: dmabuf %pK, size %d, kvaddr %pK, buffer_type %s, secure %d, region %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_memory_alloc_ext\0".as_ptr()) as *const u8), (*(mem)).dmabuf, (*(mem)).size, (*(mem)).kvaddr, buf_name((*(mem)).r#type), ((msm_vidc_mem::__bf_get_secure(((mem) as *const msm_vidc_mem))) as i32), (*(mem)).region) };
            }
        }
        trace_msm_vidc_dma_buffer(((b"ALLOC\0".as_ptr()) as *const u8), (((*(mem)).dmabuf) as *mut core::ffi::c_void), (((*(mem)).size) as u8), (*(mem)).kvaddr, buf_name((*(mem)).r#type), msm_vidc_mem::__bf_get_secure(((mem) as *const msm_vidc_mem)), (*(mem)).region);
        return (0 as i32);
    } // label: error
    msm_vidc_memory_free_ext(core, mem);
    return rc;
    0 as i32
}

// source line 235
unsafe extern "C" fn msm_vidc_memory_map_ext(mut core: *mut msm_vidc_core, mut mem: *mut msm_vidc_mem) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut attach: *mut dma_buf_attachment = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf_attachment);
    let mut table: *mut sg_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table);
    let mut cb: *mut context_bank_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut context_bank_info);
    '__lbl_error_cb: {
        '__lbl_error_attach: {
            '__lbl_error_table: {
                '__lbl_exit: {
                    rc = (0 as i32);
                    attach = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf_attachment);
                    table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table);
                    cb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut context_bank_info);
                    if (!(!(mem).is_null())) {
                        {
                            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_memory_map_ext\0".as_ptr()) as *const u8)) };
                            }
                        }
                        return ((22 as i32)).wrapping_neg();
                    }
                    if ((*(mem)).refcount) != 0 {
                        { let __lp = ((&raw mut (*(mem)).refcount)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                        break '__lbl_exit;
                    }
                    if (((((*(mem)).region) == ((((1 as i32)) as u32)))) || ((((*(mem)).region) == ((((2 as i32)) as u32))))) {
                        if (!(is_non_secure_buffer((*(mem)).dmabuf))) {
                            {
                                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: secure buffer mapping to non-secure region %d not allowed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_memory_map_ext\0".as_ptr()) as *const u8), (*(mem)).region) };
                                }
                            }
                            return ((22 as i32)).wrapping_neg();
                        }
                    } else {
                        if is_non_secure_buffer((*(mem)).dmabuf) {
                            {
                                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: non-secure buffer mapping to secure region %d not allowed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_memory_map_ext\0".as_ptr()) as *const u8), (*(mem)).region) };
                                }
                            }
                            return ((22 as i32)).wrapping_neg();
                        }
                    }
                    cb = msm_vidc_get_context_bank_for_region(core, (*(mem)).region);
                    if (((!(!(cb).is_null()))) || ((!(!((*(cb)).dev).is_null())))) {
                        {
                            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: Failed to get context bank device\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_memory_map_ext\0".as_ptr()) as *const u8)) };
                            }
                        }
                        rc = ((5 as i32)).wrapping_neg();
                        break '__lbl_error_cb;
                    }
                    attach = msm_vidc_dma_buf_attach_ext(core, (*(mem)).dmabuf, (*(cb)).dev);
                    if IS_ERR_OR_NULL(((attach) as *const core::ffi::c_void)) {
                        rc = (((if (__kforge_ptr_err(((attach) as *const core::ffi::c_void))) != 0 { __kforge_ptr_err(((attach) as *const core::ffi::c_void)) } else { ((((12 as i32)).wrapping_neg()) as i64) })) as i32);
                        {
                            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Failed to attach dmabuf\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8)) };
                            }
                        }
                        break '__lbl_error_attach;
                    }
                    table = (if ((((!(core).is_null()) && (!((*(core)).mem_ops).is_null()))) && (((*((*(core)).mem_ops)).dma_buf_map_attachment).is_some())) { (((*((*(core)).mem_ops)).dma_buf_map_attachment).unwrap_unchecked())(core, attach) } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table) });
                    if IS_ERR_OR_NULL(((table) as *const core::ffi::c_void)) {
                        rc = (((if (__kforge_ptr_err(((table) as *const core::ffi::c_void))) != 0 { __kforge_ptr_err(((table) as *const core::ffi::c_void)) } else { ((((12 as i32)).wrapping_neg()) as i64) })) as i32);
                        {
                            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Failed to map table\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8)) };
                            }
                        }
                        break '__lbl_error_table;
                    }
                    (*(mem)).device_addr = (*((*(table)).sgl)).dma_address;
                    (*(mem)).table = table;
                    (*(mem)).attach = attach;
                    { let __lp = ((&raw mut (*(mem)).refcount)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                } // label: exit
                {
                    if (((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: type %11s, device_addr %#llx, refcount %d, region %d\n\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_memory_map_ext\0".as_ptr()) as *const u8), buf_name((*(mem)).r#type), (*(mem)).device_addr, (*(mem)).refcount, (*(mem)).region) };
                    }
                }
                return (0 as i32);
            } // label: error_table
            (if ((((!(core).is_null()) && (!((*(core)).mem_ops).is_null()))) && (((*((*(core)).mem_ops)).dma_buf_detach).is_some())) { (((*((*(core)).mem_ops)).dma_buf_detach).unwrap_unchecked())(core, (*(mem)).dmabuf, attach) } else { (0 as i32) });
        } // label: error_attach
    } // label: error_cb
    return rc;
    0 as i32
}

// source line 308
unsafe extern "C" fn msm_vidc_memory_unmap_ext(mut core: *mut msm_vidc_core, mut mem: *mut msm_vidc_mem) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_exit: {
        rc = (0 as i32);
        if (!(!(mem).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_memory_unmap_ext\0".as_ptr()) as *const u8)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        if ((*(mem)).refcount) != 0 {
            { let __lp = ((&raw mut (*(mem)).refcount)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        } else {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: unmap called while refcount is zero already\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        {
            if (((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: type %11s, device_addr %#llx, refcount %d, region %d\n\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_memory_unmap_ext\0".as_ptr()) as *const u8), buf_name((*(mem)).r#type), (*(mem)).device_addr, (*(mem)).refcount, (*(mem)).region) };
            }
        }
        if ((*(mem)).refcount) != 0 {
            break '__lbl_exit;
        }
        (if ((((!(core).is_null()) && (!((*(core)).mem_ops).is_null()))) && (((*((*(core)).mem_ops)).dma_buf_unmap_attachment).is_some())) { (((*((*(core)).mem_ops)).dma_buf_unmap_attachment).unwrap_unchecked())(core, (*(mem)).attach, (*(mem)).table) } else { (0 as i32) });
        (if ((((!(core).is_null()) && (!((*(core)).mem_ops).is_null()))) && (((*((*(core)).mem_ops)).dma_buf_detach).is_some())) { (((*((*(core)).mem_ops)).dma_buf_detach).unwrap_unchecked())(core, (*(mem)).dmabuf, (*(mem)).attach) } else { (0 as i32) });
        (*(mem)).device_addr = (0 as u64);
        (*(mem)).attach = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf_attachment);
        (*(mem)).table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table);
    } // label: exit
    return rc;
    0 as i32
}

// source line 343
#[inline(always)]
unsafe extern "C" fn is_crc_enabled(mut core: *mut msm_vidc_core) -> bool {
    return (!((!(((((*(core)).hfi_debug_config) & ((((8 as i32)) as u32)))) != 0))));
}

// source line 348
unsafe extern "C" fn msm_vidc_buffer_region_ext(mut inst: *mut msm_vidc_inst, mut buffer_type: u32) -> u32 {
    let mut core: *mut msm_vidc_core = (((*(inst)).core) as *mut msm_vidc_core);
    let mut region: u32 = (((1 as i32)) as u32);
    if (!(is_secure_session(inst))) {
        if is_crc_enabled(core) {
            return (((1 as i32)) as u32);
        }
        match ((buffer_type) as i128) {
            8 => '__kf_sw_1: {
                region = (((1 as i32)) as u32);
                break '__kf_sw_1;
            },
            1 => '__kf_sw_1: {
                if is_encode_session(inst) {
                    region = (((2 as i32)) as u32);
                } else {
                    region = (((1 as i32)) as u32);
                }
                break '__kf_sw_1;
            },
            2 => '__kf_sw_1: {
                if is_encode_session(inst) {
                    region = (((1 as i32)) as u32);
                } else {
                    region = (((2 as i32)) as u32);
                }
                break '__kf_sw_1;
            },
            12 | 14 | 15 => '__kf_sw_1: {
                region = (((2 as i32)) as u32);
                break '__kf_sw_1;
            },
            3 | 4 | 7 | 9 | 10 | 11 | 13 => '__kf_sw_1: {
                region = (((1 as i32)) as u32);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid driver buffer type %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_buffer_region_ext\0".as_ptr()) as *const u8), buffer_type) };
                    }
                }
            },
        }
    } else {
        match ((buffer_type) as i128) {
            1 => '__kf_sw_2: {
                if is_encode_session(inst) {
                    region = (((3 as i32)) as u32);
                } else {
                    region = (((5 as i32)) as u32);
                }
                break '__kf_sw_2;
            },
            2 => '__kf_sw_2: {
                if is_encode_session(inst) {
                    region = (((5 as i32)) as u32);
                } else {
                    region = (((3 as i32)) as u32);
                }
                break '__kf_sw_2;
            },
            3 | 4 => '__kf_sw_2: {
                region = (((1 as i32)) as u32);
                break '__kf_sw_2;
            },
            12 | 14 | 15 => '__kf_sw_2: {
                region = (((3 as i32)) as u32);
                break '__kf_sw_2;
            },
            7 => '__kf_sw_2: {
                region = (((5 as i32)) as u32);
                break '__kf_sw_2;
            },
            8 | 9 | 10 | 11 | 13 => '__kf_sw_2: {
                region = (((4 as i32)) as u32);
                break '__kf_sw_2;
            },
            _ => '__kf_sw_2: {
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid driver buffer type %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_buffer_region_ext\0".as_ptr()) as *const u8), buffer_type) };
                    }
                }
            },
        }
    }
    return region;
}

// source line 434
unsafe extern "C" fn msm_vidc_memory_alloc_map_ext(mut core: *mut msm_vidc_core, mut mem: *mut msm_vidc_mem) -> i32 {
    let mut rc: i32 = (0 as i32);
    rc = msm_vidc_memory_alloc_ext(core, mem);
    if (rc) != 0 {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: memory_alloc failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_memory_alloc_map_ext\0".as_ptr()) as *const u8)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    rc = msm_vidc_memory_map_ext(core, mem);
    if (rc) != 0 {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: memory_map failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_memory_alloc_map_ext\0".as_ptr()) as *const u8)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 453
unsafe extern "C" fn msm_vidc_memory_unmap_free_ext(mut core: *mut msm_vidc_core, mut mem: *mut msm_vidc_mem) -> i32 {
    let mut rc: i32 = (0 as i32);
    rc = msm_vidc_memory_unmap_ext(core, mem);
    if (rc) != 0 {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: memory_unmap failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_memory_unmap_free_ext\0".as_ptr()) as *const u8)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    rc = msm_vidc_memory_free_ext(core, mem);
    if (rc) != 0 {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: memory_free failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_memory_unmap_free_ext\0".as_ptr()) as *const u8)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 472
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_mem_ops_ext() -> *const msm_vidc_memory_ops {
    let mut mem_ops: *const msm_vidc_memory_ops = get_mem_ops();
    static mut mem_ops_ext: msm_vidc_memory_ops = unsafe { core::mem::zeroed() };
    memcpy((((((&raw mut (mem_ops_ext))) as *mut msm_vidc_memory_ops)) as *mut core::ffi::c_void), ((mem_ops) as *const core::ffi::c_void), (112u64));
    (mem_ops_ext).dma_buf_attach = Some(msm_vidc_dma_buf_attach_ext);
    (mem_ops_ext).memory_alloc_map = Some(msm_vidc_memory_alloc_map_ext);
    (mem_ops_ext).memory_unmap_free = Some(msm_vidc_memory_unmap_free_ext);
    (mem_ops_ext).buffer_region = Some(msm_vidc_buffer_region_ext);
    return (((((&raw mut (mem_ops_ext))) as *mut msm_vidc_memory_ops)) as *const msm_vidc_memory_ops);
}

