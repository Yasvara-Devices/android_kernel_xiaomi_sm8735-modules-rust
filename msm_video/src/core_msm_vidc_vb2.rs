// ===========================================================================
// LAYER 1: Module Core Logic — msm_vidc_vb2
// Source: qcom/opensource/video-driver/driver/vidc/src/msm_vidc_vb2.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 21
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_get_vb2q(mut inst: *mut msm_vidc_inst, mut r#type: u32, mut func: *const u8) -> *mut vb2_queue {
    let mut q: *mut vb2_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vb2_queue);
    if ((r#type) == ((((10 as i32)) as u32))) {
        q = ((*((((&raw mut (*(inst)).bufq)) as *mut buf_queue)).wrapping_offset(((0 as i32)) as isize))).vb2q;
    } else {
        if ((r#type) == ((((9 as i32)) as u32))) {
            q = ((*((((&raw mut (*(inst)).bufq)) as *mut buf_queue)).wrapping_offset(((1 as i32)) as isize))).vb2q;
        } else {
            if ((r#type) == ((((14 as i32)) as u32))) {
                q = ((*((((&raw mut (*(inst)).bufq)) as *mut buf_queue)).wrapping_offset(((2 as i32)) as isize))).vb2q;
            } else {
                if ((r#type) == ((((13 as i32)) as u32))) {
                    q = ((*((((&raw mut (*(inst)).bufq)) as *mut buf_queue)).wrapping_offset(((3 as i32)) as isize))).vb2q;
                } else {
                    {
                        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid buffer type %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_get_vb2q\0".as_ptr()) as *const u8), r#type) };
                        }
                    }
                }
            }
        }
    }
    return q;
}

// source line 56
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vb2_alloc(mut vb: *mut vb2_buffer, mut dev: *mut device, mut size: u64) -> *mut core::ffi::c_void {
    return (((3735928559 as u32)) as *mut core::ffi::c_void);
}

// source line 62
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vb2_attach_dmabuf(mut vb: *mut vb2_buffer, mut dev: *mut device, mut dbuf: *mut dma_buf, mut size: u64) -> *mut core::ffi::c_void {
    let mut inst: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut buf: *mut msm_vidc_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer);
    let mut ro_buf: *mut msm_vidc_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer);
    let mut dummy: *mut msm_vidc_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer);
    '__lbl_exit: {
        buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer);
        if (((((((!(!(vb).is_null()))) || ((!(!(dev).is_null()))))) || ((!(!(dbuf).is_null()))))) || ((!(!((*(vb)).vb2_queue).is_null())))) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vb2_attach_dmabuf\0".as_ptr()) as *const u8)) };
                }
            }
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        }
        inst = (((*((*(vb)).vb2_queue)).drv_priv) as *mut msm_vidc_inst);
        inst = get_inst_ref(g_core, inst);
        if (!(!(inst).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid inst\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vb2_attach_dmabuf\0".as_ptr()) as *const u8)) };
                }
            }
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        }
        core = (((*(inst)).core) as *mut msm_vidc_core);
        buf = msm_vidc_fetch_buffer(inst, vb);
        if (!(!(buf).is_null())) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: failed to fetch buffer\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vb2_attach_dmabuf\0".as_ptr()) as *const u8)) };
                }
            }
            buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer);
            break '__lbl_exit;
        }
        (*(buf)).inst = inst;
        (*(buf)).dmabuf = ((dbuf) as *mut core::ffi::c_void);
        (*(buf)).buffer_size = ((size) as u32);
        if (((((is_decode_session(inst)) as i32)) != 0) && ((((is_output_buffer((*(buf)).r#type)) as i32)) != 0)) {
            {
                { { let __v: *mut msm_vidc_buffer = { {
}
((((((((*((((&raw mut (((*(inst)).buffers).read_only).list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) }; ro_buf = __v; __v }; { let __v: *mut msm_vidc_buffer = { {
}
(((((((((*(ro_buf)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) }; dummy = __v; __v } };
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut msm_vidc_buffer = dummy; ro_buf = __v; __v }; { let __v: *mut msm_vidc_buffer = { {
}
(((((((((*(dummy)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) }; dummy = __v; __v } }; }
                    if !((!((list_is_head((((((&raw mut (*(ro_buf)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (((*(inst)).buffers).read_only).list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                    if (((*(ro_buf)).dmabuf) != ((*(buf)).dmabuf)) {
                        continue '__kf_loop_1;
                    }
                    print_vidc_buffer((((4 as i32)) as u32), ((b"low \0".as_ptr()) as *const u8), ((b"attach: found ro buf\0".as_ptr()) as *const u8), inst, ro_buf);
                    (*(buf)).attach = (*(ro_buf)).attach;
                    (*(ro_buf)).attach = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf_attachment);
                    break '__lbl_exit;
                }
            }
        }
        (*(buf)).attach = (if ((((!(core).is_null()) && (!((*(core)).mem_ops).is_null()))) && (((*((*(core)).mem_ops)).dma_buf_attach).is_some())) { (((*((*(core)).mem_ops)).dma_buf_attach).unwrap_unchecked())(core, dbuf, dev) } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf_attachment) });
        if (!(!((*(buf)).attach).is_null())) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: failed to attach. %s: %s: idx %2d size %8d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), buf_name((*(buf)).r#type), buf_region_name((*(buf)).region), (*(buf)).index, (*(buf)).buffer_size) };
                }
            }
            buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer);
            break '__lbl_exit;
        }
        print_vidc_buffer((((4 as i32)) as u32), ((b"low \0".as_ptr()) as *const u8), ((b"attach\0".as_ptr()) as *const u8), inst, buf);
    } // label: exit
    if (!(!(buf).is_null())) {
        msm_vidc_change_state(inst, (((5 as i32)) as u32), ((b"msm_vb2_attach_dmabuf\0".as_ptr()) as *const u8));
    }
    put_inst(inst);
    return ((buf) as *mut core::ffi::c_void);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)
}

// source line 121
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vb2_put(mut buf_priv: *mut core::ffi::c_void) {
}

// source line 125
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vb2_mmap(mut buf_priv: *mut core::ffi::c_void, mut vma: *mut vm_area_struct) -> i32 {
    return (0 as i32);
}

// source line 130
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vb2_detach_dmabuf(mut buf_priv: *mut core::ffi::c_void) {
    let mut vbuf: *mut msm_vidc_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer);
    let mut ro_buf: *mut msm_vidc_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer);
    let mut dummy: *mut msm_vidc_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer);
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut inst: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    '__lbl_exit: {
        vbuf = ((buf_priv) as *mut msm_vidc_buffer);
        if (((!(!(vbuf).is_null()))) || ((!(!((*(vbuf)).inst).is_null())))) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vb2_detach_dmabuf\0".as_ptr()) as *const u8)) };
                }
            }
            return;
        }
        inst = (*(vbuf)).inst;
        if (((!(!(inst).is_null()))) || ((!(!((*(inst)).core).is_null())))) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params %pK\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vb2_detach_dmabuf\0".as_ptr()) as *const u8), inst) };
                }
            }
            return;
        }
        core = (((*(inst)).core) as *mut msm_vidc_core);
        if (((((is_decode_session(inst)) as i32)) != 0) && ((((is_output_buffer((*(vbuf)).r#type)) as i32)) != 0)) {
            {
                { { let __v: *mut msm_vidc_buffer = { {
}
((((((((*((((&raw mut (((*(inst)).buffers).read_only).list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) }; ro_buf = __v; __v }; { let __v: *mut msm_vidc_buffer = { {
}
(((((((((*(ro_buf)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) }; dummy = __v; __v } };
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut msm_vidc_buffer = dummy; ro_buf = __v; __v }; { let __v: *mut msm_vidc_buffer = { {
}
(((((((((*(dummy)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) }; dummy = __v; __v } }; }
                    if !((!((list_is_head((((((&raw mut (*(ro_buf)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (((*(inst)).buffers).read_only).list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                    if (((*(ro_buf)).dmabuf) != ((*(vbuf)).dmabuf)) {
                        continue '__kf_loop_1;
                    }
                    print_vidc_buffer((((4 as i32)) as u32), ((b"low \0".as_ptr()) as *const u8), ((b"detach: found ro buf\0".as_ptr()) as *const u8), inst, ro_buf);
                    (*(ro_buf)).attach = (*(vbuf)).attach;
                    (*(vbuf)).attach = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf_attachment);
                    break '__lbl_exit;
                }
            }
        }
        print_vidc_buffer((((4 as i32)) as u32), ((b"low \0".as_ptr()) as *const u8), ((b"detach\0".as_ptr()) as *const u8), inst, vbuf);
        if ((!((*(vbuf)).attach).is_null()) && (!((*(vbuf)).dmabuf).is_null())) {
            (if ((((!(core).is_null()) && (!((*(core)).mem_ops).is_null()))) && (((*((*(core)).mem_ops)).dma_buf_detach).is_some())) { (((*((*(core)).mem_ops)).dma_buf_detach).unwrap_unchecked())(core, (((*(vbuf)).dmabuf) as *mut dma_buf), (*(vbuf)).attach) } else { (0 as i32) });
            (*(vbuf)).attach = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf_attachment);
        }
    } // label: exit
    (*(vbuf)).dmabuf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (*(vbuf)).inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    return;
}

// source line 171
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vb2_map_dmabuf(mut buf_priv: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut buf: *mut msm_vidc_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer);
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut inst: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut ro_buf: *mut msm_vidc_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer);
    let mut dummy: *mut msm_vidc_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer);
    '__lbl_exit: {
        rc = (0 as i32);
        buf = ((buf_priv) as *mut msm_vidc_buffer);
        if (((!(!(buf).is_null()))) || ((!(!((*(buf)).inst).is_null())))) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vb2_map_dmabuf\0".as_ptr()) as *const u8)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        inst = (*(buf)).inst;
        inst = get_inst_ref(g_core, inst);
        if (!(!(inst).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid inst\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vb2_map_dmabuf\0".as_ptr()) as *const u8)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        core = (((*(inst)).core) as *mut msm_vidc_core);
        if (((((is_decode_session(inst)) as i32)) != 0) && ((((is_output_buffer((*(buf)).r#type)) as i32)) != 0)) {
            {
                { { let __v: *mut msm_vidc_buffer = { {
}
((((((((*((((&raw mut (((*(inst)).buffers).read_only).list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) }; ro_buf = __v; __v }; { let __v: *mut msm_vidc_buffer = { {
}
(((((((((*(ro_buf)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) }; dummy = __v; __v } };
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut msm_vidc_buffer = dummy; ro_buf = __v; __v }; { let __v: *mut msm_vidc_buffer = { {
}
(((((((((*(dummy)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) }; dummy = __v; __v } }; }
                    if !((!((list_is_head((((((&raw mut (*(ro_buf)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (((*(inst)).buffers).read_only).list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                    if (((*(ro_buf)).dmabuf) != ((*(buf)).dmabuf)) {
                        continue '__kf_loop_1;
                    }
                    print_vidc_buffer((((4 as i32)) as u32), ((b"low \0".as_ptr()) as *const u8), ((b"map: found ro buf\0".as_ptr()) as *const u8), inst, ro_buf);
                    (*(buf)).sg_table = (*(ro_buf)).sg_table;
                    (*(buf)).device_addr = (*(ro_buf)).device_addr;
                    (*(ro_buf)).sg_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table);
                    break '__lbl_exit;
                }
            }
        }
        (*(buf)).sg_table = (if ((((!(core).is_null()) && (!((*(core)).mem_ops).is_null()))) && (((*((*(core)).mem_ops)).dma_buf_map_attachment).is_some())) { (((*((*(core)).mem_ops)).dma_buf_map_attachment).unwrap_unchecked())(core, (*(buf)).attach) } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table) });
        if (((!(!((*(buf)).sg_table).is_null()))) || ((!(!((*((*(buf)).sg_table)).sgl).is_null())))) {
            (*(buf)).sg_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table);
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: failed to map. %s: %s: idx %2d size %8d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), buf_name((*(buf)).r#type), buf_region_name((*(buf)).region), (*(buf)).index, (*(buf)).buffer_size) };
                }
            }
            inst_unlock(inst, ((b"msm_vb2_map_dmabuf\0".as_ptr()) as *const u8));
            msm_vidc_print_core_info(core);
            inst_lock(inst, ((b"msm_vb2_map_dmabuf\0".as_ptr()) as *const u8));
            if (((msm_vidc_enable_bugon) & ((((8 as i32)) as u32)))) != 0 {
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: force bugon for map failure\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vb2_map_dmabuf\0".as_ptr()) as *const u8)) };
                    }
                }
                {
                    {
                        {
                            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: bug on\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8)) };
                            }
                        }
                        {
                            {
                                __kabi_asm_msm_video_msm_vidc_vb2_1();
                                {
                                    {
                                    }
                                    core::hint::unreachable_unchecked();
                                }
                            }
                        }
                    }
                }
            }
            rc = ((12 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        (*(buf)).device_addr = (*((*((*(buf)).sg_table)).sgl)).dma_address;
        print_vidc_buffer((((2 as i32)) as u32), ((b"high\0".as_ptr()) as *const u8), ((b"map\0".as_ptr()) as *const u8), inst, buf);
    } // label: exit
    if (rc) != 0 {
        msm_vidc_change_state(inst, (((5 as i32)) as u32), ((b"msm_vb2_map_dmabuf\0".as_ptr()) as *const u8));
    }
    put_inst(inst);
    return rc;
    0 as i32
}

// source line 234
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vb2_unmap_dmabuf(mut buf_priv: *mut core::ffi::c_void) {
    let mut vbuf: *mut msm_vidc_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer);
    let mut ro_buf: *mut msm_vidc_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer);
    let mut dummy: *mut msm_vidc_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer);
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut inst: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    '__lbl_exit: {
        vbuf = ((buf_priv) as *mut msm_vidc_buffer);
        if (((!(!(vbuf).is_null()))) || ((!(!((*(vbuf)).inst).is_null())))) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vb2_unmap_dmabuf\0".as_ptr()) as *const u8)) };
                }
            }
            return;
        }
        inst = (*(vbuf)).inst;
        if (((!(!(inst).is_null()))) || ((!(!((*(inst)).core).is_null())))) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params %pK\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vb2_unmap_dmabuf\0".as_ptr()) as *const u8), inst) };
                }
            }
            return;
        }
        core = (((*(inst)).core) as *mut msm_vidc_core);
        if (((((is_decode_session(inst)) as i32)) != 0) && ((((is_output_buffer((*(vbuf)).r#type)) as i32)) != 0)) {
            {
                { { let __v: *mut msm_vidc_buffer = { {
}
((((((((*((((&raw mut (((*(inst)).buffers).read_only).list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) }; ro_buf = __v; __v }; { let __v: *mut msm_vidc_buffer = { {
}
(((((((((*(ro_buf)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) }; dummy = __v; __v } };
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut msm_vidc_buffer = dummy; ro_buf = __v; __v }; { let __v: *mut msm_vidc_buffer = { {
}
(((((((((*(dummy)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) }; dummy = __v; __v } }; }
                    if !((!((list_is_head((((((&raw mut (*(ro_buf)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (((*(inst)).buffers).read_only).list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                    if (((*(ro_buf)).dmabuf) != ((*(vbuf)).dmabuf)) {
                        continue '__kf_loop_1;
                    }
                    print_vidc_buffer((((4 as i32)) as u32), ((b"low \0".as_ptr()) as *const u8), ((b"unmap: found ro buf\0".as_ptr()) as *const u8), inst, ro_buf);
                    (*(ro_buf)).sg_table = (*(vbuf)).sg_table;
                    (*(vbuf)).sg_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table);
                    (*(vbuf)).device_addr = (0 as u64);
                    break '__lbl_exit;
                }
            }
        }
        print_vidc_buffer((((2 as i32)) as u32), ((b"high\0".as_ptr()) as *const u8), ((b"unmap\0".as_ptr()) as *const u8), inst, vbuf);
        if ((!((*(vbuf)).attach).is_null()) && (!((*(vbuf)).sg_table).is_null())) {
            (if ((((!(core).is_null()) && (!((*(core)).mem_ops).is_null()))) && (((*((*(core)).mem_ops)).dma_buf_unmap_attachment).is_some())) { (((*((*(core)).mem_ops)).dma_buf_unmap_attachment).unwrap_unchecked())(core, (*(vbuf)).attach, (*(vbuf)).sg_table) } else { (0 as i32) });
            (*(vbuf)).sg_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table);
            (*(vbuf)).device_addr = (0 as u64);
        }
    } // label: exit
    return;
}

// source line 275
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vb2_queue_setup(mut q: *mut vb2_queue, mut num_buffers: *mut u32, mut num_planes: *mut u32, mut sizes: *mut u32, mut alloc_devs: *mut *mut device) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut inst: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut port: i32 = 0 as i32;
    let mut f: *mut v4l2_format = (core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_format);
    let mut buffer_type: u32 = (0 as u32);
    let mut region: u32 = (0 as u32);
    let mut cb: *mut context_bank_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut context_bank_info);
    let mut buffers: *mut msm_vidc_buffers = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffers);
    if (((((((((!(!(q).is_null()))) || ((!(!(num_buffers).is_null()))))) || ((!(!(num_planes).is_null()))))) || ((!(!(sizes).is_null()))))) || ((!(!((*(q)).drv_priv).is_null())))) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params, q = %pK, %pK, %pK\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vb2_queue_setup\0".as_ptr()) as *const u8), q, num_buffers, num_planes) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    inst = (((*(q)).drv_priv) as *mut msm_vidc_inst);
    if (((!(!(inst).is_null()))) || ((!(!((*(inst)).core).is_null())))) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params %pK\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vb2_queue_setup\0".as_ptr()) as *const u8), inst) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    core = (((*(inst)).core) as *mut msm_vidc_core);
    if is_state(inst, (((3 as i32)) as u32)) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid state %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vb2_queue_setup\0".as_ptr()) as *const u8), (*(inst)).state) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    port = v4l2_type_to_driver_port(inst, (*(q)).r#type, ((b"msm_vb2_queue_setup\0".as_ptr()) as *const u8));
    if ((port) < ((0 as i32))) {
        return ((22 as i32)).wrapping_neg();
    }
    if (!((*(inst)).caps_list_prepared)) {
        rc = msm_vidc_prepare_dependency_list(inst);
        if (rc) != 0 {
            return rc;
        }
        (*(inst)).caps_list_prepared = ((1 as i32)) != 0;
    }
    if (((((((is_encode_session(inst)) as i32)) != 0) && (((port) == ((1 as i32)))))) || ((((((is_decode_session(inst)) as i32)) != 0) && (((port) == ((0 as i32))))))) {
        rc = msm_vidc_adjust_v4l2_properties(inst);
        if (rc) != 0 {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: failed to adjust properties\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vb2_queue_setup\0".as_ptr()) as *const u8)) };
                }
            }
            return rc;
        }
    }
    if ((((*(num_planes))) != 0) && (((((port) == ((0 as i32)))) || (((port) == ((1 as i32))))))) {
        f = (((((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset((port) as isize))) as *mut v4l2_format);
        if (((*(num_planes))) != (((core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).num_planes)) as *const u8)) as u32))) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: requested num_planes %d not supported %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vb2_queue_setup\0".as_ptr()) as *const u8), (*(num_planes)), ((core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).num_planes)) as *const u8)) as i32)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        if (((*(sizes).wrapping_offset(((0 as i32)) as isize))) < (core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset((port) as isize))).fmt).pix_mp).plane_fmt)) as *mut v4l2_plane_pix_format)).wrapping_offset(((0 as i32)) as isize))).sizeimage)) as *const u32))) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: requested size %d not acceptable\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vb2_queue_setup\0".as_ptr()) as *const u8), (*(sizes).wrapping_offset(((0 as i32)) as isize))) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
    }
    buffer_type = v4l2_type_to_driver((*(q)).r#type, ((b"msm_vb2_queue_setup\0".as_ptr()) as *const u8));
    if (!((buffer_type) != 0)) {
        return ((22 as i32)).wrapping_neg();
    }
    rc = msm_vidc_free_buffers(inst, buffer_type);
    if (rc) != 0 {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: failed to free buffers, type %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vb2_queue_setup\0".as_ptr()) as *const u8), v4l2_type_name((*(q)).r#type)) };
            }
        }
        return rc;
    }
    buffers = msm_vidc_get_buffers(inst, buffer_type, ((b"msm_vb2_queue_setup\0".as_ptr()) as *const u8));
    if (!(!(buffers).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(buffers)).min_count = (((if ((((!(core).is_null()) && (!((*(core)).session_ops).is_null()))) && (((*((*(core)).session_ops)).min_count).is_some())) { (((*((*(core)).session_ops)).min_count).unwrap_unchecked())(inst, buffer_type) } else { (0 as i32) })) as u32);
    (*(buffers)).extra_count = (((if ((((!(core).is_null()) && (!((*(core)).session_ops).is_null()))) && (((*((*(core)).session_ops)).extra_count).is_some())) { (((*((*(core)).session_ops)).extra_count).unwrap_unchecked())(inst, buffer_type) } else { (0 as i32) })) as u32);
    if (((*(num_buffers))) < ((((*(buffers)).min_count).wrapping_add((*(buffers)).extra_count)))) {
        (*(num_buffers)) = (((*(buffers)).min_count).wrapping_add((*(buffers)).extra_count));
    }
    (*(buffers)).actual_count = (*(num_buffers));
    (*(num_planes)) = (((1 as i32)) as u32);
    (*(buffers)).size = (((if ((((!(core).is_null()) && (!((*(core)).session_ops).is_null()))) && (((*((*(core)).session_ops)).buffer_size).is_some())) { (((*((*(core)).session_ops)).buffer_size).unwrap_unchecked())(inst, buffer_type) } else { (0 as i32) })) as u32);
    if ((((port) == ((0 as i32)))) || (((port) == ((1 as i32))))) {
        core::ptr::write_unaligned(((&raw mut ((*((((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset((port) as isize))).fmt).pix_mp).plane_fmt)) as *mut v4l2_plane_pix_format)).wrapping_offset(((0 as i32)) as isize))).sizeimage)) as *mut u32, (*(buffers)).size);
        (*(sizes).wrapping_offset(((0 as i32)) as isize)) = core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset((port) as isize))).fmt).pix_mp).plane_fmt)) as *mut v4l2_plane_pix_format)).wrapping_offset(((0 as i32)) as isize))).sizeimage)) as *const u32);
    } else {
        if ((port) == ((3 as i32))) {
            core::ptr::write_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset((port) as isize))).fmt).meta).buffersize)) as *mut u32, (*(buffers)).size);
            (*(sizes).wrapping_offset(((0 as i32)) as isize)) = core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset((port) as isize))).fmt).meta).buffersize)) as *const u32);
        } else {
            if ((port) == ((2 as i32))) {
                core::ptr::write_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset((port) as isize))).fmt).meta).buffersize)) as *mut u32, (*(buffers)).size);
                if (((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((104 as i32)) as isize))).value) != 0 {
                    (*(sizes).wrapping_offset(((0 as i32)) as isize)) = ((((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((104 as i32)) as isize))).value).wrapping_mul(((core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset((port) as isize))).fmt).meta).buffersize)) as *const u32)) as i64)))) as u32);
                } else {
                    (*(sizes).wrapping_offset(((0 as i32)) as isize)) = core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset((port) as isize))).fmt).meta).buffersize)) as *const u32);
                }
            }
        }
    }
    rc = msm_vidc_allocate_buffers(inst, buffer_type, (*(num_buffers)));
    if (rc) != 0 {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: failed to allocate buffers, type %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vb2_queue_setup\0".as_ptr()) as *const u8), v4l2_type_name((*(q)).r#type)) };
            }
        }
        return rc;
    }
    region = (if ((((!(core).is_null()) && (!((*(core)).mem_ops).is_null()))) && (((*((*(core)).mem_ops)).buffer_region).is_some())) { (((*((*(core)).mem_ops)).buffer_region).unwrap_unchecked())(inst, buffer_type) } else { (0 as u32) });
    cb = msm_vidc_get_context_bank_for_region(core, region);
    if (!(!(cb).is_null())) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: Failed to get context bank device\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vb2_queue_setup\0".as_ptr()) as *const u8)) };
            }
        }
        return ((5 as i32)).wrapping_neg();
    }
    (*(q)).dev = (*(cb)).dev;
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: queue_setup: type %s num_buffers %d sizes[0] %d cb %s\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), v4l2_type_name((*(q)).r#type), (*(num_buffers)), (*(sizes).wrapping_offset(((0 as i32)) as isize)), (*(cb)).name) };
        }
    }
    return rc;
}

// source line 403
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vb2_start_streaming(mut q: *mut vb2_queue, mut count: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut inst: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    '__lbl_exit: {
        rc = (0 as i32);
        if (((!(!(q).is_null()))) || ((!(!((*(q)).drv_priv).is_null())))) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid input, q = %pK\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vb2_start_streaming\0".as_ptr()) as *const u8), q) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        inst = (((*(q)).drv_priv) as *mut msm_vidc_inst);
        if (((!(!(inst).is_null()))) || ((!(!((*(inst)).core).is_null())))) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vb2_start_streaming\0".as_ptr()) as *const u8)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        rc = (((*(inst)).event_handle).unwrap_unchecked())(inst, (((4 as i32)) as u32), ((q) as *mut core::ffi::c_void));
        if (rc) != 0 {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: Streamon: %s failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), v4l2_type_name((*(q)).r#type)) };
                }
            }
            msm_vidc_change_state(inst, (((5 as i32)) as u32), ((b"msm_vb2_start_streaming\0".as_ptr()) as *const u8));
            break '__lbl_exit;
        }
    } // label: exit
    return rc;
    0 as i32
}

// source line 429
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_start_streaming(mut inst: *mut msm_vidc_inst, mut q: *mut vb2_queue) -> i32 {
    let mut buf_type: u32 = 0 as u32;
    let mut rc: i32 = (0 as i32);
    if (((((*(q)).r#type) == ((((14 as i32)) as u32)))) || ((((*(q)).r#type) == ((((13 as i32)) as u32))))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: nothing to start on %s\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_start_streaming\0".as_ptr()) as *const u8), v4l2_type_name((*(q)).r#type)) };
            }
        }
        return (0 as i32);
    }
    if (((((*(q)).r#type) != ((((10 as i32)) as u32)))) && ((((*(q)).r#type) != ((((9 as i32)) as u32))))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid type %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_start_streaming\0".as_ptr()) as *const u8), (*(q)).r#type) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (((!(is_decode_session(inst)))) && ((!(is_encode_session(inst))))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid session %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_start_streaming\0".as_ptr()) as *const u8), (*(inst)).domain) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: Streamon: %s\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), v4l2_type_name((*(q)).r#type)) };
        }
    }
    if (!((*(inst)).once_per_session_set)) {
        (*(inst)).once_per_session_set = ((1 as i32)) != 0;
        rc = msm_vidc_session_set_codec(inst);
        if (rc) != 0 {
            return rc;
        }
        rc = msm_vidc_session_set_secure_mode(inst);
        if (rc) != 0 {
            return rc;
        }
        if is_encode_session(inst) {
            rc = msm_vidc_alloc_and_queue_session_internal_buffers(inst, (((8 as i32)) as u32));
            if (rc) != 0 {
                return rc;
            }
        } else {
            if is_decode_session(inst) {
                rc = msm_vidc_session_set_default_header(inst);
                if (rc) != 0 {
                    return rc;
                }
                rc = msm_vidc_alloc_and_queue_session_internal_buffers(inst, (((13 as i32)) as u32));
                if (rc) != 0 {
                    return rc;
                }
            }
        }
    }
    if is_decode_session(inst) {
        ((*(inst)).decode_batch).enable = msm_vidc_allow_decode_batch(inst);
    }
    msm_vidc_allow_dcvs(inst);
    msm_vidc_power_data_reset(inst);
    if (((*(q)).r#type) == ((((10 as i32)) as u32))) {
        if is_decode_session(inst) {
            rc = msm_vdec_streamon_input(inst);
        } else {
            if is_encode_session(inst) {
                rc = msm_venc_streamon_input(inst);
            }
        }
    } else {
        if (((*(q)).r#type) == ((((9 as i32)) as u32))) {
            if is_decode_session(inst) {
                rc = msm_vdec_streamon_output(inst);
            } else {
                if is_encode_session(inst) {
                    rc = msm_venc_streamon_output(inst);
                }
            }
        }
    }
    if (rc) != 0 {
        return rc;
    }
    msm_vidc_print_buffer_info(inst);
    msm_vidc_print_memory_stats(inst);
    buf_type = v4l2_type_to_driver((*(q)).r#type, ((b"msm_vidc_start_streaming\0".as_ptr()) as *const u8));
    if (!((buf_type) != 0)) {
        return ((22 as i32)).wrapping_neg();
    }
    rc = msm_vidc_queue_deferred_buffers(inst, buf_type);
    if (rc) != 0 {
        return rc;
    }
    if (!((((*(inst)).stats).time_ms) != 0)) {
        ((*(inst)).stats).time_ms = { let __a: u64 = { let __a: u64 = ktime_get_ns(); let __b: u64 = (((1000 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }; let __b: u64 = (((1000 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    }
    rc = schedule_stats_work(inst);
    if (rc) != 0 {
        return rc;
    }
    if (((((((*(q)).r#type) == ((((10 as i32)) as u32)))) && ((((vb2_queue::__bf_get_streaming(((((*((((&raw mut (*(inst)).bufq)) as *mut buf_queue)).wrapping_offset(((1 as i32)) as isize))).vb2q) as *const vb2_queue))) as i32)) != 0))) || ((((((*(q)).r#type) == ((((9 as i32)) as u32)))) && ((((vb2_queue::__bf_get_streaming(((((*((((&raw mut (*(inst)).bufq)) as *mut buf_queue)).wrapping_offset(((0 as i32)) as isize))).vb2q) as *const vb2_queue))) as i32)) != 0)))) {
        rc = msm_vidc_get_properties(inst);
        if (rc) != 0 {
            return rc;
        }
    }
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: Streamon: %s successful\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), v4l2_type_name((*(q)).r#type)) };
        }
    }
    return rc;
}

// source line 531
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_stop_streaming(mut inst: *mut msm_vidc_inst, mut q: *mut vb2_queue) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (((((*(q)).r#type) == ((((14 as i32)) as u32)))) || ((((*(q)).r#type) == ((((13 as i32)) as u32))))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: nothing to stop on %s\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_stop_streaming\0".as_ptr()) as *const u8), v4l2_type_name((*(q)).r#type)) };
            }
        }
        return (0 as i32);
    }
    if (((((*(q)).r#type) != ((((10 as i32)) as u32)))) && ((((*(q)).r#type) != ((((9 as i32)) as u32))))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid type %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_stop_streaming\0".as_ptr()) as *const u8), (*(q)).r#type) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (((!(is_decode_session(inst)))) && ((!(is_encode_session(inst))))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid session %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_stop_streaming\0".as_ptr()) as *const u8), (*(inst)).domain) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: Streamoff: %s\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), v4l2_type_name((*(q)).r#type)) };
        }
    }
    if (((*(q)).r#type) == ((((10 as i32)) as u32))) {
        if is_decode_session(inst) {
            rc = msm_vdec_streamoff_input(inst);
        } else {
            if is_encode_session(inst) {
                rc = msm_venc_streamoff_input(inst);
            }
        }
    } else {
        if (((*(q)).r#type) == ((((9 as i32)) as u32))) {
            if is_decode_session(inst) {
                rc = msm_vdec_streamoff_output(inst);
            } else {
                if is_encode_session(inst) {
                    rc = msm_venc_streamoff_output(inst);
                }
            }
        }
    }
    if (rc) != 0 {
        return rc;
    }
    if (((*(q)).r#type) == ((((10 as i32)) as u32))) {
        msm_vidc_flush_ts(inst);
        msm_vidc_flush_buffer_stats(inst);
    }
    msm_vidc_print_memory_stats(inst);
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: Streamoff: %s successful\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), v4l2_type_name((*(q)).r#type)) };
        }
    }
    return rc;
}

// source line 580
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vb2_stop_streaming(mut q: *mut vb2_queue) {
    let mut inst: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut rc: i32 = (0 as i32);
    if (((!(!(q).is_null()))) || ((!(!((*(q)).drv_priv).is_null())))) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid input, q = %pK\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vb2_stop_streaming\0".as_ptr()) as *const u8), q) };
            }
        }
        return;
    }
    inst = (((*(q)).drv_priv) as *mut msm_vidc_inst);
    if (!(!(inst).is_null())) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vb2_stop_streaming\0".as_ptr()) as *const u8)) };
            }
        }
        return;
    }
    rc = (((*(inst)).event_handle).unwrap_unchecked())(inst, (((5 as i32)) as u32), ((q) as *mut core::ffi::c_void));
    if (rc) != 0 {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: Streamoff: %s failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), v4l2_type_name((*(q)).r#type)) };
            }
        }
        msm_vidc_change_state(inst, (((5 as i32)) as u32), ((b"msm_vb2_stop_streaming\0".as_ptr()) as *const u8));
    }
    return;
}

// source line 604
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vb2_buf_queue(mut vb2: *mut vb2_buffer) {
    let mut rc: i32 = 0 as i32;
    let mut inst: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut timestamp_us: u64 = 0 as u64;
    let mut ktime_ns: u64 = 0 as u64;
    '__lbl_exit: {
        rc = (0 as i32);
        timestamp_us = (0 as u64);
        ktime_ns = ktime_get_ns();
        if (!(!(vb2).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vb2_buf_queue\0".as_ptr()) as *const u8)) };
                }
            }
            return;
        }
        inst = ((vb2_get_drv_priv((*(vb2)).vb2_queue)) as *mut msm_vidc_inst);
        if (((!(!(inst).is_null()))) || ((!(!((*(inst)).core).is_null())))) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vb2_buf_queue\0".as_ptr()) as *const u8)) };
                }
            }
            return;
        }
        core = (((*(inst)).core) as *mut msm_vidc_core);
        if (((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((42 as i32)) as isize))).value) != 0 {
            (*(inst)).request = ((1 as i32)) != 0;
            rc = v4l2_ctrl_request_setup(((*(vb2)).req_obj).req, (((&raw mut (*(inst)).ctrl_handler)) as *mut v4l2_ctrl_handler));
            (*(inst)).request = ((0 as i32)) != 0;
            v4l2_ctrl_request_complete(((*(vb2)).req_obj).req, (((&raw mut (*(inst)).ctrl_handler)) as *mut v4l2_ctrl_handler));
            if (rc) != 0 {
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: request setup failed, error %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vb2_buf_queue\0".as_ptr()) as *const u8), rc) };
                    }
                }
                break '__lbl_exit;
            }
        }
        if (!((((*((((&raw mut (*(vb2)).planes)) as *mut vb2_plane)).wrapping_offset(((0 as i32)) as isize))).bytesused) != 0)) {
            if (((*(vb2)).r#type) == ((((10 as i32)) as u32))) {
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: zero bytesused input buffer not supported\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vb2_buf_queue\0".as_ptr()) as *const u8)) };
                    }
                }
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_exit;
            }
            if (((((((*(vb2)).r#type) == ((((13 as i32)) as u32)))) && ((((is_any_meta_tx_out_enabled(inst)) as i32)) != 0))) || ((((((*(vb2)).r#type) == ((((14 as i32)) as u32)))) && ((((is_any_meta_tx_inp_enabled(inst)) as i32)) != 0)))) {
                ((*((((&raw mut (*(vb2)).planes)) as *mut vb2_plane)).wrapping_offset(((0 as i32)) as isize))).bytesused = ((*((((&raw mut (*(vb2)).planes)) as *mut vb2_plane)).wrapping_offset(((0 as i32)) as isize))).length;
            }
        }
        if (((((is_encode_session(inst)) as i32)) != 0) && ((((*(vb2)).r#type) == ((((10 as i32)) as u32))))) {
            timestamp_us = div_u64((*(vb2)).timestamp, (((1000 as i32)) as u32));
            msm_vidc_set_auto_framerate(inst, timestamp_us);
        }
        if (((*(vb2)).r#type) == ((((10 as i32)) as u32))) {
            rc = msm_vidc_update_input_rate(inst, div_u64(ktime_ns, (((1000 as i32)) as u32)));
            if (rc) != 0 {
                break '__lbl_exit;
            }
        }
        if is_decode_session(inst) {
            rc = msm_vdec_qbuf(inst, vb2);
        } else {
            if is_encode_session(inst) {
                rc = msm_venc_qbuf(inst, vb2);
            } else {
                rc = ((22 as i32)).wrapping_neg();
            }
        }
        if (rc) != 0 {
            print_vb2_buffer(((b"failed vb2-qbuf\0".as_ptr()) as *const u8), inst, vb2);
            break '__lbl_exit;
        }
    } // label: exit
    if (rc) != 0 {
        msm_vidc_change_state(inst, (((5 as i32)) as u32), ((b"msm_vb2_buf_queue\0".as_ptr()) as *const u8));
        vb2_buffer_done(vb2, (((6 as i32)) as u32));
    }
}

// source line 701
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vb2_buf_out_validate(mut vb: *mut vb2_buffer) -> i32 {
    let mut vbuf: *mut vb2_v4l2_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vb2_v4l2_buffer);
    if (!(!(vb).is_null())) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid vb\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vb2_buf_out_validate\0".as_ptr()) as *const u8)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    vbuf = { {
}
(((((((vb) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut vb2_v4l2_buffer) };
    (*(vbuf)).field = (((1 as i32)) as u32);
    return (0 as i32);
}

// source line 715
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vb2_request_complete(mut vb: *mut vb2_buffer) {
    let mut inst: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    if (!(!(vb).is_null())) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid vb\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vb2_request_complete\0".as_ptr()) as *const u8)) };
            }
        }
        return;
    }
    inst = ((vb2_get_drv_priv((*(vb)).vb2_queue)) as *mut msm_vidc_inst);
    if (!(!(inst).is_null())) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid inst\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vb2_request_complete\0".as_ptr()) as *const u8)) };
            }
        }
        return;
    }
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: vb type %d, index %d\n\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vb2_request_complete\0".as_ptr()) as *const u8), (*(vb)).r#type, (*(vb)).index) };
        }
    }
    v4l2_ctrl_request_complete(((*(vb)).req_obj).req, (((&raw mut (*(inst)).ctrl_handler)) as *mut v4l2_ctrl_handler));
}

