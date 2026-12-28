// ===========================================================================
// LAYER 1: Module Core Logic — msm_vidc_memory
// Source: qcom/opensource/video-driver/driver/vidc/src/msm_vidc_memory.c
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
    pub static buftype_size_name_arr: [msm_vidc_type_size_name; 7] = unsafe { { let mut __init: [msm_vidc_type_size_name; 7] = core::mem::zeroed();
__init[0].r#type = (0 as u32);
__init[0].size = (((136u64)) as u32);
__init[0].name = ((b"MSM_MEM_POOL_BUFFER\0".as_ptr()) as *mut u8);
__init[1].r#type = (((1 as i32)) as u32);
__init[1].size = (((120u64)) as u32);
__init[1].name = ((b"MSM_MEM_POOL_ALLOC_MAP\0".as_ptr()) as *mut u8);
__init[2].r#type = (((2 as i32)) as u32);
__init[2].size = (((32u64)) as u32);
__init[2].name = ((b"MSM_MEM_POOL_TIMESTAMP\0".as_ptr()) as *mut u8);
__init[3].r#type = (((3 as i32)) as u32);
__init[3].size = (((32u64)) as u32);
__init[3].name = ((b"MSM_MEM_POOL_DMABUF\0".as_ptr()) as *mut u8);
__init[4].r#type = (((4 as i32)) as u32);
__init[4].size = (((1048 as u64)) as u32);
__init[4].name = ((b"MSM_MEM_POOL_PACKET\0".as_ptr()) as *mut u8);
__init[5].r#type = (((5 as i32)) as u32);
__init[5].size = (((24u64)) as u32);
__init[5].name = ((b"MSM_MEM_POOL_BUF_TIMER\0".as_ptr()) as *mut u8);
__init[6].r#type = (((6 as i32)) as u32);
__init[6].size = (((64u64)) as u32);
__init[6].name = ((b"MSM_MEM_POOL_BUF_STATS\0".as_ptr()) as *mut u8);
__init } };
    pub static msm_mem_ops: msm_vidc_memory_ops = unsafe { { let mut __init: msm_vidc_memory_ops = core::mem::zeroed();
__init.dma_buf_get = Some(msm_vidc_dma_buf_get);
__init.dma_buf_put = Some(msm_vidc_dma_buf_put);
__init.dma_buf_put_completely = Some(msm_vidc_dma_buf_put_completely);
__init.dma_buf_attach = Some(msm_vidc_dma_buf_attach);
__init.dma_buf_detach = Some(msm_vidc_dma_buf_detach);
__init.dma_buf_map_attachment = Some(msm_vidc_dma_buf_map_attachment);
__init.dma_buf_unmap_attachment = Some(msm_vidc_dma_buf_unmap_attachment);
__init.memory_alloc_map = Some(msm_vidc_memory_alloc_map);
__init.memory_unmap_free = Some(msm_vidc_memory_unmap_free);
__init.mem_dma_map_page = Some(msm_vidc_dma_map_page);
__init.mem_dma_unmap_page = Some(msm_vidc_dma_unmap_page);
__init.buffer_region = Some(msm_vidc_buffer_region);
__init.iommu_map = Some(msm_vidc_iommu_map);
__init.iommu_unmap = Some(msm_vidc_iommu_unmap);
__init } };
}
use __globals::buftype_size_name_arr;
use __globals::msm_mem_ops;

// source line 41
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_pool_alloc(mut inst: *mut msm_vidc_inst, mut r#type: u32) -> *mut core::ffi::c_void {
    let mut hdr: *mut msm_memory_alloc_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_memory_alloc_header);
    let mut pool: *mut msm_memory_pool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_memory_pool);
    if ((((r#type) < ((0 as u32)))) || (((r#type) >= ((((7 as i32)) as u32))))) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: Invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_pool_alloc\0".as_ptr()) as *const u8)) };
            }
        }
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    pool = (((((((&raw mut (*(inst)).pool)) as *mut msm_memory_pool)).wrapping_offset((r#type) as isize))) as *mut msm_memory_pool);
    if (!((list_empty((((((&raw mut (*(pool)).free_pool)) as *mut list_head)) as *const list_head))) != 0)) {
        hdr = { {
}
((((((((*((((&raw mut (*(pool)).free_pool)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_memory_alloc_header) };
        list_move_tail((((&raw mut (*(hdr)).list)) as *mut list_head), (((&raw mut (*(pool)).busy_pool)) as *mut list_head));
        memset((((((*(hdr)).buf) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((*(pool)).size) as u64));
        (*(hdr)).busy = ((1 as i32)) != 0;
        return (*(hdr)).buf;
    }
    hdr = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = vzalloc_noprof((((((*(pool)).size) as u64)).wrapping_add((32u64))));
    {
    }
} else {
    _res = vzalloc_noprof((((((*(pool)).size) as u64)).wrapping_add((32u64))));
}
_res } }) as *mut msm_memory_alloc_header);
    if (!(!(hdr).is_null())) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: allocation failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_pool_alloc\0".as_ptr()) as *const u8)) };
            }
        }
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    INIT_LIST_HEAD((((&raw mut (*(hdr)).list)) as *mut list_head));
    (*(hdr)).r#type = r#type;
    (*(hdr)).busy = ((1 as i32)) != 0;
    (*(hdr)).buf = (((hdr).wrapping_offset(((1 as i32)) as isize)) as *mut core::ffi::c_void);
    list_add_tail((((&raw mut (*(hdr)).list)) as *mut list_head), (((&raw mut (*(pool)).busy_pool)) as *mut list_head));
    return (*(hdr)).buf;
}

// source line 84
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_pool_free(mut inst: *mut msm_vidc_inst, mut vidc_buf: *mut core::ffi::c_void) {
    let mut hdr: *mut msm_memory_alloc_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_memory_alloc_header);
    let mut pool: *mut msm_memory_pool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_memory_pool);
    if (!(!(vidc_buf).is_null())) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: Invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_pool_free\0".as_ptr()) as *const u8)) };
            }
        }
        return;
    }
    hdr = (((vidc_buf) as *mut msm_memory_alloc_header)).wrapping_offset((((1 as i32)) as isize).wrapping_neg());
    if (((*(hdr)).buf) != (vidc_buf)) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid buf addr %p\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_pool_free\0".as_ptr()) as *const u8), vidc_buf) };
            }
        }
        return;
    }
    if (((((*(hdr)).r#type) < ((0 as u32)))) || ((((*(hdr)).r#type) >= ((((7 as i32)) as u32))))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid pool type %#x\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_pool_free\0".as_ptr()) as *const u8), (*(hdr)).r#type) };
            }
        }
        return;
    }
    pool = (((((((&raw mut (*(inst)).pool)) as *mut msm_memory_pool)).wrapping_offset(((*(hdr)).r#type) as isize))) as *mut msm_memory_pool);
    if (!((*(hdr)).busy)) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: double free request. type %s, addr %p\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_pool_free\0".as_ptr()) as *const u8), (*(pool)).name, vidc_buf) };
            }
        }
        return;
    }
    (*(hdr)).busy = ((0 as i32)) != 0;
    list_move_tail((((&raw mut (*(hdr)).list)) as *mut list_head), (((&raw mut (*(pool)).free_pool)) as *mut list_head));
}

// source line 120
unsafe extern "C" fn msm_vidc_destroy_pool_buffers(mut inst: *mut msm_vidc_inst, mut r#type: u32) {
    let mut hdr: *mut msm_memory_alloc_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_memory_alloc_header);
    let mut dummy: *mut msm_memory_alloc_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_memory_alloc_header);
    let mut pool: *mut msm_memory_pool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_memory_pool);
    let mut fcount: u32 = (0 as u32);
    let mut bcount: u32 = (0 as u32);
    if ((((r#type) < ((0 as u32)))) || (((r#type) >= ((((7 as i32)) as u32))))) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: Invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_destroy_pool_buffers\0".as_ptr()) as *const u8)) };
            }
        }
        return;
    }
    pool = (((((((&raw mut (*(inst)).pool)) as *mut msm_memory_pool)).wrapping_offset((r#type) as isize))) as *mut msm_memory_pool);
    if (!((list_empty((((((&raw mut (*(pool)).busy_pool)) as *mut list_head)) as *const list_head))) != 0)) {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: destroy request on active buffer. type %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_destroy_pool_buffers\0".as_ptr()) as *const u8), (*(pool)).name) };
        }
    }
    {
        { { let __v: *mut msm_memory_alloc_header = { {
}
((((((((*((((&raw mut (*(pool)).free_pool)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_memory_alloc_header) }; hdr = __v; __v }; { let __v: *mut msm_memory_alloc_header = { {
}
(((((((((*(hdr)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_memory_alloc_header) }; dummy = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut msm_memory_alloc_header = dummy; hdr = __v; __v }; { let __v: *mut msm_memory_alloc_header = { {
}
(((((((((*(dummy)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_memory_alloc_header) }; dummy = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(hdr)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(pool)).free_pool)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            list_del((((&raw mut (*(hdr)).list)) as *mut list_head));
            vfree(((hdr) as *const core::ffi::c_void));
            { let __old = fcount; let __nv = (__old).wrapping_add(1); fcount = __nv; __old };
        }
    }
    {
        { { let __v: *mut msm_memory_alloc_header = { {
}
((((((((*((((&raw mut (*(pool)).busy_pool)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_memory_alloc_header) }; hdr = __v; __v }; { let __v: *mut msm_memory_alloc_header = { {
}
(((((((((*(hdr)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_memory_alloc_header) }; dummy = __v; __v } };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { { let __v: *mut msm_memory_alloc_header = dummy; hdr = __v; __v }; { let __v: *mut msm_memory_alloc_header = { {
}
(((((((((*(dummy)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_memory_alloc_header) }; dummy = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(hdr)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(pool)).busy_pool)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
            list_del((((&raw mut (*(hdr)).list)) as *mut list_head));
            vfree(((hdr) as *const core::ffi::c_void));
            { let __old = bcount; let __nv = (__old).wrapping_add(1); bcount = __nv; __old };
        }
    }
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: type: %23s, count: free %2u, busy %2u\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_destroy_pool_buffers\0".as_ptr()) as *const u8), (*(pool)).name, fcount, bcount) };
        }
    }
}

// source line 156
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_pools_init(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut i: u32 = 0 as u32;
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((7 as i32)) as u32)))) { break '__kf_loop_1; }
            if ((i) != (((*((((&raw const (buftype_size_name_arr))) as *const msm_vidc_type_size_name)).wrapping_offset((i) as isize))).r#type)) {
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: type mismatch %u %u\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_pools_init\0".as_ptr()) as *const u8), i, ((*((((&raw const (buftype_size_name_arr))) as *const msm_vidc_type_size_name)).wrapping_offset((i) as isize))).r#type) };
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
            ((*((((&raw mut (*(inst)).pool)) as *mut msm_memory_pool)).wrapping_offset((i) as isize))).size = ((*((((&raw const (buftype_size_name_arr))) as *const msm_vidc_type_size_name)).wrapping_offset((i) as isize))).size;
            ((*((((&raw mut (*(inst)).pool)) as *mut msm_memory_pool)).wrapping_offset((i) as isize))).name = ((*((((&raw const (buftype_size_name_arr))) as *const msm_vidc_type_size_name)).wrapping_offset((i) as isize))).name;
            INIT_LIST_HEAD((((&raw mut ((*((((&raw mut (*(inst)).pool)) as *mut msm_memory_pool)).wrapping_offset((i) as isize))).free_pool)) as *mut list_head));
            INIT_LIST_HEAD((((&raw mut ((*((((&raw mut (*(inst)).pool)) as *mut msm_memory_pool)).wrapping_offset((i) as isize))).busy_pool)) as *mut list_head));
        }
    }
    return (0 as i32);
}

// source line 181
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_pools_deinit(mut inst: *mut msm_vidc_inst) {
    let mut i: u32 = (0 as u32);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((7 as i32)) as u32)))) { break '__kf_loop_1; }
            msm_vidc_destroy_pool_buffers(inst, i);
        }
    }
}

// source line 190
unsafe extern "C" fn msm_vidc_dma_buf_get(mut inst: *mut msm_vidc_inst, mut fd: i32) -> *mut dma_buf {
    let mut buf: *mut msm_memory_dmabuf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_memory_dmabuf);
    let mut dmabuf: *mut dma_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
    let mut found: bool = ((0 as i32)) != 0;
    dmabuf = dma_buf_get(fd);
    if IS_ERR_OR_NULL(((dmabuf) as *const core::ffi::c_void)) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Failed to get dmabuf for %d, error %ld\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), fd, __kforge_ptr_err(((dmabuf) as *const core::ffi::c_void))) };
            }
        }
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
    }
    {
        buf = { {
}
((((((((*((((&raw mut (*(inst)).dmabuf_tracker)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_memory_dmabuf) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut msm_memory_dmabuf = { {
}
(((((((((*(buf)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_memory_dmabuf) }; buf = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(buf)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(inst)).dmabuf_tracker)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(buf)).dmabuf) == (dmabuf)) {
                { let __lp = ((&raw mut (*(buf)).refcount)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                found = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    if found {
        dma_buf_put(dmabuf);
        return dmabuf;
    }
    buf = ((msm_vidc_pool_alloc(inst, (((3 as i32)) as u32))) as *mut msm_memory_dmabuf);
    if (!(!(buf).is_null())) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: dmabuf alloc failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_dma_buf_get\0".as_ptr()) as *const u8)) };
            }
        }
        dma_buf_put(dmabuf);
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
    }
    (*(buf)).dmabuf = dmabuf;
    (*(buf)).refcount = (((1 as i32)) as u32);
    INIT_LIST_HEAD((((&raw mut (*(buf)).list)) as *mut list_head));
    list_add_tail((((&raw mut (*(buf)).list)) as *mut list_head), (((&raw mut (*(inst)).dmabuf_tracker)) as *mut list_head));
    return dmabuf;
}

// source line 236
unsafe extern "C" fn msm_vidc_dma_buf_put(mut inst: *mut msm_vidc_inst, mut dmabuf: *mut dma_buf) {
    let mut buf: *mut msm_memory_dmabuf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_memory_dmabuf);
    let mut found: bool = ((0 as i32)) != 0;
    if (!(!(dmabuf).is_null())) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_dma_buf_put\0".as_ptr()) as *const u8)) };
            }
        }
        return;
    }
    {
        buf = { {
}
((((((((*((((&raw mut (*(inst)).dmabuf_tracker)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_memory_dmabuf) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut msm_memory_dmabuf = { {
}
(((((((((*(buf)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_memory_dmabuf) }; buf = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(buf)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(inst)).dmabuf_tracker)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(buf)).dmabuf) == (dmabuf)) {
                { let __lp = ((&raw mut (*(buf)).refcount)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                found = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    if (!(found)) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid dmabuf %p\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_dma_buf_put\0".as_ptr()) as *const u8), dmabuf) };
            }
        }
        return;
    }
    if ((*(buf)).refcount) != 0 {
        return;
    }
    list_del((((&raw mut (*(buf)).list)) as *mut list_head));
    dma_buf_put((*(buf)).dmabuf);
    msm_vidc_pool_free(inst, ((buf) as *mut core::ffi::c_void));
}

// source line 273
unsafe extern "C" fn msm_vidc_dma_buf_put_completely(mut inst: *mut msm_vidc_inst, mut buf: *mut msm_memory_dmabuf) {
    if (!(!(buf).is_null())) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_dma_buf_put_completely\0".as_ptr()) as *const u8)) };
            }
        }
        return;
    }
    '__kf_loop_1: while ((*(buf)).refcount) != 0 {
        { let __lp = ((&raw mut (*(buf)).refcount)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        if (!(((*(buf)).refcount) != 0)) {
            list_del((((&raw mut (*(buf)).list)) as *mut list_head));
            dma_buf_put((*(buf)).dmabuf);
            msm_vidc_pool_free(inst, ((buf) as *mut core::ffi::c_void));
            break '__kf_loop_1;
        }
    }
}

// source line 297
unsafe extern "C" fn msm_vidc_dma_buf_attach(mut core: *mut msm_vidc_core, mut dbuf: *mut dma_buf, mut dev: *mut device) -> *mut dma_buf_attachment {
    let mut rc: i32 = (0 as i32);
    let mut attach: *mut dma_buf_attachment = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf_attachment);
    if (((!(!(dbuf).is_null()))) || ((!(!(dev).is_null())))) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_dma_buf_attach\0".as_ptr()) as *const u8)) };
            }
        }
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf_attachment);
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
    return attach;
}

// source line 318
unsafe extern "C" fn msm_vidc_dma_buf_detach(mut core: *mut msm_vidc_core, mut dbuf: *mut dma_buf, mut attach: *mut dma_buf_attachment) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (((!(!(dbuf).is_null()))) || ((!(!(attach).is_null())))) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_dma_buf_detach\0".as_ptr()) as *const u8)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    dma_buf_detach(dbuf, attach);
    return rc;
}

// source line 333
unsafe extern "C" fn msm_vidc_dma_buf_unmap_attachment(mut core: *mut msm_vidc_core, mut attach: *mut dma_buf_attachment, mut table: *mut sg_table) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (((!(!(attach).is_null()))) || ((!(!(table).is_null())))) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_dma_buf_unmap_attachment\0".as_ptr()) as *const u8)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    dma_buf_unmap_attachment_unlocked(attach, table, (0 as u32));
    return rc;
}

// source line 352
unsafe extern "C" fn msm_vidc_dma_buf_map_attachment(mut core: *mut msm_vidc_core, mut attach: *mut dma_buf_attachment) -> *mut sg_table {
    let mut rc: i32 = (0 as i32);
    let mut table: *mut sg_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table);
    if (!(!(attach).is_null())) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_dma_buf_map_attachment\0".as_ptr()) as *const u8)) };
            }
        }
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table);
    }
    table = dma_buf_map_attachment_unlocked(attach, (0 as u32));
    if IS_ERR_OR_NULL(((table) as *const core::ffi::c_void)) {
        rc = (((if (__kforge_ptr_err(((table) as *const core::ffi::c_void))) != 0 { __kforge_ptr_err(((table) as *const core::ffi::c_void)) } else { ((((1 as i32)).wrapping_neg()) as i64) })) as i32);
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Failed to map table, error %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), rc) };
            }
        }
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table);
    }
    if (!(!((*(table)).sgl).is_null())) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: sgl is NULL\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_dma_buf_map_attachment\0".as_ptr()) as *const u8)) };
            }
        }
        msm_vidc_dma_buf_unmap_attachment(core, attach, table);
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table);
    }
    return table;
}

// source line 382
unsafe extern "C" fn msm_vidc_memory_alloc_map(mut core: *mut msm_vidc_core, mut mem: *mut msm_vidc_mem) -> i32 {
    let mut size: i32 = (0 as i32);
    let mut cb: *mut context_bank_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut context_bank_info);
    if (!(!(mem).is_null())) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_memory_alloc_map\0".as_ptr()) as *const u8)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    size = (((((((*(mem)).size).wrapping_add((4095 as u32)))) & ((!((4095 as u32)))))) as i32);
    (*(mem)).attrs = (4 as u64);
    cb = msm_vidc_get_context_bank_for_region(core, (*(mem)).region);
    if (!(!(cb).is_null())) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: Failed to get context bank device\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_memory_alloc_map\0".as_ptr()) as *const u8)) };
            }
        }
        return ((5 as i32)).wrapping_neg();
    }
    (*(mem)).kvaddr = dma_alloc_attrs((*(cb)).dev, ((size) as u64), (((&raw mut (*(mem)).device_addr)) as *mut u64), (3264 as u32), (*(mem)).attrs);
    if (!(!((*(mem)).kvaddr).is_null())) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: dma_alloc_attrs returned NULL\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_memory_alloc_map\0".as_ptr()) as *const u8)) };
            }
        }
        return ((12 as i32)).wrapping_neg();
    }
    {
        if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: dmabuf %pK, size %d, buffer_type %s, secure %d, region %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_memory_alloc_map\0".as_ptr()) as *const u8), (*(mem)).kvaddr, (*(mem)).size, buf_name((*(mem)).r#type), ((msm_vidc_mem::__bf_get_secure(((mem) as *const msm_vidc_mem))) as i32), (*(mem)).region) };
        }
    }
    return (0 as i32);
}

// source line 417
unsafe extern "C" fn msm_vidc_memory_unmap_free(mut core: *mut msm_vidc_core, mut mem: *mut msm_vidc_mem) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut cb: *mut context_bank_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut context_bank_info);
    if (((((!(!(mem).is_null()))) || ((!(((*(mem)).device_addr) != 0))))) || ((!(!((*(mem)).kvaddr).is_null())))) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_memory_unmap_free\0".as_ptr()) as *const u8)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: dmabuf %pK, size %d, kvaddr %pK, buffer_type %s, secure %d, region %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_memory_unmap_free\0".as_ptr()) as *const u8), (((*(mem)).device_addr) as *mut u64), (*(mem)).size, (*(mem)).kvaddr, buf_name((*(mem)).r#type), ((msm_vidc_mem::__bf_get_secure(((mem) as *const msm_vidc_mem))) as i32), (*(mem)).region) };
        }
    }
    cb = msm_vidc_get_context_bank_for_region(core, (*(mem)).region);
    if (!(!(cb).is_null())) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: Failed to get context bank device\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_memory_unmap_free\0".as_ptr()) as *const u8)) };
            }
        }
        return ((5 as i32)).wrapping_neg();
    }
    dma_free_attrs((*(cb)).dev, (((*(mem)).size) as u64), (*(mem)).kvaddr, (*(mem)).device_addr, (*(mem)).attrs);
    (*(mem)).kvaddr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (*(mem)).device_addr = (0 as u64);
    return rc;
}

// source line 448
unsafe extern "C" fn msm_vidc_dma_map_page(mut core: *mut msm_vidc_core, mut mem: *mut msm_vidc_mem) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut cb: *mut context_bank_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut context_bank_info);
    let mut dma_addr: u64 = 0 as u64;
    '__lbl_error: {
        '__lbl_exit: {
            rc = (0 as i32);
            cb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut context_bank_info);
            if (!(!(mem).is_null())) {
                {
                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_dma_map_page\0".as_ptr()) as *const u8)) };
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
            if ((*(mem)).refcount) != 0 {
                { let __lp = ((&raw mut (*(mem)).refcount)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                break '__lbl_exit;
            }
            cb = msm_vidc_get_context_bank_for_region(core, (*(mem)).region);
            if (!(!(cb).is_null())) {
                {
                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: Failed to get context bank device\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_dma_map_page\0".as_ptr()) as *const u8)) };
                    }
                }
                rc = ((5 as i32)).wrapping_neg();
                break '__lbl_error;
            }
            dma_addr = dma_map_page_attrs((*(cb)).dev, (((((18446744068340842496 as u64)) as *mut page)).wrapping_offset(((((memstart_addr) >> (((12 as i32)) as u32))) as isize).wrapping_neg())).wrapping_offset(((((*(mem)).phys_addr) >> (((12 as i32)) as u32))) as isize), (0 as u64), (((*(mem)).size) as u64), (*(mem)).direction, (0 as u64));
            rc = dma_mapping_error((*(cb)).dev, dma_addr);
            if (rc) != 0 {
                {
                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: Failed to map memory\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_dma_map_page\0".as_ptr()) as *const u8)) };
                    }
                }
                break '__lbl_error;
            }
            (*(mem)).device_addr = dma_addr;
            { let __lp = ((&raw mut (*(mem)).refcount)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        } // label: exit
        {
            if (((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: type %11s, device_addr %#llx, size %u region %d, refcount %d\n\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_dma_map_page\0".as_ptr()) as *const u8), buf_name((*(mem)).r#type), (*(mem)).device_addr, (*(mem)).size, (*(mem)).region, (*(mem)).refcount) };
            }
        }
        return (0 as i32);
    } // label: error
    return rc;
    0 as i32
}

// source line 497
unsafe extern "C" fn msm_vidc_dma_unmap_page(mut core: *mut msm_vidc_core, mut mem: *mut msm_vidc_mem) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut cb: *mut context_bank_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut context_bank_info);
    '__lbl_exit: {
        rc = (0 as i32);
        cb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut context_bank_info);
        if (!(!(mem).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_dma_unmap_page\0".as_ptr()) as *const u8)) };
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
        cb = msm_vidc_get_context_bank_for_region(core, (*(mem)).region);
        if (!(!(cb).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: Failed to get context bank device\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_dma_unmap_page\0".as_ptr()) as *const u8)) };
                }
            }
            rc = ((5 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        {
            if (((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: type %11s, device_addr %#llx, refcount %d, region %d\n\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_dma_unmap_page\0".as_ptr()) as *const u8), buf_name((*(mem)).r#type), (*(mem)).device_addr, (*(mem)).refcount, (*(mem)).region) };
            }
        }
        if ((*(mem)).refcount) != 0 {
            break '__lbl_exit;
        }
        dma_unmap_page_attrs((*(cb)).dev, (*(mem)).device_addr, (((*(mem)).size) as u64), (*(mem)).direction, (0 as u64));
        (*(mem)).device_addr = (0 as u64);
    } // label: exit
    return rc;
    0 as i32
}

// source line 539
unsafe extern "C" fn msm_vidc_buffer_region(mut inst: *mut msm_vidc_inst, mut buffer_type: u32) -> u32 {
    return (((1 as i32)) as u32);
}

// source line 545
unsafe extern "C" fn msm_vidc_iommu_map(mut core: *mut msm_vidc_core, mut mem: *mut msm_vidc_mem) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut cb: *mut context_bank_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut context_bank_info);
    if (!(!(mem).is_null())) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_iommu_map\0".as_ptr()) as *const u8)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    cb = msm_vidc_get_context_bank_for_region(core, (*(mem)).region);
    if (!(!(cb).is_null())) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: Failed to get context bank device\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_iommu_map\0".as_ptr()) as *const u8)) };
            }
        }
        return ((5 as i32)).wrapping_neg();
    }
    rc = iommu_map((*(cb)).domain, (*(mem)).device_addr, (*(mem)).phys_addr, (((*(mem)).size) as u64), (19 as i32), (3264 as u32));
    if (rc) != 0 {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: iommu_map failed for device_addr 0x%llx, size %d, rc:%d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), (*(mem)).device_addr, (*(mem)).size, rc) };
            }
        }
        return rc;
    }
    {
        if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: phys_addr %#llx size %#x device_addr %#llx, mem_region %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_iommu_map\0".as_ptr()) as *const u8), (*(mem)).phys_addr, (*(mem)).size, (*(mem)).device_addr, (*(mem)).region) };
        }
    }
    return rc;
}

// source line 575
unsafe extern "C" fn msm_vidc_iommu_unmap(mut core: *mut msm_vidc_core, mut mem: *mut msm_vidc_mem) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut cb: *mut context_bank_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut context_bank_info);
    if (!(!(mem).is_null())) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_iommu_unmap\0".as_ptr()) as *const u8)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    cb = msm_vidc_get_context_bank_for_region(core, (*(mem)).region);
    if (!(!(cb).is_null())) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: Failed to get context bank device\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_iommu_unmap\0".as_ptr()) as *const u8)) };
            }
        }
        return ((5 as i32)).wrapping_neg();
    }
    {
        if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: phys_addr %#llx size %#x device_addr %#llx, mem_region %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_iommu_unmap\0".as_ptr()) as *const u8), (*(mem)).phys_addr, (*(mem)).size, (*(mem)).device_addr, (*(mem)).region) };
        }
    }
    iommu_unmap((*(cb)).domain, (*(mem)).device_addr, (((*(mem)).size) as u64));
    (*(mem)).device_addr = (0 as u64);
    (*(mem)).phys_addr = (0 as u64);
    (*(mem)).size = (0 as u32);
    return rc;
}

// source line 620
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_mem_ops() -> *const msm_vidc_memory_ops {
    return (((&raw const (msm_mem_ops))) as *const msm_vidc_memory_ops);
}

