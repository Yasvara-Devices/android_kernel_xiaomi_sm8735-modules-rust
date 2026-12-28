// ===========================================================================
// LAYER 1: Module Core Logic — qcedev_smmu
// Source: qcom/opensource/securemsm-kernel/crypto-qti/qcedev_smmu.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 19
unsafe extern "C" fn qcedev_setup_context_bank(mut cb: *mut context_bank_info, mut dev: *mut device) -> i32 {
    if (((!(!(dev).is_null()))) || ((!(!(cb).is_null())))) {
        { {
}
_printk(((b"\x013%s err: invalid input params\n\0".as_ptr()) as *const u8), ((b"qcedev_setup_context_bank\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    (*(cb)).dev = dev;
    if (!(!((*(dev)).dma_parms).is_null())) {
        (*(dev)).dma_parms = ((devm_kzalloc(dev, (16u64), (3264 as u32))) as *mut device_dma_parameters);
        if (!(!((*(dev)).dma_parms).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
    }
    dma_set_max_seg_size(dev, (((4294967295 as u64)) as u32));
    dma_set_seg_boundary(dev, (18446744073709551615 as u64));
    return (0 as i32);
}

// source line 40
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qcedev_parse_context_bank(mut pdev: *mut platform_device) -> i32 {
    let mut podev: *mut qcedev_control = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcedev_control);
    let mut cb: *mut context_bank_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut context_bank_info);
    let mut np: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut rc: i32 = 0 as i32;
    '__lbl_err_setup_cb: {
        cb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut context_bank_info);
        np = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
        rc = (0 as i32);
        if (!(!(pdev).is_null())) {
            { {
}
_printk(((b"\x013%s err: invalid platform devices\n\0".as_ptr()) as *const u8), ((b"qcedev_parse_context_bank\0".as_ptr()) as *const u8)) };
            return ((22 as i32)).wrapping_neg();
        }
        if (!(!(((*(pdev)).dev).parent).is_null())) {
            { {
}
_printk(((b"\x013%s err: failed to find a parent for %s\n\0".as_ptr()) as *const u8), ((b"qcedev_parse_context_bank\0".as_ptr()) as *const u8), dev_name((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device))) };
            return ((22 as i32)).wrapping_neg();
        }
        podev = ((dev_get_drvdata(((((*(pdev)).dev).parent) as *const device))) as *mut qcedev_control);
        np = ((*(pdev)).dev).of_node;
        cb = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), (56u64), (3264 as u32))) as *mut context_bank_info);
        if (!(!(cb).is_null())) {
            { {
}
_printk(((b"\x013%s ERROR = Failed to allocate cb\n\0".as_ptr()) as *const u8), ((b"qcedev_parse_context_bank\0".as_ptr()) as *const u8)) };
            return ((12 as i32)).wrapping_neg();
        }
        INIT_LIST_HEAD((((&raw mut (*(cb)).list)) as *mut list_head));
        list_add_tail((((&raw mut (*(cb)).list)) as *mut list_head), (((&raw mut (*(podev)).context_banks)) as *mut list_head));
        rc = of_property_read_string(((np) as *const device_node), ((b"label\0".as_ptr()) as *const u8), (((&raw mut (*(cb)).name)) as *mut *const u8));
        if (rc) != 0 {
            (0 as i32);
        }
        (*(cb)).is_secure = of_property_read_bool(((np) as *const device_node), ((b"qcom,secure-context-bank\0".as_ptr()) as *const u8));
        rc = qcedev_setup_context_bank(cb, (((&raw mut (*(pdev)).dev)) as *mut device));
        if (rc) != 0 {
            { {
}
_printk(((b"\x013%s err: cannot setup context bank %d\n\0".as_ptr()) as *const u8), ((b"qcedev_parse_context_bank\0".as_ptr()) as *const u8), rc) };
            break '__lbl_err_setup_cb;
        }
        return (0 as i32);
    } // label: err_setup_cb
    list_del((((&raw mut (*(cb)).list)) as *mut list_head));
    devm_kfree((((&raw mut (*(pdev)).dev)) as *mut device), ((cb) as *const core::ffi::c_void));
    return rc;
    0 as i32
}

// source line 88
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qcedev_mem_new_client(mut mtype: u32) -> *mut qcedev_mem_client {
    let mut mem_client: *mut qcedev_mem_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcedev_mem_client);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_err: {
        mem_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcedev_mem_client);
        if ((mtype) != ((0 as u32))) {
            { {
}
_printk(((b"\x013%s: err: Mem type not supported\n\0".as_ptr()) as *const u8), ((b"qcedev_mem_new_client\0".as_ptr()) as *const u8)) };
            break '__lbl_err;
        }
        mem_client = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut qcedev_mem_client);
        if (!(!(mem_client).is_null())) {
            break '__lbl_err;
        }
        (*(mem_client)).mtype = mtype;
        return mem_client;
    } // label: err
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcedev_mem_client);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcedev_mem_client)
}

// source line 107
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qcedev_mem_delete_client(mut mem_client: *mut qcedev_mem_client) {
    kfree(((mem_client) as *const core::ffi::c_void));
}

// source line 112
unsafe extern "C" fn is_iommu_present(mut qce_hndl: *mut qcedev_handle) -> bool {
    return (!((list_empty((((((&raw mut (*((*(qce_hndl)).cntl)).context_banks)) as *mut list_head)) as *const list_head))) != 0));
}

// source line 117
unsafe extern "C" fn get_context_bank(mut qce_hndl: *mut qcedev_handle, mut is_secure: bool) -> *mut context_bank_info {
    let mut podev: *mut qcedev_control = (*(qce_hndl)).cntl;
    let mut cb: *mut context_bank_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut context_bank_info);
    let mut r#match: *mut context_bank_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut context_bank_info);
    {
        cb = { {
}
((((((((*((((&raw mut (*(podev)).context_banks)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut context_bank_info) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut context_bank_info = { {
}
(((((((((*(cb)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut context_bank_info) }; cb = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(cb)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(podev)).context_banks)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((((*(cb)).is_secure) as i32)) == (((is_secure) as i32))) {
                r#match = cb;
                break '__kf_loop_1;
            }
        }
    }
    return r#match;
}

// source line 132
unsafe extern "C" fn ion_map_buffer(mut qce_hndl: *mut qcedev_handle, mut mem_client: *mut qcedev_mem_client, mut fd: i32, mut fd_size: u32, mut binfo: *mut qcedev_reg_buf_info) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut buf: *mut dma_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
    let mut attach: *mut dma_buf_attachment = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf_attachment);
    let mut table: *mut sg_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table);
    let mut cb: *mut context_bank_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut context_bank_info);
    '__lbl_map_err: {
        '__lbl_map_table_err: {
            '__lbl_map_sg_err: {
                rc = (0 as i32);
                buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
                attach = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf_attachment);
                table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table);
                cb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut context_bank_info);
                buf = dma_buf_get(fd);
                if IS_ERR_OR_NULL(((buf) as *const core::ffi::c_void)) {
                    return ((22 as i32)).wrapping_neg();
                }
                if is_iommu_present(qce_hndl) {
                    cb = get_context_bank(qce_hndl, (!(mem_buf_dma_buf_exclusive_owner(buf))));
                    if (!(!(cb).is_null())) {
                        { {
}
_printk(((b"\x013%s: err: failed to get context bank info\n\0".as_ptr()) as *const u8), ((b"ion_map_buffer\0".as_ptr()) as *const u8)) };
                        rc = ((5 as i32)).wrapping_neg();
                        break '__lbl_map_err;
                    }
                    attach = dma_buf_attach(buf, (*(cb)).dev);
                    if IS_ERR_OR_NULL(((attach) as *const core::ffi::c_void)) {
                        rc = (({ let __kf_elvis = __kforge_ptr_err(((attach) as *const core::ffi::c_void)); if (__kf_elvis) != 0 { __kf_elvis } else { ((((12 as i32)).wrapping_neg()) as i64) } }) as i32);
                        { {
}
_printk(((b"\x013%s: err: failed to attach dmabuf\n\0".as_ptr()) as *const u8), ((b"ion_map_buffer\0".as_ptr()) as *const u8)) };
                        break '__lbl_map_err;
                    }
                    { let __lp = ((&raw mut (*(attach)).dma_map_attrs)) as *mut u64; let __old = *__lp; let __nv = (__old | ((131072 as u64))); *__lp = __nv; __nv };
                    table = dma_buf_map_attachment_unlocked(attach, (0 as u32));
                    if IS_ERR_OR_NULL(((table) as *const core::ffi::c_void)) {
                        rc = (({ let __kf_elvis = __kforge_ptr_err(((table) as *const core::ffi::c_void)); if (__kf_elvis) != 0 { __kf_elvis } else { ((((12 as i32)).wrapping_neg()) as i64) } }) as i32);
                        { {
}
_printk(((b"\x013%s: err: failed to map table\n\0".as_ptr()) as *const u8), ((b"ion_map_buffer\0".as_ptr()) as *const u8)) };
                        break '__lbl_map_table_err;
                    }
                    if !((*(table)).sgl).is_null() {
                        ((*(binfo)).ion_buf).iova = (*((*(table)).sgl)).dma_address;
                        ((*(binfo)).ion_buf).mapped_buf_size = (((*((*(table)).sgl)).dma_length) as u64);
                        if ((((*(binfo)).ion_buf).mapped_buf_size) < (((fd_size) as u64))) {
                            { {
}
_printk(((b"\x013%s: err: mapping failed, size mismatch\n\0".as_ptr()) as *const u8), ((b"ion_map_buffer\0".as_ptr()) as *const u8)) };
                            rc = ((12 as i32)).wrapping_neg();
                            break '__lbl_map_sg_err;
                        }
                    } else {
                        { {
}
_printk(((b"\x013%s: err: sg list is NULL\n\0".as_ptr()) as *const u8), ((b"ion_map_buffer\0".as_ptr()) as *const u8)) };
                        rc = ((12 as i32)).wrapping_neg();
                        break '__lbl_map_sg_err;
                    }
                    (((*(binfo)).ion_buf).mapping_info).dev = (*(cb)).dev;
                    (((*(binfo)).ion_buf).mapping_info).mapping = (*(cb)).mapping;
                    (((*(binfo)).ion_buf).mapping_info).table = table;
                    (((*(binfo)).ion_buf).mapping_info).attach = attach;
                    (((*(binfo)).ion_buf).mapping_info).buf = buf;
                    ((*(binfo)).ion_buf).ion_fd = fd;
                } else {
                    { {
}
_printk(((b"\x013%s: err: smmu not enabled\n\0".as_ptr()) as *const u8), ((b"ion_map_buffer\0".as_ptr()) as *const u8)) };
                    rc = ((5 as i32)).wrapping_neg();
                    break '__lbl_map_err;
                }
                return (0 as i32);
            } // label: map_sg_err
            dma_buf_unmap_attachment_unlocked(attach, table, (0 as u32));
        } // label: map_table_err
        dma_buf_detach(buf, attach);
    } // label: map_err
    dma_buf_put(buf);
    return rc;
    0 as i32
}

// source line 218
unsafe extern "C" fn ion_unmap_buffer(mut qce_hndl: *mut qcedev_handle, mut binfo: *mut qcedev_reg_buf_info) -> i32 {
    let mut mapping_info: *mut dma_mapping_info = (((&raw mut ((*(binfo)).ion_buf).mapping_info)) as *mut dma_mapping_info);
    if is_iommu_present(qce_hndl) {
        dma_buf_unmap_attachment_unlocked((*(mapping_info)).attach, (*(mapping_info)).table, (0 as u32));
        dma_buf_detach((*(mapping_info)).buf, (*(mapping_info)).attach);
        dma_buf_put((*(mapping_info)).buf);
    }
    return (0 as i32);
}

// source line 238
unsafe extern "C" fn qcedev_map_buffer(mut qce_hndl: *mut qcedev_handle, mut mem_client: *mut qcedev_mem_client, mut fd: i32, mut fd_size: u32, mut binfo: *mut qcedev_reg_buf_info) -> i32 {
    let mut rc: i32 = ((1 as i32)).wrapping_neg();
    match (((*(mem_client)).mtype) as i128) {
        0 => '__kf_sw_1: {
            rc = ion_map_buffer(qce_hndl, mem_client, fd, fd_size, binfo);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013%s: err: Mem type not supported\n\0".as_ptr()) as *const u8), ((b"qcedev_map_buffer\0".as_ptr()) as *const u8)) };
            break '__kf_sw_1;
        },
    }
    if (rc) != 0 {
        { {
}
_printk(((b"\x013%s: err: failed to map buffer\n\0".as_ptr()) as *const u8), ((b"qcedev_map_buffer\0".as_ptr()) as *const u8)) };
    }
    return rc;
}

// source line 259
unsafe extern "C" fn qcedev_unmap_buffer(mut qce_hndl: *mut qcedev_handle, mut mem_client: *mut qcedev_mem_client, mut binfo: *mut qcedev_reg_buf_info) -> i32 {
    let mut rc: i32 = ((1 as i32)).wrapping_neg();
    match (((*(mem_client)).mtype) as i128) {
        0 => '__kf_sw_1: {
            rc = ion_unmap_buffer(qce_hndl, binfo);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013%s: err: Mem type not supported\n\0".as_ptr()) as *const u8), ((b"qcedev_unmap_buffer\0".as_ptr()) as *const u8)) };
            break '__kf_sw_1;
        },
    }
    if (rc) != 0 {
        { {
}
_printk(((b"\x013%s: err: failed to unmap buffer\n\0".as_ptr()) as *const u8), ((b"qcedev_unmap_buffer\0".as_ptr()) as *const u8)) };
    }
    return rc;
}

// source line 280
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qcedev_check_and_map_buffer(mut handle: *mut core::ffi::c_void, mut fd: i32, mut offset: u32, mut fd_size: u32, mut vaddr: *mut u64) -> i32 {
    let mut found: bool = false;
    let mut binfo: *mut qcedev_reg_buf_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcedev_reg_buf_info);
    let mut temp: *mut qcedev_reg_buf_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcedev_reg_buf_info);
    let mut mem_client: *mut qcedev_mem_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcedev_mem_client);
    let mut qce_hndl: *mut qcedev_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcedev_handle);
    let mut rc: i32 = 0 as i32;
    let mut mapped_size: u64 = 0 as u64;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_error: {
        '__lbl_unmap: {
            found = ((0 as i32)) != 0;
            binfo = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcedev_reg_buf_info);
            temp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcedev_reg_buf_info);
            mem_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcedev_mem_client);
            qce_hndl = ((handle) as *mut qcedev_handle);
            rc = (0 as i32);
            mapped_size = (0 as u64);
            if (((((((!(!(handle).is_null()))) || ((!(!(vaddr).is_null()))))) || (((fd) < ((0 as i32)))))) || (((offset) >= (fd_size)))) {
                { {
}
_printk(((b"\x013%s: err: invalid input arguments\n\0".as_ptr()) as *const u8), ((b"qcedev_check_and_map_buffer\0".as_ptr()) as *const u8)) };
                return ((22 as i32)).wrapping_neg();
            }
            if (((!(!((*(qce_hndl)).cntl).is_null()))) || ((!(!((*((*(qce_hndl)).cntl)).mem_client).is_null())))) {
                { {
}
_printk(((b"\x013%s: err: invalid qcedev handle\n\0".as_ptr()) as *const u8), ((b"qcedev_check_and_map_buffer\0".as_ptr()) as *const u8)) };
                return ((22 as i32)).wrapping_neg();
            }
            mem_client = (*((*(qce_hndl)).cntl)).mem_client;
            if (((*(mem_client)).mtype) != ((0 as u32))) {
                return ((1 as i32)).wrapping_neg();
            }
            mutex_lock((((&raw mut ((*(qce_hndl)).registeredbufs).lock)) as *mut mutex));
            {
                temp = { {
}
((((((((*((((&raw mut ((*(qce_hndl)).registeredbufs).list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qcedev_reg_buf_info) };
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut qcedev_reg_buf_info = { {
}
(((((((((*(temp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qcedev_reg_buf_info) }; temp = __v; __v }; }
                    if !((!((list_is_head((((((&raw mut (*(temp)).list)) as *mut list_head)) as *const list_head), (((((&raw mut ((*(qce_hndl)).registeredbufs).list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                    if ((((*(temp)).ion_buf).ion_fd) == (fd)) {
                        found = ((1 as i32)) != 0;
                        (*(vaddr)) = ((*(temp)).ion_buf).iova;
                        mapped_size = ((*(temp)).ion_buf).mapped_buf_size;
                        atomic_inc((((&raw mut (*(temp)).ref_count)) as *mut atomic_t));
                        break '__kf_loop_1;
                    }
                }
            }
            mutex_unlock((((&raw mut ((*(qce_hndl)).registeredbufs).lock)) as *mut mutex));
            if (!(found)) {
                (0 as i32);
                binfo = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((88u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((88u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut qcedev_reg_buf_info);
                if (!(!(binfo).is_null())) {
                    { {
}
_printk(((b"\x013%s: err: failed to allocate binfo\n\0".as_ptr()) as *const u8), ((b"qcedev_check_and_map_buffer\0".as_ptr()) as *const u8)) };
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_error;
                }
                rc = qcedev_map_buffer(qce_hndl, mem_client, fd, fd_size, binfo);
                if (rc) != 0 {
                    { {
}
_printk(((b"\x013%s: err: failed to map fd (%d) error = %d\n\0".as_ptr()) as *const u8), ((b"qcedev_check_and_map_buffer\0".as_ptr()) as *const u8), fd, rc) };
                    break '__lbl_error;
                }
                (*(vaddr)) = ((*(binfo)).ion_buf).iova;
                mapped_size = ((*(binfo)).ion_buf).mapped_buf_size;
                atomic_inc((((&raw mut (*(binfo)).ref_count)) as *mut atomic_t));
            }
            if ((((offset) as u64)) >= (mapped_size)) {
                { {
}
_printk(((b"\x013%s: err: Offset (%u) exceeds mapped size(%lu) for fd: %d\n\0".as_ptr()) as *const u8), ((b"qcedev_check_and_map_buffer\0".as_ptr()) as *const u8), offset, mapped_size, fd) };
                rc = ((34 as i32)).wrapping_neg();
                break '__lbl_unmap;
            }
            if (!(found)) {
                mutex_lock((((&raw mut ((*(qce_hndl)).registeredbufs).lock)) as *mut mutex));
                list_add_tail((((&raw mut (*(binfo)).list)) as *mut list_head), (((&raw mut ((*(qce_hndl)).registeredbufs).list)) as *mut list_head));
                mutex_unlock((((&raw mut ((*(qce_hndl)).registeredbufs).lock)) as *mut mutex));
            }
            { let __lp = (vaddr) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((offset) as u64)); *__lp = __nv; __nv };
            return (0 as i32);
        } // label: unmap
        if (!(found)) {
            qcedev_unmap_buffer(((handle) as *mut qcedev_handle), mem_client, binfo);
        }
    } // label: error
    kfree(((binfo) as *const core::ffi::c_void));
    return rc;
    0 as i32
}

// source line 374
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qcedev_check_and_unmap_buffer(mut handle: *mut core::ffi::c_void, mut fd: i32) -> i32 {
    let mut binfo: *mut qcedev_reg_buf_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcedev_reg_buf_info);
    let mut dummy: *mut qcedev_reg_buf_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcedev_reg_buf_info);
    let mut mem_client: *mut qcedev_mem_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcedev_mem_client);
    let mut qce_hndl: *mut qcedev_handle = ((handle) as *mut qcedev_handle);
    let mut found: bool = ((0 as i32)) != 0;
    if (((!(!(handle).is_null()))) || (((fd) < ((0 as i32))))) {
        { {
}
_printk(((b"\x013%s: err: invalid input arguments\n\0".as_ptr()) as *const u8), ((b"qcedev_check_and_unmap_buffer\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((!(!((*(qce_hndl)).cntl).is_null()))) || ((!(!((*((*(qce_hndl)).cntl)).mem_client).is_null())))) {
        { {
}
_printk(((b"\x013%s: err: invalid qcedev handle\n\0".as_ptr()) as *const u8), ((b"qcedev_check_and_unmap_buffer\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    mem_client = (*((*(qce_hndl)).cntl)).mem_client;
    if (((*(mem_client)).mtype) != ((0 as u32))) {
        return ((1 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut ((*(qce_hndl)).registeredbufs).lock)) as *mut mutex));
    {
        { { let __v: *mut qcedev_reg_buf_info = { {
}
((((((((*((((&raw mut ((*(qce_hndl)).registeredbufs).list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qcedev_reg_buf_info) }; binfo = __v; __v }; { let __v: *mut qcedev_reg_buf_info = { {
}
(((((((((*(binfo)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qcedev_reg_buf_info) }; dummy = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut qcedev_reg_buf_info = dummy; binfo = __v; __v }; { let __v: *mut qcedev_reg_buf_info = { {
}
(((((((((*(dummy)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qcedev_reg_buf_info) }; dummy = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(binfo)).list)) as *mut list_head)) as *const list_head), (((((&raw mut ((*(qce_hndl)).registeredbufs).list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((((*(binfo)).ion_buf).ion_fd) == (fd)) {
                found = ((1 as i32)) != 0;
                atomic_dec((((&raw mut (*(binfo)).ref_count)) as *mut atomic_t));
                if ((atomic_read((((((&raw mut (*(binfo)).ref_count)) as *mut atomic_t)) as *const atomic_t))) == ((0 as i32))) {
                    qcedev_unmap_buffer(qce_hndl, mem_client, binfo);
                    list_del((((&raw mut (*(binfo)).list)) as *mut list_head));
                    kfree(((binfo) as *const core::ffi::c_void));
                }
                break '__kf_loop_1;
            }
        }
    }
    mutex_unlock((((&raw mut ((*(qce_hndl)).registeredbufs).lock)) as *mut mutex));
    if (!(found)) {
        { {
}
_printk(((b"\x013%s: err: calling unmap on unknown fd %d\n\0".as_ptr()) as *const u8), ((b"qcedev_check_and_unmap_buffer\0".as_ptr()) as *const u8), fd) };
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 424
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qcedev_unmap_all_buffers(mut handle: *mut core::ffi::c_void) -> i32 {
    let mut binfo: *mut qcedev_reg_buf_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcedev_reg_buf_info);
    let mut mem_client: *mut qcedev_mem_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcedev_mem_client);
    let mut qce_hndl: *mut qcedev_handle = ((handle) as *mut qcedev_handle);
    let mut pos: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    if (!(!(handle).is_null())) {
        { {
}
_printk(((b"\x013%s: err: invalid input arguments\n\0".as_ptr()) as *const u8), ((b"qcedev_unmap_all_buffers\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((!(!((*(qce_hndl)).cntl).is_null()))) || ((!(!((*((*(qce_hndl)).cntl)).mem_client).is_null())))) {
        { {
}
_printk(((b"\x013%s: err: invalid qcedev handle\n\0".as_ptr()) as *const u8), ((b"qcedev_unmap_all_buffers\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    mem_client = (*((*(qce_hndl)).cntl)).mem_client;
    if (((*(mem_client)).mtype) != ((0 as u32))) {
        return ((1 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut ((*(qce_hndl)).registeredbufs).lock)) as *mut mutex));
    '__kf_loop_1: while (!((list_empty((((((&raw mut ((*(qce_hndl)).registeredbufs).list)) as *mut list_head)) as *const list_head))) != 0)) {
        pos = (((*(qce_hndl)).registeredbufs).list).next;
        binfo = { {
}
(((((((pos) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qcedev_reg_buf_info) };
        if !(binfo).is_null() {
            qcedev_unmap_buffer(qce_hndl, mem_client, binfo);
        }
        list_del(pos);
        kfree(((binfo) as *const core::ffi::c_void));
    }
    mutex_unlock((((&raw mut ((*(qce_hndl)).registeredbufs).lock)) as *mut mutex));
    return (0 as i32);
}

