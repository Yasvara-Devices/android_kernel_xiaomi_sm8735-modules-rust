// ===========================================================================
// LAYER 1: Module Core Logic — cvp_smem
// Source: qcom/opensource/eva-kernel/msm/eva/cvp_smem.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 29
unsafe extern "C" fn __cvp_dma_buf_map_attachment(mut attach: *mut dma_buf_attachment, mut direction: u32) -> *mut sg_table {
    return dma_buf_map_attachment_unlocked(attach, direction);
}

// source line 38
unsafe extern "C" fn __cvp_dma_buf_unmap_attachment(mut attach: *mut dma_buf_attachment, mut sg_table: *mut sg_table, mut direction: u32) {
    dma_buf_unmap_attachment_unlocked(attach, sg_table, direction);
    return;
}

// source line 47
unsafe extern "C" fn msm_dma_get_device_address(mut dbuf: *mut dma_buf, mut align: u32, mut iova: *mut u64, mut flags: u32, mut res: *mut msm_cvp_platform_resources, mut mapping_info: *mut cvp_dma_mapping_info) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut attach: *mut dma_buf_attachment = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf_attachment);
    let mut table: *mut sg_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table);
    let mut cb: *mut context_bank_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut context_bank_info);
    '__lbl_mem_map_failed: {
        '__lbl_mem_buf_attach_failed: {
            '__lbl_mem_map_table_failed: {
                '__lbl_mem_map_sg_failed: {
                    rc = (0 as i32);
                    table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table);
                    cb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut context_bank_info);
                    if (((((!(!(dbuf).is_null()))) || ((!(!(iova).is_null()))))) || ((!(!(mapping_info).is_null())))) {
                        {
                            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                if ((msm_cvp_debug_out) == ((0 as i32))) {
                                    {
                                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Invalid params: %pK, %pK, %pK\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), dbuf, iova, mapping_info) };
                                    }
                                }
                            }
                        }
                        return ((22 as i32)).wrapping_neg();
                    }
                    if is_iommu_present(res) {
                        cb = msm_cvp_smem_get_context_bank(res, flags);
                        if (!(!(cb).is_null())) {
                            {
                                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                                        {
                                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: Failed to get context bank device\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_dma_get_device_address\0".as_ptr()) as *const u8)) };
                                        }
                                    }
                                }
                            }
                            rc = ((5 as i32)).wrapping_neg();
                            break '__lbl_mem_map_failed;
                        }
                        attach = dma_buf_attach(dbuf, (*(cb)).dev);
                        if IS_ERR_OR_NULL(((attach) as *const core::ffi::c_void)) {
                            rc = (({ let __kf_elvis = __kforge_ptr_err(((attach) as *const core::ffi::c_void)); if (__kf_elvis) != 0 { __kf_elvis } else { ((((12 as i32)).wrapping_neg()) as i64) } }) as i32);
                            {
                                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                                        {
                                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to attach dmabuf\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                                        }
                                    }
                                }
                            }
                            break '__lbl_mem_buf_attach_failed;
                        }
                        { let __lp = ((&raw mut (*(attach)).dma_map_attrs)) as *mut u64; let __old = *__lp; let __nv = (__old | ((32 as u64))); *__lp = __nv; __nv };
                        if (((flags) & ((((64 as i32)) as u32)))) != 0 {
                            { let __lp = ((&raw mut (*(attach)).dma_map_attrs)) as *mut u64; let __old = *__lp; let __nv = (__old | ((262144 as u64))); *__lp = __nv; __nv };
                        }
                        if (*(res)).sys_cache_present {
                            { let __lp = ((&raw mut (*(attach)).dma_map_attrs)) as *mut u64; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u64))); *__lp = __nv; __nv };
                        }
                        table = __cvp_dma_buf_map_attachment(attach, (0 as u32));
                        if IS_ERR_OR_NULL(((table) as *const core::ffi::c_void)) {
                            {
                                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                                        {
                                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to map table %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), __kforge_ptr_err(((table) as *const core::ffi::c_void))) };
                                        }
                                    }
                                }
                            }
                            {
                                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                                        {
                                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Mapping detail dma_buf 0x%llx, %s, size %#x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), dbuf, (*(dbuf)).name, (*(dbuf)).size) };
                                        }
                                    }
                                }
                            }
                            rc = (({ let __kf_elvis = __kforge_ptr_err(((table) as *const core::ffi::c_void)); if (__kf_elvis) != 0 { __kf_elvis } else { ((((12 as i32)).wrapping_neg()) as i64) } }) as i32);
                            break '__lbl_mem_map_table_failed;
                        }
                        if !((*(table)).sgl).is_null() {
                            (*(iova)) = (*((*(table)).sgl)).dma_address;
                        } else {
                            {
                                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                                        {
                                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: sgl is NULL\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                                        }
                                    }
                                }
                            }
                            rc = ((12 as i32)).wrapping_neg();
                            break '__lbl_mem_map_sg_failed;
                        }
                        (*(mapping_info)).dev = (*(cb)).dev;
                        (*(mapping_info)).domain = (*(cb)).domain;
                        (*(mapping_info)).table = table;
                        (*(mapping_info)).attach = attach;
                        (*(mapping_info)).buf = dbuf;
                        (*(mapping_info)).cb_info = ((cb) as *mut core::ffi::c_void);
                    } else {
                        {
                            if (((msm_cvp_debug) & ((64 as i32)))) != 0 {
                                if ((msm_cvp_debug_out) == ((0 as i32))) {
                                    {
                                        { {
}
_printk(((b"\x016msm_cvp: %4s: iommu not present, use phys mem addr\n\0".as_ptr()) as *const u8), get_debug_level_str((64 as i32))) };
                                    }
                                }
                            }
                        }
                    }
                    return (0 as i32);
                } // label: mem_map_sg_failed
                __cvp_dma_buf_unmap_attachment(attach, table, (0 as u32));
            } // label: mem_map_table_failed
            dma_buf_detach(dbuf, attach);
        } // label: mem_buf_attach_failed
    } // label: mem_map_failed
    return rc;
    0 as i32
}

// source line 135
unsafe extern "C" fn msm_dma_put_device_address(mut flags: u32, mut mapping_info: *mut cvp_dma_mapping_info) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!(mapping_info).is_null())) {
        {
            if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Invalid mapping_info\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32))) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (((((((((!(!((*(mapping_info)).dev).is_null()))) || ((!(!((*(mapping_info)).table).is_null()))))) || ((!(!((*(mapping_info)).buf).is_null()))))) || ((!(!((*(mapping_info)).attach).is_null()))))) || ((!(!((*(mapping_info)).cb_info).is_null())))) {
        {
            if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Invalid params\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32))) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    __cvp_dma_buf_unmap_attachment((*(mapping_info)).attach, (*(mapping_info)).table, (0 as u32));
    dma_buf_detach((*(mapping_info)).buf, (*(mapping_info)).attach);
    (*(mapping_info)).dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    (*(mapping_info)).domain = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iommu_domain);
    (*(mapping_info)).table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table);
    (*(mapping_info)).attach = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf_attachment);
    (*(mapping_info)).buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
    (*(mapping_info)).cb_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    return rc;
}

// source line 167
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cvp_smem_get_dma_buf(mut fd: i32) -> *mut dma_buf {
    let mut dma_buf: *mut dma_buf = dma_buf_get(fd);
    if IS_ERR_OR_NULL(((dma_buf) as *const core::ffi::c_void)) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to get dma_buf for %d, error %ld\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), fd, __kforge_ptr_err(((dma_buf) as *const core::ffi::c_void))) };
                    }
                }
            }
        }
        dma_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
    }
    return dma_buf;
}

// source line 181
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cvp_smem_put_dma_buf(mut dma_buf: *mut core::ffi::c_void) {
    if (!(!(dma_buf).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: NULL dma_buf\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_smem_put_dma_buf\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return;
    }
    dma_heap_buffer_free(((dma_buf) as *mut dma_buf));
}

// source line 191
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cvp_map_smem(mut inst: *mut msm_cvp_inst, mut smem: *mut msm_cvp_smem, mut str: *const u8) -> i32 {
    let mut vmid_list: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    let mut perms_list: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    let mut nelems: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut iova: u64 = 0 as u64;
    let mut temp: u32 = 0 as u32;
    let mut checksum: u32 = 0 as u32;
    let mut align: u32 = 0 as u32;
    let mut dma_buf: *mut dma_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
    let mut is_config_pkt: bool = false;
    let mut vmap: cvp_dma_buf_vmap = core::mem::zeroed::<cvp_dma_buf_vmap>();
    '__lbl_success: {
        '__lbl_exit: {
            nelems = (0 as i32);
            rc = (0 as i32);
            iova = (0 as u64);
            temp = (0 as u32);
            checksum = (0 as u32);
            align = (((4096 as i32)) as u32);
            is_config_pkt = ((0 as i32)) != 0;
            vmap = { let mut __init: cvp_dma_buf_vmap = core::mem::zeroed();
__init };
            if (((!(!(inst).is_null()))) || ((!(!(smem).is_null())))) {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: Invalid params: %pK %pK\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_map_smem\0".as_ptr()) as *const u8), inst, smem) };
                            }
                        }
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
            dma_buf = (*(smem)).dma_buf;
            rc = mem_buf_dma_buf_copy_vmperm(dma_buf, (((&raw mut (vmid_list))) as *mut *mut i32), (((&raw mut (perms_list))) as *mut *mut i32), (((&raw mut (nelems))) as *mut i32));
            if (rc) != 0 {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s fail to get vmid and perms %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_map_smem\0".as_ptr()) as *const u8), rc) };
                            }
                        }
                    }
                }
                return rc;
            }
            {
                temp = (0 as u32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = temp; let __nv = (__old).wrapping_add(1); temp = __nv; __old }; }
                    if !(((temp) < (((nelems) as u32)))) { break '__kf_loop_1; }
                    if (((*(vmid_list).wrapping_offset((temp) as isize))) == ((10 as i32))) {
                        { let __lp = ((&raw mut (*(smem)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((36 as i32)) as u32))); *__lp = __nv; __nv };
                    } else {
                        if (((*(vmid_list).wrapping_offset((temp) as isize))) == ((11 as i32))) {
                            { let __lp = ((&raw mut (*(smem)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((20 as i32)) as u32))); *__lp = __nv; __nv };
                        } else {
                            if (((((*(vmid_list).wrapping_offset((temp) as isize))) == ((13 as i32)))) || ((((*(vmid_list).wrapping_offset((temp) as isize))) == ((45 as i32))))) {
                                { let __lp = ((&raw mut (*(smem)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((68 as i32)) as u32))); *__lp = __nv; __nv };
                            }
                        }
                    }
                    {
                        if (((msm_cvp_debug) & ((64 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016msm_cvp: %4s: inst %pK VM idx %d VM_ID %d fd %d pkt_type %#x\n\0".as_ptr()) as *const u8), get_debug_level_str((64 as i32)), inst, temp, (*(vmid_list).wrapping_offset((temp) as isize)), (*(smem)).fd, (*(smem)).pkt_type) };
                                }
                            }
                        }
                    }
                }
            }
            rc = msm_dma_get_device_address(dma_buf, align, (((&raw mut (iova))) as *mut u64), (*(smem)).flags, (((&raw mut (*((*(inst)).core)).resources)) as *mut msm_cvp_platform_resources), (((&raw mut (*(smem)).mapping_info)) as *mut cvp_dma_mapping_info));
            if (rc) != 0 {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to get device address: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), rc) };
                            }
                        }
                    }
                }
                break '__lbl_exit;
            }
            temp = ((iova) as u32);
            if ((((temp) as u64)) != (iova)) {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: iova(%pa) truncated to %#x\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), (((&raw mut (iova))) as *mut u64), temp) };
                            }
                        }
                    }
                }
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_exit;
            }
            (*(smem)).size = (((*(dma_buf)).size) as u32);
            (*(smem)).device_addr = ((iova) as u32);
            i = get_pkt_index_from_type((*(smem)).pkt_type);
            if ((((((((i) > ((0 as i32)))) && ((((*(smem)).pkt_type) != ((((67178573 as i32)) as u32)))))) && ((((*(smem)).pkt_type) != ((((67178578 as i32)) as u32)))))) && ((((*(smem)).pkt_type) != ((((67178625 as i32)) as u32))))) {
                is_config_pkt = ((*((((&raw const (cvp_hfi_defs))) as *const msm_cvp_hfi_defs)).wrapping_offset((i) as isize))).is_config_pkt;
            }
            if ((((i) > ((0 as i32)))) && ((((((*((((&raw const (cvp_hfi_defs))) as *const msm_cvp_hfi_defs)).wrapping_offset((i) as isize))).checksum_enabled) as i32)) != 0)) {
                dma_buf_begin_cpu_access(dma_buf, (0 as u32));
                msm_cvp_dma_buf_vmap(dma_buf, (((&raw mut (vmap))) as *mut cvp_dma_buf_vmap));
                (*(smem)).kvaddr = (vmap).vaddr;
                if (!(!((*(smem)).kvaddr).is_null())) {
                    {
                        if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s Fail map into kernel\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ((b"msm_cvp_map_smem\0".as_ptr()) as *const u8)) };
                                }
                            }
                        }
                    }
                    dma_buf_end_cpu_access(dma_buf, (0 as u32));
                } else {
                    {
                        i = (0 as i32);
                        let mut __kf_first_2: bool = true;
                        '__kf_loop_2: loop {
                            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((i) < ((256 as i32)))) { break '__kf_loop_2; }
                            { let __old = checksum; let __nv = __old.wrapping_add((*(((((((*(smem)).kvaddr) as *mut u8).wrapping_offset((((((i) as u64)).wrapping_mul((4u64)))) as isize) as *mut core::ffi::c_void)) as *mut u32)))); checksum = __nv; __nv };
                        }
                    }
                    {
                        if (((msm_cvp_debug) & ((64 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016msm_cvp: %4s: Map checksum %#x fd=%d\n\0".as_ptr()) as *const u8), get_debug_level_str((64 as i32)), checksum, (*(smem)).fd) };
                                }
                            }
                        }
                    }
                }
            }
            print_smem((((64 as i32)) as u32), str, inst, smem);
            atomic_inc((((&raw mut (*(inst)).smem_count)) as *mut atomic_t));
            break '__lbl_success;
        } // label: exit
        (*(smem)).device_addr = (0 as u32);
    } // label: success
    kfree(((vmid_list) as *const core::ffi::c_void));
    kfree(((perms_list) as *const core::ffi::c_void));
    return rc;
    0 as i32
}

// source line 283
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cvp_unmap_smem(mut inst: *mut msm_cvp_inst, mut smem: *mut msm_cvp_smem, mut str: *const u8) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut checksum: u32 = 0 as u32;
    let mut dma_buf: *mut dma_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
    let mut vmap: cvp_dma_buf_vmap = core::mem::zeroed::<cvp_dma_buf_vmap>();
    '__lbl_exit: {
        rc = (0 as i32);
        checksum = (0 as u32);
        vmap = { let mut __init: cvp_dma_buf_vmap = core::mem::zeroed();
__init };
        if (!(!(smem).is_null())) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: Invalid params: %pK\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_unmap_smem\0".as_ptr()) as *const u8), smem) };
                        }
                    }
                }
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        print_smem((((64 as i32)) as u32), str, inst, smem);
        dma_buf = (*(smem)).dma_buf;
        i = get_pkt_index_from_type((*(smem)).pkt_type);
        if ((((i) > ((0 as i32)))) && ((((((*((((&raw const (cvp_hfi_defs))) as *const msm_cvp_hfi_defs)).wrapping_offset((i) as isize))).checksum_enabled) as i32)) != 0)) {
            if (!(!((*(smem)).kvaddr).is_null())) {
                {
                    if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s DS buf Fail map into kernel\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ((b"msm_cvp_unmap_smem\0".as_ptr()) as *const u8)) };
                            }
                        }
                    }
                }
                dma_buf_end_cpu_access(dma_buf, (0 as u32));
            } else {
                {
                    i = (0 as i32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((256 as i32)))) { break '__kf_loop_1; }
                        { let __old = checksum; let __nv = __old.wrapping_add((*(((((((*(smem)).kvaddr) as *mut u8).wrapping_offset((((((i) as u64)).wrapping_mul((4u64)))) as isize) as *mut core::ffi::c_void)) as *mut u32)))); checksum = __nv; __nv };
                    }
                }
                {
                    if (((msm_cvp_debug) & ((64 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016msm_cvp: %4s: Unmap checksum %#x fd=%d\n\0".as_ptr()) as *const u8), get_debug_level_str((64 as i32)), checksum, (*(smem)).fd) };
                            }
                        }
                    }
                }
                (vmap).vaddr = (*(smem)).kvaddr;
                msm_cvp_dma_buf_vunmap(dma_buf, (((&raw mut (vmap))) as *mut cvp_dma_buf_vmap));
                (*(smem)).kvaddr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                dma_buf_end_cpu_access(dma_buf, (0 as u32));
            }
        }
        rc = msm_dma_put_device_address((*(smem)).flags, (((&raw mut (*(smem)).mapping_info)) as *mut cvp_dma_mapping_info));
        if (rc) != 0 {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to put device address: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), rc) };
                        }
                    }
                }
            }
            break '__lbl_exit;
        }
        (*(smem)).device_addr = (0 as u32);
        atomic_dec((((&raw mut (*(inst)).smem_count)) as *mut atomic_t));
    } // label: exit
    return rc;
    0 as i32
}

// source line 330
unsafe extern "C" fn alloc_dma_mem(mut size: u64, mut align: u32, mut map_kernel: i32, mut res: *mut msm_cvp_platform_resources, mut mem: *mut msm_cvp_smem) -> i32 {
    let mut iova: u64 = 0 as u64;
    let mut rc: i32 = 0 as i32;
    let mut dbuf: *mut dma_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
    let mut heap: *mut dma_heap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_heap);
    let mut arg: mem_buf_lend_kernel_arg = core::mem::zeroed::<mem_buf_lend_kernel_arg>();
    let mut vmids: [i32; 1] = core::mem::zeroed::<[i32; 1]>();
    let mut perms: [i32; 1] = core::mem::zeroed::<[i32; 1]>();
    let mut vmap: cvp_dma_buf_vmap = core::mem::zeroed::<cvp_dma_buf_vmap>();
    '__lbl_fail_shared_mem_alloc: {
        '__lbl_fail_device_address: {
            '__lbl_fail_map: {
                iova = (0 as u64);
                rc = (0 as i32);
                dbuf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
                heap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_heap);
                vmap = { let mut __init: cvp_dma_buf_vmap = core::mem::zeroed();
__init };
                if (!(!(res).is_null())) {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: NULL res\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"alloc_dma_mem\0".as_ptr()) as *const u8)) };
                                }
                            }
                        }
                    }
                    return ((22 as i32)).wrapping_neg();
                }
                align = ((((align).wrapping_add((4095 as u32)))) & ((!((4095 as u32)))));
                size = ((((size).wrapping_add((4095 as u64)))) & ((!((4095 as u64)))));
                if is_iommu_present(res) {
                    heap = dma_heap_find(((b"qcom,system\0".as_ptr()) as *const u8));
                    {
                        if (((msm_cvp_debug) & ((64 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016msm_cvp: %4s: %s size %zx align %d flag %d\n\0".as_ptr()) as *const u8), get_debug_level_str((64 as i32)), ((b"alloc_dma_mem\0".as_ptr()) as *const u8), size, align, (*(mem)).flags) };
                                }
                            }
                        }
                    }
                } else {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: No IOMMU CB: allocate shared memory heap size %zx align %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), size, align) };
                                }
                            }
                        }
                    }
                }
                dbuf = dma_heap_buffer_alloc(heap, size, (0 as u32), (0 as u64));
                if IS_ERR_OR_NULL(((dbuf) as *const core::ffi::c_void)) {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to allocate shared memory = %x bytes, %x %x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), size, (*(mem)).flags, __kforge_ptr_err(((dbuf) as *const core::ffi::c_void))) };
                                }
                            }
                        }
                    }
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_fail_shared_mem_alloc;
                }
                (*((((&raw mut (perms))) as *mut i32)).wrapping_offset(((0 as i32)) as isize)) = (6 as i32);
                (arg).nr_acl_entries = (((1 as i32)) as u32);
                (arg).vmids = (((&raw mut (vmids))) as *mut i32);
                (arg).perms = (((&raw mut (perms))) as *mut i32);
                if ((((*(mem)).flags) & ((((16 as i32)) as u32)))) != 0 {
                    (*((((&raw mut (vmids))) as *mut i32)).wrapping_offset(((0 as i32)) as isize)) = (11 as i32);
                    rc = mem_buf_lend(dbuf, (((&raw mut (arg))) as *mut mem_buf_lend_kernel_arg));
                } else {
                    if ((((*(mem)).flags) & ((((32 as i32)) as u32)))) != 0 {
                        (*((((&raw mut (vmids))) as *mut i32)).wrapping_offset(((0 as i32)) as isize)) = (10 as i32);
                        rc = mem_buf_lend(dbuf, (((&raw mut (arg))) as *mut mem_buf_lend_kernel_arg));
                    }
                }
                if (rc) != 0 {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to lend dmabuf %d, vmid %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), rc, (*((((&raw mut (vmids))) as *mut i32)).wrapping_offset(((0 as i32)) as isize))) };
                                }
                            }
                        }
                    }
                    break '__lbl_fail_device_address;
                }
                if (!(!((gfa_cv).dmabuf_f_op).is_null())) {
                    (gfa_cv).dmabuf_f_op = (*((*(dbuf)).file)).f_op;
                }
                (*(mem)).size = ((size) as u32);
                (*(mem)).dma_buf = dbuf;
                (*(mem)).kvaddr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                rc = msm_dma_get_device_address(dbuf, align, (((&raw mut (iova))) as *mut u64), (*(mem)).flags, res, (((&raw mut (*(mem)).mapping_info)) as *mut cvp_dma_mapping_info));
                if (rc) != 0 {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to get device address: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), rc) };
                                }
                            }
                        }
                    }
                    break '__lbl_fail_device_address;
                }
                (*(mem)).device_addr = ((iova) as u32);
                if (((((*(mem)).device_addr) as u64)) != (iova)) {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: iova(%pa) truncated to %#x\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), (((&raw mut (iova))) as *mut u64), (*(mem)).device_addr) };
                                }
                            }
                        }
                    }
                    break '__lbl_fail_device_address;
                }
                if (map_kernel) != 0 {
                    dma_buf_begin_cpu_access(dbuf, (0 as u32));
                    msm_cvp_dma_buf_vmap(dbuf, (((&raw mut (vmap))) as *mut cvp_dma_buf_vmap));
                    (*(mem)).kvaddr = (vmap).vaddr;
                    if (!(!((*(mem)).kvaddr).is_null())) {
                        {
                            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                if ((msm_cvp_debug_out) == ((0 as i32))) {
                                    {
                                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to map shared mem in kernel\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                                    }
                                }
                            }
                        }
                        rc = ((5 as i32)).wrapping_neg();
                        break '__lbl_fail_map;
                    }
                }
                {
                    if (((msm_cvp_debug) & ((64 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016msm_cvp: %4s: %s: dma_buf=%pK,iova=%x,size=%d,kvaddr=%pK,flags=%#lx\n\0".as_ptr()) as *const u8), get_debug_level_str((64 as i32)), ((b"alloc_dma_mem\0".as_ptr()) as *const u8), (*(mem)).dma_buf, (*(mem)).device_addr, (*(mem)).size, (*(mem)).kvaddr, (*(mem)).flags) };
                            }
                        }
                    }
                }
                return rc;
            } // label: fail_map
            if (map_kernel) != 0 {
                dma_buf_end_cpu_access(dbuf, (0 as u32));
            }
        } // label: fail_device_address
        dma_heap_buffer_free(dbuf);
    } // label: fail_shared_mem_alloc
    return rc;
    0 as i32
}

// source line 436
unsafe extern "C" fn free_dma_mem(mut mem: *mut msm_cvp_smem) -> i32 {
    let mut vmap: cvp_dma_buf_vmap = { let mut __init: cvp_dma_buf_vmap = core::mem::zeroed();
__init };
    {
        if (((msm_cvp_debug) & ((64 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: %s: dma_buf = %pK, device_addr = %x, size = %d, kvaddr = %pK\n\0".as_ptr()) as *const u8), get_debug_level_str((64 as i32)), ((b"free_dma_mem\0".as_ptr()) as *const u8), (*(mem)).dma_buf, (*(mem)).device_addr, (*(mem)).size, (*(mem)).kvaddr) };
                }
            }
        }
    }
    if ((*(mem)).device_addr) != 0 {
        msm_dma_put_device_address((*(mem)).flags, (((&raw mut (*(mem)).mapping_info)) as *mut cvp_dma_mapping_info));
        (*(mem)).device_addr = (0 as u32);
    }
    if !((*(mem)).kvaddr).is_null() {
        (vmap).vaddr = (*(mem)).kvaddr;
        msm_cvp_dma_buf_vunmap((*(mem)).dma_buf, (((&raw mut (vmap))) as *mut cvp_dma_buf_vmap));
        (*(mem)).kvaddr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        dma_buf_end_cpu_access((*(mem)).dma_buf, (0 as u32));
    }
    if !((*(mem)).dma_buf).is_null() {
        dma_heap_buffer_free((*(mem)).dma_buf);
        (*(mem)).dma_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
    }
    return (0 as i32);
}

// source line 463
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cvp_smem_alloc(mut size: u64, mut align: u32, mut map_kernel: i32, mut res: *mut core::ffi::c_void, mut smem: *mut msm_cvp_smem) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (((!(!(smem).is_null()))) || ((!((size) != 0)))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: NULL smem or %d size\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_smem_alloc\0".as_ptr()) as *const u8), ((size) as u32)) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    rc = alloc_dma_mem(size, align, map_kernel, ((res) as *mut msm_cvp_platform_resources), smem);
    return rc;
}

// source line 480
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cvp_smem_free(mut smem: *mut msm_cvp_smem) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!(smem).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: NULL smem passed\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    rc = free_dma_mem(smem);
    return rc;
}

// source line 493
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cvp_smem_cache_operations(mut dbuf: *mut dma_buf, mut cache_op: u32, mut offset: u64, mut size: u64) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!(dbuf).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: Invalid params\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_smem_cache_operations\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    match ((cache_op) as i128) {
        0 | 2 => '__kf_sw_1: {
            rc = dma_buf_begin_cpu_access_partial(dbuf, (0 as u32), ((offset) as u32), ((size) as u32));
            if (rc) != 0 {
                break '__kf_sw_1;
            }
            rc = dma_buf_end_cpu_access_partial(dbuf, (0 as u32), ((offset) as u32), ((size) as u32));
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            rc = dma_buf_begin_cpu_access_partial(dbuf, (((1 as i32)) as u32), ((offset) as u32), ((size) as u32));
            if (rc) != 0 {
                break '__kf_sw_1;
            }
            rc = dma_buf_end_cpu_access_partial(dbuf, (((2 as i32)) as u32), ((offset) as u32), ((size) as u32));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: cache (%d) operation not supported\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_smem_cache_operations\0".as_ptr()) as *const u8), cache_op) };
                        }
                    }
                }
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return rc;
}

// source line 531
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cvp_smem_get_context_bank(mut res: *mut msm_cvp_platform_resources, mut flags: u32) -> *mut context_bank_info {
    let mut cb: *mut context_bank_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut context_bank_info);
    let mut r#match: *mut context_bank_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut context_bank_info);
    let mut search_str: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut non_secure_cb: *mut u8 = ((b"cvp_hlos\0".as_ptr()) as *mut u8);
    let mut secure_nonpixel_cb: *mut u8 = ((b"cvp_sec_nonpixel\0".as_ptr()) as *mut u8);
    let mut secure_pixel_cb: *mut u8 = ((b"cvp_sec_pixel\0".as_ptr()) as *mut u8);
    let mut camera_cb: *mut u8 = ((b"cvp_camera\0".as_ptr()) as *mut u8);
    let mut dsp_cb: *mut u8 = ((b"cvp_dsp\0".as_ptr()) as *mut u8);
    let mut is_secure: bool = ((if (((flags) & ((((4 as i32)) as u32)))) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
    if (((flags) & ((((32 as i32)) as u32)))) != 0 {
        search_str = secure_pixel_cb;
    } else {
        if (((flags) & ((((16 as i32)) as u32)))) != 0 {
            search_str = secure_nonpixel_cb;
        } else {
            if (((flags) & ((((64 as i32)) as u32)))) != 0 {
                search_str = camera_cb;
            } else {
                if (((flags) & ((((8 as i32)) as u32)))) != 0 {
                    search_str = dsp_cb;
                } else {
                    search_str = non_secure_cb;
                }
            }
        }
    }
    {
        cb = { {
}
((((((((*((((&raw mut (*(res)).context_banks)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut context_bank_info) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut context_bank_info = { {
}
(((((((((*(cb)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut context_bank_info) }; cb = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(cb)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(res)).context_banks)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((((((*(cb)).is_secure) as i32)) == (((is_secure) as i32)))) && ((!((strcmp(((search_str) as *const u8), (*(cb)).name)) != 0)))) {
                r#match = cb;
                break '__kf_loop_1;
            }
        }
    }
    if (!(!(r#match).is_null())) {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: cb not found for flags %x, is_secure %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_smem_get_context_bank\0".as_ptr()) as *const u8), flags, ((is_secure) as i32)) };
                }
            }
        }
    }
    return r#match;
}

// source line 572
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cvp_map_ipcc_regs(mut iova: *mut u32) -> i32 {
    let mut cb: *mut context_bank_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut context_bank_info);
    let mut core: *mut msm_cvp_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_core);
    let mut ops_tbl: *mut cvp_hfi_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_ops);
    let mut dev: *mut iris_hfi_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iris_hfi_device);
    let mut paddr: u64 = 0 as u64;
    let mut size: u32 = 0 as u32;
    core = (*(cvp_driver)).cvp_core;
    if !(core).is_null() {
        ops_tbl = (*(core)).dev_ops;
        if !(ops_tbl).is_null() {
            dev = (((*(ops_tbl)).hfi_device_data) as *mut iris_hfi_device);
        }
    }
    if (!(!(dev).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    paddr = (*((*(dev)).res)).ipcc_reg_base;
    size = (*((*(dev)).res)).ipcc_reg_size;
    if (((!((paddr) != 0))) || ((!((size) != 0)))) {
        return ((22 as i32)).wrapping_neg();
    }
    cb = msm_cvp_smem_get_context_bank((*(dev)).res, (0 as u32));
    if (!(!(cb).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: fail to get context bank\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_map_ipcc_regs\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    (*(iova)) = ((dma_map_resource((*(cb)).dev, paddr, ((size) as u64), (0 as u32), (0 as u64))) as u32);
    if (((((*(iova))) as u64)) == ((!((0 as u64))))) {
        {
            if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: fail to map IPCC regs\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ((b"msm_cvp_map_ipcc_regs\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    (*((*(dev)).res)).ipcc_reg_base_iova = (*(iova));
    return (0 as i32);
}

// source line 612
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cvp_unmap_ipcc_regs(mut iova: u32) -> i32 {
    let mut cb: *mut context_bank_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut context_bank_info);
    let mut core: *mut msm_cvp_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_core);
    let mut ops_tbl: *mut cvp_hfi_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_ops);
    let mut dev: *mut iris_hfi_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iris_hfi_device);
    let mut size: u32 = 0 as u32;
    core = (*(cvp_driver)).cvp_core;
    if !(core).is_null() {
        ops_tbl = (*(core)).dev_ops;
        if !(ops_tbl).is_null() {
            dev = (((*(ops_tbl)).hfi_device_data) as *mut iris_hfi_device);
        }
    }
    if (!(!(dev).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    size = (*((*(dev)).res)).ipcc_reg_size;
    if (((!((iova) != 0))) || ((!((size) != 0)))) {
        return ((22 as i32)).wrapping_neg();
    }
    cb = msm_cvp_smem_get_context_bank((*(dev)).res, (0 as u32));
    if (!(!(cb).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: fail to get context bank\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_unmap_ipcc_regs\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    dma_unmap_resource((*(cb)).dev, ((iova) as u64), ((size) as u64), (0 as u32), (0 as u64));
    return (0 as i32);
}

