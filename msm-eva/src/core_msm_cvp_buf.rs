// ===========================================================================
// LAYER 1: Module Core Logic — msm_cvp_buf
// Source: qcom/opensource/eva-kernel/msm/eva/msm_cvp_buf.c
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
    #[unsafe(no_mangle)]
    pub static mut wncc_buf_pool: cvp_oob_pool = unsafe { core::mem::zeroed() };
    pub static mut frame_count: u32 = 0 as u32;
}
pub use __globals::wncc_buf_pool;
use __globals::frame_count;

// source line 24
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cvp_buf_map_set_vaddr(mut vmap: *mut cvp_dma_buf_vmap, mut vaddr: *mut core::ffi::c_void) {
    iosys_map_set_vaddr((((&raw mut (*(vmap)).map)) as *mut iosys_map), vaddr);
}

// source line 58
#[unsafe(no_mangle)]
pub unsafe extern "C" fn print_smem(mut tag: u32, mut str: *const u8, mut inst: *mut msm_cvp_inst, mut smem: *mut msm_cvp_smem) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut name: [u8; 24] = [85u8, 110u8, 107u8, 110u8, 111u8, 119u8, 110u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8];
    if (!((((tag) & (((msm_cvp_debug) as u32)))) != 0)) {
        return (0 as i32);
    }
    if (((!(!(inst).is_null()))) || ((!(!(smem).is_null())))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Invalid inst 0x%llx or smem 0x%llx\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), inst, smem) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if !((*(smem)).dma_buf).is_null() {
        i = get_pkt_index_from_type((*(smem)).pkt_type);
        if ((i) > ((0 as i32))) {
            sized_strscpy((((&raw mut (name))) as *mut u8), (((&raw const ((*((((&raw const (cvp_hfi_defs))) as *const msm_cvp_hfi_defs)).wrapping_offset((i) as isize))).name)) as *const u8), (((24 as i32)) as u64));
        }
        if (!((atomic_read((((((&raw mut (*(smem)).refcount)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
            if (((((msm_cvp_debug) as u32)) & (tag))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    if ((((tag) == ((((1 as i32)) as u32)))) || (((tag) == ((((2 as i32)) as u32))))) {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s:  UNUSED mapping %s: 0x%llx size %d iova %#x idx %d pkt_type %s buf_idx %#x fd %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str(((tag) as i32)), str, (*(smem)).dma_buf, (*(smem)).size, (*(smem)).device_addr, (*(smem)).bitmap_index, (((&raw mut (name))) as *mut u8), (*(smem)).buf_idx, (*(smem)).fd) };
                    } else {
                        { {
}
_printk(((b"\x016msm_cvp: %4s:  UNUSED mapping %s: 0x%llx size %d iova %#x idx %d pkt_type %s buf_idx %#x fd %d\n\0".as_ptr()) as *const u8), get_debug_level_str(((tag) as i32)), str, (*(smem)).dma_buf, (*(smem)).size, (*(smem)).device_addr, (*(smem)).bitmap_index, (((&raw mut (name))) as *mut u8), (*(smem)).buf_idx, (*(smem)).fd) };
                    }
                }
            }
        } else {
            if (((((msm_cvp_debug) as u32)) & (tag))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    if ((((tag) == ((((1 as i32)) as u32)))) || (((tag) == ((((2 as i32)) as u32))))) {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: %x : 0x%llx size %d flags %#x iova %#x idx %d ref %d pkt_type %s buf_idx %#x fd %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str(((tag) as i32)), str, (*(inst)).sess_id, (*(smem)).dma_buf, (*(smem)).size, (*(smem)).flags, (*(smem)).device_addr, (*(smem)).bitmap_index, atomic_read((((((&raw mut (*(smem)).refcount)) as *mut atomic_t)) as *const atomic_t)), (((&raw mut (name))) as *mut u8), (*(smem)).buf_idx, (*(smem)).fd) };
                    } else {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: %s: %x : 0x%llx size %d flags %#x iova %#x idx %d ref %d pkt_type %s buf_idx %#x fd %d\n\0".as_ptr()) as *const u8), get_debug_level_str(((tag) as i32)), str, (*(inst)).sess_id, (*(smem)).dma_buf, (*(smem)).size, (*(smem)).flags, (*(smem)).device_addr, (*(smem)).bitmap_index, atomic_read((((((&raw mut (*(smem)).refcount)) as *mut atomic_t)) as *const atomic_t)), (((&raw mut (name))) as *mut u8), (*(smem)).buf_idx, (*(smem)).fd) };
                    }
                }
            }
        }
    }
    return (0 as i32);
}

// source line 95
unsafe extern "C" fn print_internal_buffer(mut tag: u32, mut str: *const u8, mut inst: *mut msm_cvp_inst, mut cbuf: *mut cvp_internal_buf) {
    if (((((!((((tag) & (((msm_cvp_debug) as u32)))) != 0))) || ((!(!(inst).is_null()))))) || ((!(!(cbuf).is_null())))) {
        return;
    }
    if !((*((*(cbuf)).smem)).dma_buf).is_null() {
        {
            if (((((msm_cvp_debug) as u32)) & (tag))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    if ((((tag) == ((((1 as i32)) as u32)))) || (((tag) == ((((2 as i32)) as u32))))) {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: %x : fd %d off %d 0x%llx %s size %d iova %#x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str(((tag) as i32)), str, (*(inst)).sess_id, (*(cbuf)).fd, (*(cbuf)).offset, (*((*(cbuf)).smem)).dma_buf, (*((*((*(cbuf)).smem)).dma_buf)).name, (*(cbuf)).size, (*((*(cbuf)).smem)).device_addr) };
                    } else {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: %s: %x : fd %d off %d 0x%llx %s size %d iova %#x\n\0".as_ptr()) as *const u8), get_debug_level_str(((tag) as i32)), str, (*(inst)).sess_id, (*(cbuf)).fd, (*(cbuf)).offset, (*((*(cbuf)).smem)).dma_buf, (*((*((*(cbuf)).smem)).dma_buf)).name, (*(cbuf)).size, (*((*(cbuf)).smem)).device_addr) };
                    }
                }
            }
        }
    } else {
        {
            if (((((msm_cvp_debug) as u32)) & (tag))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    if ((((tag) == ((((1 as i32)) as u32)))) || (((tag) == ((((2 as i32)) as u32))))) {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: %x : idx %2d fd %d off %d size %d iova %#x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str(((tag) as i32)), str, (*(inst)).sess_id, (*(cbuf)).index, (*(cbuf)).fd, (*(cbuf)).offset, (*(cbuf)).size, (*((*(cbuf)).smem)).device_addr) };
                    } else {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: %s: %x : idx %2d fd %d off %d size %d iova %#x\n\0".as_ptr()) as *const u8), get_debug_level_str(((tag) as i32)), str, (*(inst)).sess_id, (*(cbuf)).index, (*(cbuf)).fd, (*(cbuf)).offset, (*(cbuf)).size, (*((*(cbuf)).smem)).device_addr) };
                    }
                }
            }
        }
    }
}

// source line 115
#[unsafe(no_mangle)]
pub unsafe extern "C" fn print_cvp_buffer(mut tag: u32, mut str: *const u8, mut inst: *mut msm_cvp_inst, mut cbuf: *mut cvp_internal_buf) {
    if (((!(!(inst).is_null()))) || ((!(!(cbuf).is_null())))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s Invalid params inst %pK, cbuf %pK\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), str, inst, cbuf) };
                    }
                }
            }
        }
        return;
    }
    print_smem(tag, str, inst, (*(cbuf)).smem);
}

// source line 128
unsafe extern "C" fn _log_smem(mut snapshot: *mut inst_snapshot, mut inst: *mut msm_cvp_inst, mut smem: *mut msm_cvp_smem, mut logging: bool) {
    if (print_smem((((1 as i32)) as u32), ((b"bufdump\0".as_ptr()) as *const u8), inst, smem)) != 0 {
        return;
    }
    if (((!(logging))) || ((!(!(snapshot).is_null())))) {
        return;
    }
    if ((!(snapshot).is_null()) && ((((*(snapshot)).smem_index) < ((((64 as i32)) as u32))))) {
        let mut s: *mut smem_data = (((((((&raw mut (*(snapshot)).smem_log)) as *mut smem_data)).wrapping_offset(((*(snapshot)).smem_index) as isize))) as *mut smem_data);
        { let __lp = ((&raw mut (*(snapshot)).smem_index)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        (*(s)).size = (*(smem)).size;
        (*(s)).flags = (*(smem)).flags;
        (*(s)).device_addr = (*(smem)).device_addr;
        (*(s)).bitmap_index = (*(smem)).bitmap_index;
        (*(s)).refcount = ((atomic_read((((((&raw mut (*(smem)).refcount)) as *mut atomic_t)) as *const atomic_t))) as u32);
        (*(s)).pkt_type = (*(smem)).pkt_type;
        (*(s)).buf_idx = (*(smem)).buf_idx;
    }
}

// source line 150
unsafe extern "C" fn _log_buf(mut snapshot: *mut inst_snapshot, mut prop: u32, mut inst: *mut msm_cvp_inst, mut cbuf: *mut cvp_internal_buf, mut logging: bool) {
    let mut buf: *mut cvp_buf_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_buf_data);
    let mut index: u32 = 0 as u32;
    if ((((prop) == ((((8 as i32)) as u32)))) && ((((*((*(cbuf)).smem)).pkt_type) == ((0 as u32))))) {
        return;
    }
    print_cvp_buffer((((1 as i32)) as u32), ((b"bufdump\0".as_ptr()) as *const u8), inst, cbuf);
    if (!(logging)) {
        return;
    }
    if !(snapshot).is_null() {
        if ((((prop) == ((((8 as i32)) as u32)))) && ((((*(snapshot)).dsp_index) < ((((64 as i32)) as u32))))) {
            index = (*(snapshot)).dsp_index;
            buf = (((((((&raw mut (*(snapshot)).dsp_buf_log)) as *mut cvp_buf_data)).wrapping_offset((index) as isize))) as *mut cvp_buf_data);
            { let __lp = ((&raw mut (*(snapshot)).dsp_index)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        } else {
            if ((((prop) == ((((256 as i32)) as u32)))) && ((((*(snapshot)).persist_index) < ((((64 as i32)) as u32))))) {
                index = (*(snapshot)).persist_index;
                buf = (((((((&raw mut (*(snapshot)).persist_buf_log)) as *mut cvp_buf_data)).wrapping_offset((index) as isize))) as *mut cvp_buf_data);
                { let __lp = ((&raw mut (*(snapshot)).persist_index)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            }
        }
        if !(buf).is_null() {
            (*(buf)).device_addr = (*((*(cbuf)).smem)).device_addr;
            (*(buf)).size = (*(cbuf)).size;
        }
    }
}

// source line 179
#[unsafe(no_mangle)]
pub unsafe extern "C" fn print_client_buffer(mut tag: u32, mut str: *const u8, mut inst: *mut msm_cvp_inst, mut cbuf: *mut eva_kmd_buffer) {
    if (((((((!((((tag) & (((msm_cvp_debug) as u32)))) != 0))) || ((!(!(str).is_null()))))) || ((!(!(inst).is_null()))))) || ((!(!(cbuf).is_null())))) {
        return;
    }
    {
        if (((((msm_cvp_debug) as u32)) & (tag))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                if ((((tag) == ((((1 as i32)) as u32)))) || (((tag) == ((((2 as i32)) as u32))))) {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: %x : idx %2d fd %d off %d size %d type %d flags 0x%x reserved[0] %u\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str(((tag) as i32)), str, (*(inst)).sess_id, (*(cbuf)).index, (*(cbuf)).fd, (*(cbuf)).offset, (*(cbuf)).size, (*(cbuf)).r#type, (*(cbuf)).flags, (*((((&raw mut (*(cbuf)).reserved)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) };
                } else {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: %s: %x : idx %2d fd %d off %d size %d type %d flags 0x%x reserved[0] %u\n\0".as_ptr()) as *const u8), get_debug_level_str(((tag) as i32)), str, (*(inst)).sess_id, (*(cbuf)).index, (*(cbuf)).fd, (*(cbuf)).offset, (*(cbuf)).size, (*(cbuf)).r#type, (*(cbuf)).flags, (*((((&raw mut (*(cbuf)).reserved)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) };
                }
            }
        }
    }
}

// source line 193
unsafe extern "C" fn __is_buf_valid(mut inst: *mut msm_cvp_inst, mut buf: *mut eva_kmd_buffer) -> bool {
    let mut session: *mut cvp_hal_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hal_session);
    let mut cbuf: *mut cvp_internal_buf = (((3735928559 as u32)) as *mut cvp_internal_buf);
    let mut found: bool = ((0 as i32)) != 0;
    if (((((!(!(inst).is_null()))) || ((!(!((*(inst)).core).is_null()))))) || ((!(!(buf).is_null())))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: invalid params\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"__is_buf_valid\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return ((0 as i32)) != 0;
    }
    if (((*(buf)).fd) < ((0 as u32))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: Invalid fd = %d\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"__is_buf_valid\0".as_ptr()) as *const u8), (*(buf)).fd) };
                    }
                }
            }
        }
        return ((0 as i32)) != 0;
    }
    if ((*(buf)).offset) != 0 {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: offset is deprecated, set to 0.\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"__is_buf_valid\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return ((0 as i32)) != 0;
    }
    session = (((*(inst)).session) as *mut cvp_hal_session);
    mutex_lock((((&raw mut ((*(inst)).cvpdspbufs).lock)) as *mut mutex));
    {
        cbuf = { {
}
((((((((*((((&raw mut ((*(inst)).cvpdspbufs).list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cvp_internal_buf) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut cvp_internal_buf = { {
}
(((((((((*(cbuf)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cvp_internal_buf) }; cbuf = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(cbuf)).list)) as *mut list_head)) as *const list_head), (((((&raw mut ((*(inst)).cvpdspbufs).list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((((*(cbuf)).fd) as u32)) == ((*(buf)).fd)) {
                if (((*(cbuf)).size) != ((*(buf)).size)) {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: buf size mismatch\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"__is_buf_valid\0".as_ptr()) as *const u8)) };
                                }
                            }
                        }
                    }
                    mutex_unlock((((&raw mut ((*(inst)).cvpdspbufs).lock)) as *mut mutex));
                    return ((0 as i32)) != 0;
                }
                found = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    mutex_unlock((((&raw mut ((*(inst)).cvpdspbufs).lock)) as *mut mutex));
    if found {
        print_internal_buffer((((1 as i32)) as u32), ((b"duplicate\0".as_ptr()) as *const u8), inst, cbuf);
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 241
unsafe extern "C" fn msm_cvp_fget(mut fd: u32, mut task: *mut task_struct, mut mask: u32, mut refs: u32) -> *mut file {
    let mut files: *mut files_struct = (*(task)).files;
    let mut file: *mut file = (core::ptr::null_mut::<core::ffi::c_void>() as *mut file);
    if (!(!(files).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut file);
    }
    rcu_read_lock();
    {
        let mut fdt: *mut fdtable = { let mut __UNIQUE_ID_rcu_564: *mut fdtable = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(files)).fdt)) as *mut *mut fdtable)) as *const *mut fdtable)) as *const *mut fdtable) };
{
}
__UNIQUE_ID_rcu_564 };
        file = (core::ptr::null_mut::<core::ffi::c_void>() as *mut file);
        if ((!(fdt).is_null()) && (((fd) < ((*(fdt)).max_fds)))) {
            file = get_file_rcu((((((*(fdt)).fd).wrapping_offset((fd) as isize))) as *mut *mut file));
            if ((!(file).is_null()) && (((((*(file)).f_mode) & (mask))) != 0)) {
                fput(file);
                file = (core::ptr::null_mut::<core::ffi::c_void>() as *mut file);
            }
        }
    }
    rcu_read_unlock();
    return file;
}

// source line 287
unsafe extern "C" fn cvp_dma_buf_get(mut file: *mut file, mut fd: i32, mut task: *mut task_struct) -> *mut dma_buf {
    if (((*(file)).f_op) != ((gfa_cv).dmabuf_f_op)) {
        {
            if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: fd doesn't refer to dma_buf\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32))) };
                    }
                }
            }
        }
        return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut dma_buf);
    }
    return (((*(file)).private_data) as *mut dma_buf);
}

// source line 298
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cvp_map_buf_dsp(mut inst: *mut msm_cvp_inst, mut buf: *mut eva_kmd_buffer) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut cbuf: *mut cvp_internal_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_internal_buf);
    let mut smem: *mut msm_cvp_smem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_smem);
    let mut dma_buf: *mut dma_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
    let mut file: *mut file = (core::ptr::null_mut::<core::ffi::c_void>() as *mut file);
    '__lbl_exit: {
        rc = (0 as i32);
        cbuf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_internal_buf);
        smem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_smem);
        dma_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
        if (!(__is_buf_valid(inst, buf))) {
            return ((22 as i32)).wrapping_neg();
        }
        if (!(!((*(inst)).task).is_null())) {
            return ((22 as i32)).wrapping_neg();
        }
        file = msm_cvp_fget((*(buf)).fd, (*(inst)).task, (((16384 as i32)) as u32), (((1 as i32)) as u32));
        if ((file) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut file))) {
            {
                if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s fail to get file from fd %d %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ((b"msm_cvp_map_buf_dsp\0".as_ptr()) as *const u8), (*(buf)).fd, (((&raw mut (*(inst)).proc_name)) as *mut u8)) };
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        dma_buf = cvp_dma_buf_get(file, (((*(buf)).fd) as i32), (*(inst)).task);
        if ((dma_buf) == (((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut dma_buf))) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: Invalid fd = %d\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_map_buf_dsp\0".as_ptr()) as *const u8), (*(buf)).fd) };
                        }
                    }
                }
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        if (((*(dma_buf)).size) < ((((*(buf)).size) as u64))) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s DSP client buffer too large %d > %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_map_buf_dsp\0".as_ptr()) as *const u8), (*(buf)).size, (*(dma_buf)).size) };
                        }
                    }
                }
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        {
            if (((msm_cvp_debug) & ((64 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: dma_buf from internal %llu\n\0".as_ptr()) as *const u8), get_debug_level_str((64 as i32)), dma_buf) };
                    }
                }
            }
        }
        cbuf = ((cvp_kmem_cache_zalloc((((&raw mut (*(cvp_driver)).buf_cache)) as *mut cvp_kmem_cache), (3264 as u32))) as *mut cvp_internal_buf);
        if (!(!(cbuf).is_null())) {
            rc = ((12 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        smem = ((cvp_kmem_cache_zalloc((((&raw mut (*(cvp_driver)).smem_cache)) as *mut cvp_kmem_cache), (3264 as u32))) as *mut msm_cvp_smem);
        if (!(!(smem).is_null())) {
            rc = ((12 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        (*(smem)).dma_buf = dma_buf;
        (*(smem)).bitmap_index = (((64 as i32)) as u32);
        (*(smem)).pkt_type = (0 as u32);
        (*(smem)).buf_idx = (0 as u32);
        (*(smem)).fd = (*(buf)).fd;
        {
            if (((msm_cvp_debug) & ((64 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: %s: dma_buf = %llx\n\0".as_ptr()) as *const u8), get_debug_level_str((64 as i32)), ((b"msm_cvp_map_buf_dsp\0".as_ptr()) as *const u8), dma_buf) };
                    }
                }
            }
        }
        rc = msm_cvp_map_smem(inst, smem, ((b"map dsp\0".as_ptr()) as *const u8));
        if (rc) != 0 {
            print_client_buffer((((1 as i32)) as u32), ((b"map failed\0".as_ptr()) as *const u8), inst, buf);
            break '__lbl_exit;
        }
        atomic_inc((((&raw mut (*(smem)).refcount)) as *mut atomic_t));
        (*(cbuf)).smem = smem;
        (*(cbuf)).fd = (((*(buf)).fd) as i32);
        (*(cbuf)).size = (*(buf)).size;
        (*(cbuf)).offset = (*(buf)).offset;
        (*(cbuf)).ownership = (((1 as i32)) as u32);
        (*(cbuf)).index = (*(buf)).index;
        (*((((&raw mut (*(buf)).reserved)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*(smem)).device_addr;
        mutex_lock((((&raw mut ((*(inst)).cvpdspbufs).lock)) as *mut mutex));
        list_add_tail((((&raw mut (*(cbuf)).list)) as *mut list_head), (((&raw mut ((*(inst)).cvpdspbufs).list)) as *mut list_head));
        mutex_unlock((((&raw mut ((*(inst)).cvpdspbufs).lock)) as *mut mutex));
        return rc;
    } // label: exit
    if !(smem).is_null() {
        if ((*(smem)).device_addr) != 0 {
            msm_cvp_unmap_smem(inst, smem, ((b"unmap dsp\0".as_ptr()) as *const u8));
        }
        cvp_kmem_cache_free((((&raw mut (*(cvp_driver)).smem_cache)) as *mut cvp_kmem_cache), ((smem) as *mut core::ffi::c_void));
    }
    if !(cbuf).is_null() {
        cvp_kmem_cache_free((((&raw mut (*(cvp_driver)).buf_cache)) as *mut cvp_kmem_cache), ((cbuf) as *mut core::ffi::c_void));
    }
    fput(file);
    return rc;
    0 as i32
}

// source line 389
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cvp_unmap_buf_dsp(mut inst: *mut msm_cvp_inst, mut buf: *mut eva_kmd_buffer) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut found: bool = false;
    let mut cbuf: *mut cvp_internal_buf = (((3735928559 as u32)) as *mut cvp_internal_buf);
    let mut session: *mut cvp_hal_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hal_session);
    if (((((!(!(inst).is_null()))) || ((!(!((*(inst)).core).is_null()))))) || ((!(!(buf).is_null())))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: invalid params\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_unmap_buf_dsp\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    session = (((*(inst)).session) as *mut cvp_hal_session);
    if (!(!(session).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: invalid session\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_unmap_buf_dsp\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut ((*(inst)).cvpdspbufs).lock)) as *mut mutex));
    found = ((0 as i32)) != 0;
    {
        cbuf = { {
}
((((((((*((((&raw mut ((*(inst)).cvpdspbufs).list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cvp_internal_buf) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut cvp_internal_buf = { {
}
(((((((((*(cbuf)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cvp_internal_buf) }; cbuf = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(cbuf)).list)) as *mut list_head)) as *const list_head), (((((&raw mut ((*(inst)).cvpdspbufs).list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((((*(cbuf)).fd) as u32)) == ((*(buf)).fd)) {
                found = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    if (!(found)) {
        mutex_unlock((((&raw mut ((*(inst)).cvpdspbufs).lock)) as *mut mutex));
        print_client_buffer((((1 as i32)) as u32), ((b"invalid\0".as_ptr()) as *const u8), inst, buf);
        return ((22 as i32)).wrapping_neg();
    }
    if ((*((*(cbuf)).smem)).device_addr) != 0 {
        let mut idx: u64 = ((*(inst)).unused_dsp_bufs).ktid;
        (*((((&raw mut ((*(inst)).unused_dsp_bufs).smem)) as *mut msm_cvp_smem)).wrapping_offset((idx) as isize)) = (*((*(cbuf)).smem));
        { let __lp = ((&raw mut ((*(inst)).unused_dsp_bufs).nr)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        ((*(inst)).unused_dsp_bufs).nr = (if ((((*(inst)).unused_dsp_bufs).nr) > ((((40 as i32)) as u32))) { (((40 as i32)) as u32) } else { ((*(inst)).unused_dsp_bufs).nr });
        ((*(inst)).unused_dsp_bufs).ktid = { let __a: u64 = { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __nv }; let __b: u64 = (((40 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
        msm_cvp_unmap_smem(inst, (*(cbuf)).smem, ((b"unmap dsp\0".as_ptr()) as *const u8));
        msm_cvp_smem_put_dma_buf((((*((*(cbuf)).smem)).dma_buf) as *mut core::ffi::c_void));
        atomic_dec((((&raw mut (*((*(cbuf)).smem)).refcount)) as *mut atomic_t));
    }
    list_del((((&raw mut (*(cbuf)).list)) as *mut list_head));
    mutex_unlock((((&raw mut ((*(inst)).cvpdspbufs).lock)) as *mut mutex));
    cvp_kmem_cache_free((((&raw mut (*(cvp_driver)).smem_cache)) as *mut cvp_kmem_cache), (((*(cbuf)).smem) as *mut core::ffi::c_void));
    cvp_kmem_cache_free((((&raw mut (*(cvp_driver)).buf_cache)) as *mut cvp_kmem_cache), ((cbuf) as *mut core::ffi::c_void));
    return rc;
}

// source line 442
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cvp_map_buf_wncc(mut inst: *mut msm_cvp_inst, mut buf: *mut eva_kmd_buffer) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut found: bool = false;
    let mut cbuf: *mut cvp_internal_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_internal_buf);
    let mut smem: *mut msm_cvp_smem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_smem);
    let mut dma_buf: *mut dma_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_exit: {
        rc = (0 as i32);
        found = ((0 as i32)) != 0;
        cbuf = (((3735928559 as u32)) as *mut cvp_internal_buf);
        smem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_smem);
        dma_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
        if (((((!(!(inst).is_null()))) || ((!(!((*(inst)).core).is_null()))))) || ((!(!(buf).is_null())))) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: invalid params\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_map_buf_wncc\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        if (!(!((*(inst)).session).is_null())) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: invalid session\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_map_buf_wncc\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        if ((*(buf)).index) != 0 {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: buf index is NOT 0 fd=%d\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_map_buf_wncc\0".as_ptr()) as *const u8), (*(buf)).fd) };
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        if (((*(buf)).fd) < ((0 as u32))) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: invalid fd = %d\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_map_buf_wncc\0".as_ptr()) as *const u8), (*(buf)).fd) };
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        if ((*(buf)).offset) != 0 {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: offset is not supported, set to 0.\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_map_buf_wncc\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut ((*(inst)).cvpwnccbufs).lock)) as *mut mutex));
        {
            cbuf = { {
}
((((((((*((((&raw mut ((*(inst)).cvpwnccbufs).list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cvp_internal_buf) };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut cvp_internal_buf = { {
}
(((((((((*(cbuf)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cvp_internal_buf) }; cbuf = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(cbuf)).list)) as *mut list_head)) as *const list_head), (((((&raw mut ((*(inst)).cvpwnccbufs).list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                if (((((*(cbuf)).fd) as u32)) == ((*(buf)).fd)) {
                    if (((*(cbuf)).size) != ((*(buf)).size)) {
                        {
                            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                if ((msm_cvp_debug_out) == ((0 as i32))) {
                                    {
                                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: buf size mismatch\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_map_buf_wncc\0".as_ptr()) as *const u8)) };
                                    }
                                }
                            }
                        }
                        mutex_unlock((((&raw mut ((*(inst)).cvpwnccbufs).lock)) as *mut mutex));
                        return ((22 as i32)).wrapping_neg();
                    }
                    found = ((1 as i32)) != 0;
                    break '__kf_loop_1;
                }
            }
        }
        mutex_unlock((((&raw mut ((*(inst)).cvpwnccbufs).lock)) as *mut mutex));
        if found {
            print_internal_buffer((((1 as i32)) as u32), ((b"duplicate\0".as_ptr()) as *const u8), inst, cbuf);
            return ((22 as i32)).wrapping_neg();
        }
        dma_buf = msm_cvp_smem_get_dma_buf((((*(buf)).fd) as i32));
        if (!(!(dma_buf).is_null())) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: invalid fd = %d\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_map_buf_wncc\0".as_ptr()) as *const u8), (*(buf)).fd) };
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        cbuf = ((cvp_kmem_cache_zalloc((((&raw mut (*(cvp_driver)).buf_cache)) as *mut cvp_kmem_cache), (3264 as u32))) as *mut cvp_internal_buf);
        if (!(!(cbuf).is_null())) {
            msm_cvp_smem_put_dma_buf(((dma_buf) as *mut core::ffi::c_void));
            return ((12 as i32)).wrapping_neg();
        }
        smem = ((cvp_kmem_cache_zalloc((((&raw mut (*(cvp_driver)).smem_cache)) as *mut cvp_kmem_cache), (3264 as u32))) as *mut msm_cvp_smem);
        if (!(!(smem).is_null())) {
            cvp_kmem_cache_free((((&raw mut (*(cvp_driver)).buf_cache)) as *mut cvp_kmem_cache), ((cbuf) as *mut core::ffi::c_void));
            msm_cvp_smem_put_dma_buf(((dma_buf) as *mut core::ffi::c_void));
            return ((12 as i32)).wrapping_neg();
        }
        (*(smem)).dma_buf = dma_buf;
        (*(smem)).bitmap_index = (((64 as i32)) as u32);
        (*(smem)).pkt_type = (0 as u32);
        (*(smem)).buf_idx = (0 as u32);
        (*(smem)).fd = (*(buf)).fd;
        {
            if (((msm_cvp_debug) & ((64 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: %s: dma_buf = %llx\0".as_ptr()) as *const u8), get_debug_level_str((64 as i32)), ((b"msm_cvp_map_buf_wncc\0".as_ptr()) as *const u8), dma_buf) };
                    }
                }
            }
        }
        rc = msm_cvp_map_smem(inst, smem, ((b"map wncc\0".as_ptr()) as *const u8));
        if (rc) != 0 {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: map failed\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_map_buf_wncc\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
            }
            print_client_buffer((((1 as i32)) as u32), ((b"msm_cvp_map_buf_wncc\0".as_ptr()) as *const u8), inst, buf);
            break '__lbl_exit;
        }
        (*(cbuf)).smem = smem;
        (*(cbuf)).fd = (((*(buf)).fd) as i32);
        (*(cbuf)).size = (*(buf)).size;
        (*(cbuf)).offset = (*(buf)).offset;
        (*(cbuf)).ownership = (((1 as i32)) as u32);
        (*(cbuf)).index = (*(buf)).index;
        mutex_lock((((&raw mut ((*(inst)).cvpwnccbufs).lock)) as *mut mutex));
        if (((*(inst)).cvpwnccbufs_table) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_wncc_buffer))) {
            (*(inst)).cvpwnccbufs_table = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((28800 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((28800 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut msm_cvp_wncc_buffer);
            if (!(!((*(inst)).cvpwnccbufs_table).is_null())) {
                mutex_unlock((((&raw mut ((*(inst)).cvpwnccbufs).lock)) as *mut mutex));
                break '__lbl_exit;
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((2400 as i32)))) { break '__kf_loop_2; }
                if ((((*((*(inst)).cvpwnccbufs_table).wrapping_offset((i) as isize))).iova) == ((0 as u32))) {
                    list_add_tail((((&raw mut (*(cbuf)).list)) as *mut list_head), (((&raw mut ((*(inst)).cvpwnccbufs).list)) as *mut list_head));
                    { let __lp = ((&raw mut (*(inst)).cvpwnccbufs_num)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    ((*((*(inst)).cvpwnccbufs_table).wrapping_offset((i) as isize))).fd = (*(buf)).fd;
                    ((*((*(inst)).cvpwnccbufs_table).wrapping_offset((i) as isize))).iova = (*(smem)).device_addr;
                    ((*((*(inst)).cvpwnccbufs_table).wrapping_offset((i) as isize))).size = (*(smem)).size;
                    (*((((&raw mut (*(buf)).reserved)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = ((((i).wrapping_add((1 as i32)))) as u32);
                    (*(cbuf)).ktid = ((((i).wrapping_add((1 as i32)))) as u64);
                    {
                        if (((msm_cvp_debug) & ((64 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016msm_cvp: %4s: %s: wncc buf iova: 0x%08X\0".as_ptr()) as *const u8), get_debug_level_str((64 as i32)), ((b"msm_cvp_map_buf_wncc\0".as_ptr()) as *const u8), ((*((*(inst)).cvpwnccbufs_table).wrapping_offset((i) as isize))).iova) };
                                }
                            }
                        }
                    }
                    break '__kf_loop_2;
                }
            }
        }
        if ((i) == ((2400 as i32))) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: wncc buf table full - max (%u) already registered\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_map_buf_wncc\0".as_ptr()) as *const u8), (2400 as i32)) };
                        }
                    }
                }
            }
            mutex_unlock((((&raw mut ((*(inst)).cvpwnccbufs).lock)) as *mut mutex));
            rc = ((122 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        mutex_unlock((((&raw mut ((*(inst)).cvpwnccbufs).lock)) as *mut mutex));
        return rc;
    } // label: exit
    if ((*(smem)).device_addr) != 0 {
        msm_cvp_unmap_smem(inst, smem, ((b"unmap wncc\0".as_ptr()) as *const u8));
    }
    msm_cvp_smem_put_dma_buf((((*(smem)).dma_buf) as *mut core::ffi::c_void));
    cvp_kmem_cache_free((((&raw mut (*(cvp_driver)).buf_cache)) as *mut cvp_kmem_cache), ((cbuf) as *mut core::ffi::c_void));
    cbuf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_internal_buf);
    cvp_kmem_cache_free((((&raw mut (*(cvp_driver)).smem_cache)) as *mut cvp_kmem_cache), ((smem) as *mut core::ffi::c_void));
    smem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_smem);
    return rc;
    0 as i32
}

// source line 597
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cvp_unmap_buf_wncc(mut inst: *mut msm_cvp_inst, mut buf: *mut eva_kmd_buffer) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut found: bool = false;
    let mut cbuf: *mut cvp_internal_buf = (((3735928559 as u32)) as *mut cvp_internal_buf);
    let mut buf_id: u32 = 0 as u32;
    let mut buf_idx: u32 = 0 as u32;
    if (((((!(!(inst).is_null()))) || ((!(!((*(inst)).core).is_null()))))) || ((!(!(buf).is_null())))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: invalid params\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_unmap_buf_wncc\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*(inst)).session).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: invalid session\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_unmap_buf_wncc\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((*(buf)).index) != 0 {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: buf index is NOT 0 fd=%d\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_unmap_buf_wncc\0".as_ptr()) as *const u8), (*(buf)).fd) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    buf_id = (*((((&raw mut (*(buf)).reserved)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    if ((((buf_id) < ((((1 as i32)) as u32)))) || (((buf_id) >= ((((2401 as i32)) as u32))))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: invalid buffer id %d\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_unmap_buf_wncc\0".as_ptr()) as *const u8), (*((((&raw mut (*(buf)).reserved)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut ((*(inst)).cvpwnccbufs).lock)) as *mut mutex));
    if (((*(inst)).cvpwnccbufs_num) == ((0 as u32))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: no wncc buffers currently mapped\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_unmap_buf_wncc\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        mutex_unlock((((&raw mut ((*(inst)).cvpwnccbufs).lock)) as *mut mutex));
        return ((22 as i32)).wrapping_neg();
    }
    buf_idx = ((buf_id).wrapping_sub((((1 as i32)) as u32)));
    if ((((*((*(inst)).cvpwnccbufs_table).wrapping_offset((buf_idx) as isize))).iova) == ((0 as u32))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: buffer id %d not found\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_unmap_buf_wncc\0".as_ptr()) as *const u8), buf_id) };
                    }
                }
            }
        }
        mutex_unlock((((&raw mut ((*(inst)).cvpwnccbufs).lock)) as *mut mutex));
        return ((22 as i32)).wrapping_neg();
    }
    (*(buf)).fd = ((*((*(inst)).cvpwnccbufs_table).wrapping_offset((buf_idx) as isize))).fd;
    found = ((0 as i32)) != 0;
    {
        cbuf = { {
}
((((((((*((((&raw mut ((*(inst)).cvpwnccbufs).list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cvp_internal_buf) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut cvp_internal_buf = { {
}
(((((((((*(cbuf)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cvp_internal_buf) }; cbuf = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(cbuf)).list)) as *mut list_head)) as *const list_head), (((((&raw mut ((*(inst)).cvpwnccbufs).list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((((*(cbuf)).fd) as u32)) == ((*(buf)).fd)) {
                found = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    if (!(found)) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: buffer id %d not found\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_unmap_buf_wncc\0".as_ptr()) as *const u8), buf_id) };
                    }
                }
            }
        }
        print_client_buffer((((1 as i32)) as u32), ((b"msm_cvp_unmap_buf_wncc\0".as_ptr()) as *const u8), inst, buf);
        _wncc_print_cvpwnccbufs_table(inst);
        mutex_unlock((((&raw mut ((*(inst)).cvpwnccbufs).lock)) as *mut mutex));
        return ((22 as i32)).wrapping_neg();
    }
    if ((*((*(cbuf)).smem)).device_addr) != 0 {
        let mut idx: u64 = ((*(inst)).unused_wncc_bufs).ktid;
        (*((((&raw mut ((*(inst)).unused_wncc_bufs).smem)) as *mut msm_cvp_smem)).wrapping_offset((idx) as isize)) = (*((*(cbuf)).smem));
        { let __lp = ((&raw mut ((*(inst)).unused_wncc_bufs).nr)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        ((*(inst)).unused_wncc_bufs).nr = (if ((((*(inst)).unused_wncc_bufs).nr) > ((((8 as i32)) as u32))) { (((8 as i32)) as u32) } else { ((*(inst)).unused_wncc_bufs).nr });
        ((*(inst)).unused_wncc_bufs).ktid = { let __a: u64 = { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __nv }; let __b: u64 = (((8 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
    }
    if ((*((*(cbuf)).smem)).device_addr) != 0 {
        msm_cvp_unmap_smem(inst, (*(cbuf)).smem, ((b"unmap wncc\0".as_ptr()) as *const u8));
        msm_cvp_smem_put_dma_buf((((*((*(cbuf)).smem)).dma_buf) as *mut core::ffi::c_void));
    }
    list_del((((&raw mut (*(cbuf)).list)) as *mut list_head));
    ((*((*(inst)).cvpwnccbufs_table).wrapping_offset((buf_idx) as isize))).fd = (0 as u32);
    ((*((*(inst)).cvpwnccbufs_table).wrapping_offset((buf_idx) as isize))).iova = (0 as u32);
    ((*((*(inst)).cvpwnccbufs_table).wrapping_offset((buf_idx) as isize))).size = (0 as u32);
    { let __lp = ((&raw mut (*(inst)).cvpwnccbufs_num)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    if (((*(inst)).cvpwnccbufs_num) == ((0 as u32))) {
        kfree((((*(inst)).cvpwnccbufs_table) as *const core::ffi::c_void));
        (*(inst)).cvpwnccbufs_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_wncc_buffer);
    }
    mutex_unlock((((&raw mut ((*(inst)).cvpwnccbufs).lock)) as *mut mutex));
    cvp_kmem_cache_free((((&raw mut (*(cvp_driver)).smem_cache)) as *mut cvp_kmem_cache), (((*(cbuf)).smem) as *mut core::ffi::c_void));
    cvp_kmem_cache_free((((&raw mut (*(cvp_driver)).buf_cache)) as *mut cvp_kmem_cache), ((cbuf) as *mut core::ffi::c_void));
    return rc;
}

// source line 716
unsafe extern "C" fn _wncc_print_cvpwnccbufs_table(mut inst: *mut msm_cvp_inst) {
    let mut i: u32 = 0 as u32;
    let mut entries: u32 = (0 as u32);
    if (!(!(inst).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: invalid params\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"_wncc_print_cvpwnccbufs_table\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return;
    }
    if (((*(inst)).cvpwnccbufs_num) == ((0 as u32))) {
        {
            if (((msm_cvp_debug) & ((61416 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: %s: wncc buffer look-up table is empty\0".as_ptr()) as *const u8), get_debug_level_str((61416 as i32)), ((b"_wncc_print_cvpwnccbufs_table\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return;
    }
    if (!(!((*(inst)).cvpwnccbufs_table).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: invalid params\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"_wncc_print_cvpwnccbufs_table\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return;
    }
    {
        if (((msm_cvp_debug) & ((61416 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: %s: wncc buffer table:\0".as_ptr()) as *const u8), get_debug_level_str((61416 as i32)), ((b"_wncc_print_cvpwnccbufs_table\0".as_ptr()) as *const u8)) };
                }
            }
        }
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) < ((((2400 as i32)) as u32)))) && (((entries) < ((*(inst)).cvpwnccbufs_num))))) { break '__kf_loop_1; }
            if ((((*((*(inst)).cvpwnccbufs_table).wrapping_offset((i) as isize))).iova) != ((0 as u32))) {
                {
                    if (((msm_cvp_debug) & ((61416 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016msm_cvp: %4s: %s: buf_idx=%04d --> fd=%03d, iova=0x%08x, size=%d\0".as_ptr()) as *const u8), get_debug_level_str((61416 as i32)), ((b"_wncc_print_cvpwnccbufs_table\0".as_ptr()) as *const u8), i, ((*((*(inst)).cvpwnccbufs_table).wrapping_offset((i) as isize))).fd, ((*((*(inst)).cvpwnccbufs_table).wrapping_offset((i) as isize))).iova, ((*((*(inst)).cvpwnccbufs_table).wrapping_offset((i) as isize))).size) };
                            }
                        }
                    }
                }
                { let __old = entries; let __nv = (__old).wrapping_add(1); entries = __nv; __old };
            }
        }
    }
}

// source line 788
unsafe extern "C" fn _wncc_copy_oob_from_user(mut in_pkt: *mut eva_kmd_hfi_packet, mut wncc_oob: *mut eva_kmd_oob_wncc) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut oob_type: u32 = 0 as u32;
    let mut oob_buf_u: *mut eva_kmd_oob_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut eva_kmd_oob_buf);
    let mut wncc_oob_u: *mut eva_kmd_oob_wncc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut eva_kmd_oob_wncc);
    let mut wncc_oob_k: *mut eva_kmd_oob_wncc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut eva_kmd_oob_wncc);
    let mut i: u32 = 0 as u32;
    let mut num_addrs: u32 = 0 as u32;
    let mut __gu_err: i32 = 0 as i32;
    let mut __p: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_val: u32 = 0 as u32;
    let mut __gu_val: u64 = 0 as u64;
    let mut __gu_err__1: i32 = 0 as i32;
    let mut __p__2: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_ptr__3: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_val__4: u32 = 0 as u32;
    let mut __gu_val__5: u64 = 0 as u64;
    let mut __gu_err__6: i32 = 0 as i32;
    let mut __p__7: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_ptr__8: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_val__9: u32 = 0 as u32;
    let mut __gu_val__10: u64 = 0 as u64;
    let mut __gu_err__11: i32 = 0 as i32;
    let mut __p__12: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_ptr__13: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_val__14: u32 = 0 as u32;
    let mut __gu_val__15: u64 = 0 as u64;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                rc = (0 as i32);
                oob_type = (0 as u32);
                if (((!(!(in_pkt).is_null()))) || ((!(!(wncc_oob).is_null())))) {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: invalid params\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"_wncc_copy_oob_from_user\0".as_ptr()) as *const u8)) };
                                }
                            }
                        }
                    }
                    return ((22 as i32)).wrapping_neg();
                }
                oob_buf_u = (((*(in_pkt)).oob_buf) as *mut eva_kmd_oob_buf);
                if (!((access_ok(((oob_buf_u) as *const core::ffi::c_void), (131068u64))) != 0)) {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: invalid OOB buf pointer\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"_wncc_copy_oob_from_user\0".as_ptr()) as *const u8)) };
                                }
                            }
                        }
                    }
                    return ((22 as i32)).wrapping_neg();
                }
                if (!((access_ok((((((&raw mut (*(oob_buf_u)).oob_type)) as *mut u32)) as *const core::ffi::c_void), (4u64))) != 0)) {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: bad OOB buf pointer, oob_type inaccessible\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"_wncc_copy_oob_from_user\0".as_ptr()) as *const u8)) };
                                }
                            }
                        }
                    }
                    return ((22 as i32)).wrapping_neg();
                }
                rc = { let mut __gu_err: i32 = 0 as i32;
let mut __p: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_val: u32 = 0 as u32;
let mut __gu_val: u64 = 0 as u64;
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__gu_err = (0 as i32);
{
}
__p = (((&raw mut (*(oob_buf_u)).oob_type)) as *mut u32);
might_fault();
if (!((access_ok(((__p) as *const core::ffi::c_void), (4u64))) != 0)) {
    __kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
__p = ((__uaccess_mask_ptr(((__p) as *const core::ffi::c_void))) as *mut u32);
__rgu_ptr = __p;
(0 as i32);
{
}
uaccess_ttbr0_enable();
{
    {
        match __kabi_asm_goto_msm_eva_msm_cvp_buf_82((((&raw mut (__gu_val))) as *mut u64), ((__rgu_ptr) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
    __rgu_val = ((__gu_val) as u32);
}
uaccess_ttbr0_disable();
oob_type = __rgu_val;
__kforge_lbl_1 = 2; continue '__kforge_sm_1;
__kforge_lbl_1 = 1; continue '__kforge_sm_1;
}
1 => {
uaccess_ttbr0_disable();
__kforge_lbl_1 = 4; continue '__kforge_sm_1;
__kforge_lbl_1 = 2; continue '__kforge_sm_1;
}
2 => {
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
__kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
3 => {
__kforge_lbl_1 = 4; continue '__kforge_sm_1;
}
4 => {
oob_type = (0 as u32);
__gu_err = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__gu_err };
                if (rc) != 0 {
                    return rc;
                }
                if ((oob_type) != ((((1 as i32)) as u32))) {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: incorrect OOB type (%d) for wncc\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"_wncc_copy_oob_from_user\0".as_ptr()) as *const u8), oob_type) };
                                }
                            }
                        }
                    }
                    return ((22 as i32)).wrapping_neg();
                }
                wncc_oob_u = (((&raw mut (*(oob_buf_u)).wncc)) as *mut eva_kmd_oob_wncc);
                wncc_oob_k = wncc_oob;
                if (!((access_ok((((((&raw mut (*(wncc_oob_u)).metadata_bufs_offset)) as *mut u32)) as *const core::ffi::c_void), (4u64))) != 0)) {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: bad OOB buf pointer, wncc.metadata_bufs_offset inaccessible\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"_wncc_copy_oob_from_user\0".as_ptr()) as *const u8)) };
                                }
                            }
                        }
                    }
                    return ((22 as i32)).wrapping_neg();
                }
                rc = { let mut __gu_err__1: i32 = 0 as i32;
let mut __p__2: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_ptr__3: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_val__4: u32 = 0 as u32;
let mut __gu_val__5: u64 = 0 as u64;
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__gu_err__1 = (0 as i32);
{
}
__p__2 = (((&raw mut (*(wncc_oob_u)).metadata_bufs_offset)) as *mut u32);
might_fault();
if (!((access_ok(((__p__2) as *const core::ffi::c_void), (4u64))) != 0)) {
    __kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
__p__2 = ((__uaccess_mask_ptr(((__p__2) as *const core::ffi::c_void))) as *mut u32);
__rgu_ptr__3 = __p__2;
(0 as i32);
{
}
uaccess_ttbr0_enable();
{
    {
        match __kabi_asm_goto_msm_eva_msm_cvp_buf_83((((&raw mut (__gu_val__5))) as *mut u64), ((__rgu_ptr__3) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
    __rgu_val__4 = ((__gu_val__5) as u32);
}
uaccess_ttbr0_disable();
(*(wncc_oob_k)).metadata_bufs_offset = __rgu_val__4;
__kforge_lbl_1 = 2; continue '__kforge_sm_1;
__kforge_lbl_1 = 1; continue '__kforge_sm_1;
}
1 => {
uaccess_ttbr0_disable();
__kforge_lbl_1 = 4; continue '__kforge_sm_1;
__kforge_lbl_1 = 2; continue '__kforge_sm_1;
}
2 => {
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
__kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
3 => {
__kforge_lbl_1 = 4; continue '__kforge_sm_1;
}
4 => {
(*(wncc_oob_k)).metadata_bufs_offset = (0 as u32);
__gu_err__1 = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__gu_err__1 };
                if (rc) != 0 {
                    return rc;
                }
                if (((((*(wncc_oob_k)).metadata_bufs_offset) as u64)) > ((479 as u64))) {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: invalid wncc metadata bufs offset\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"_wncc_copy_oob_from_user\0".as_ptr()) as *const u8)) };
                                }
                            }
                        }
                    }
                    return ((22 as i32)).wrapping_neg();
                }
                if (!((access_ok((((((&raw mut (*(wncc_oob_u)).num_layers)) as *mut u32)) as *const core::ffi::c_void), (4u64))) != 0)) {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: bad OOB buf pointer, wncc.num_layers inaccessible\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"_wncc_copy_oob_from_user\0".as_ptr()) as *const u8)) };
                                }
                            }
                        }
                    }
                    return ((22 as i32)).wrapping_neg();
                }
                rc = { let mut __gu_err__6: i32 = 0 as i32;
let mut __p__7: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_ptr__8: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_val__9: u32 = 0 as u32;
let mut __gu_val__10: u64 = 0 as u64;
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__gu_err__6 = (0 as i32);
{
}
__p__7 = (((&raw mut (*(wncc_oob_u)).num_layers)) as *mut u32);
might_fault();
if (!((access_ok(((__p__7) as *const core::ffi::c_void), (4u64))) != 0)) {
    __kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
__p__7 = ((__uaccess_mask_ptr(((__p__7) as *const core::ffi::c_void))) as *mut u32);
__rgu_ptr__8 = __p__7;
(0 as i32);
{
}
uaccess_ttbr0_enable();
{
    {
        match __kabi_asm_goto_msm_eva_msm_cvp_buf_84((((&raw mut (__gu_val__10))) as *mut u64), ((__rgu_ptr__8) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
    __rgu_val__9 = ((__gu_val__10) as u32);
}
uaccess_ttbr0_disable();
(*(wncc_oob_k)).num_layers = __rgu_val__9;
__kforge_lbl_1 = 2; continue '__kforge_sm_1;
__kforge_lbl_1 = 1; continue '__kforge_sm_1;
}
1 => {
uaccess_ttbr0_disable();
__kforge_lbl_1 = 4; continue '__kforge_sm_1;
__kforge_lbl_1 = 2; continue '__kforge_sm_1;
}
2 => {
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
__kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
3 => {
__kforge_lbl_1 = 4; continue '__kforge_sm_1;
}
4 => {
(*(wncc_oob_k)).num_layers = (0 as u32);
__gu_err__6 = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__gu_err__6 };
                if (rc) != 0 {
                    return rc;
                }
                if (((((*(wncc_oob_k)).num_layers) < ((((1 as i32)) as u32)))) || ((((*(wncc_oob_k)).num_layers) > ((((4 as i32)) as u32))))) {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: invalid wncc num layers\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"_wncc_copy_oob_from_user\0".as_ptr()) as *const u8)) };
                                }
                            }
                        }
                    }
                    return ((22 as i32)).wrapping_neg();
                }
                {
                    i = (0 as u32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((*(wncc_oob_k)).num_layers))) { break '__kf_loop_1; }
                        if (!((access_ok((((((&raw mut ((*((((&raw mut (*(wncc_oob_u)).layers)) as *mut eva_kmd_wncc_layer)).wrapping_offset((i) as isize))).num_addrs)) as *mut u32)) as *const core::ffi::c_void), (4u64))) != 0)) {
                            {
                                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                                        {
                                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: bad OOB buf pointer, wncc.layers[%u].num_addrs inaccessible\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"_wncc_copy_oob_from_user\0".as_ptr()) as *const u8), i) };
                                        }
                                    }
                                }
                            }
                            return ((22 as i32)).wrapping_neg();
                        }
                        rc = { let mut __gu_err__11: i32 = 0 as i32;
let mut __p__12: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_ptr__13: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_val__14: u32 = 0 as u32;
let mut __gu_val__15: u64 = 0 as u64;
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__gu_err__11 = (0 as i32);
{
}
__p__12 = (((&raw mut ((*((((&raw mut (*(wncc_oob_u)).layers)) as *mut eva_kmd_wncc_layer)).wrapping_offset((i) as isize))).num_addrs)) as *mut u32);
might_fault();
if (!((access_ok(((__p__12) as *const core::ffi::c_void), (4u64))) != 0)) {
    __kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
__p__12 = ((__uaccess_mask_ptr(((__p__12) as *const core::ffi::c_void))) as *mut u32);
__rgu_ptr__13 = __p__12;
(0 as i32);
{
}
uaccess_ttbr0_enable();
{
    {
        match __kabi_asm_goto_msm_eva_msm_cvp_buf_85((((&raw mut (__gu_val__15))) as *mut u64), ((__rgu_ptr__13) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
    __rgu_val__14 = ((__gu_val__15) as u32);
}
uaccess_ttbr0_disable();
((*((((&raw mut (*(wncc_oob_k)).layers)) as *mut eva_kmd_wncc_layer)).wrapping_offset((i) as isize))).num_addrs = __rgu_val__14;
__kforge_lbl_1 = 2; continue '__kforge_sm_1;
__kforge_lbl_1 = 1; continue '__kforge_sm_1;
}
1 => {
uaccess_ttbr0_disable();
__kforge_lbl_1 = 4; continue '__kforge_sm_1;
__kforge_lbl_1 = 2; continue '__kforge_sm_1;
}
2 => {
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
__kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
3 => {
__kforge_lbl_1 = 4; continue '__kforge_sm_1;
}
4 => {
((*((((&raw mut (*(wncc_oob_k)).layers)) as *mut eva_kmd_wncc_layer)).wrapping_offset((i) as isize))).num_addrs = (0 as u32);
__gu_err__11 = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__gu_err__11 };
                        if (rc) != 0 {
                            break '__kf_loop_1;
                        }
                        num_addrs = ((*((((&raw mut (*(wncc_oob_k)).layers)) as *mut eva_kmd_wncc_layer)).wrapping_offset((i) as isize))).num_addrs;
                        if ((((num_addrs) < ((((1 as i32)) as u32)))) || (((num_addrs) > ((((4095 as i32)) as u32))))) {
                            {
                                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                                        {
                                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: invalid wncc num addrs for layer %u\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"_wncc_copy_oob_from_user\0".as_ptr()) as *const u8), i) };
                                        }
                                    }
                                }
                            }
                            rc = ((22 as i32)).wrapping_neg();
                            break '__kf_loop_1;
                        }
                        if (((!((access_ok((((((&raw mut ((*((((&raw mut (*(wncc_oob_u)).layers)) as *mut eva_kmd_wncc_layer)).wrapping_offset((i) as isize))).addrs)) as *mut eva_kmd_wncc_addr)) as *const core::ffi::c_void), ((((num_addrs) as u64)).wrapping_mul((8u64))))) != 0))) || ((!((access_ok((((((((((&raw mut ((*((((&raw mut (*(wncc_oob_u)).layers)) as *mut eva_kmd_wncc_layer)).wrapping_offset((i) as isize))).addrs)) as *mut eva_kmd_wncc_addr)).wrapping_offset((((num_addrs).wrapping_sub((((1 as i32)) as u32)))) as isize))) as *mut eva_kmd_wncc_addr)) as *const core::ffi::c_void), (8u64))) != 0)))) {
                            {
                                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                                        {
                                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: bad OOB buf pointer, wncc.layers[%u].addrs inaccessible\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"_wncc_copy_oob_from_user\0".as_ptr()) as *const u8), i) };
                                        }
                                    }
                                }
                            }
                            return ((22 as i32)).wrapping_neg();
                        }
                        rc = ((copy_from_user((((((&raw mut ((*((((&raw mut (*(wncc_oob_k)).layers)) as *mut eva_kmd_wncc_layer)).wrapping_offset((i) as isize))).addrs)) as *mut eva_kmd_wncc_addr)) as *mut core::ffi::c_void), (((((&raw mut ((*((((&raw mut (*(wncc_oob_u)).layers)) as *mut eva_kmd_wncc_layer)).wrapping_offset((i) as isize))).addrs)) as *mut eva_kmd_wncc_addr)) as *const core::ffi::c_void), ((((num_addrs) as u64)).wrapping_mul((8u64))))) as i32);
                        if (rc) != 0 {
                            break '__kf_loop_1;
                        }
                    }
                }
                return rc;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 907
unsafe extern "C" fn _wncc_map_metadata_bufs(mut in_pkt: *mut eva_kmd_hfi_packet, mut wncc_oob: *mut eva_kmd_oob_wncc, mut wncc_metadata: *mut *mut eva_kmd_wncc_metadata) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut wncc_metadata_bufs: *mut cvp_buf_type = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_buf_type);
    let mut dmabuf: *mut dma_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
    let mut vmap: cvp_dma_buf_vmap = { let mut __init: cvp_dma_buf_vmap = core::mem::zeroed();
__init };
    let mut num_layers: u32 = 0 as u32;
    let mut metadata_bufs_offset: u32 = 0 as u32;
    cvp_buf_map_set_vaddr((((&raw mut (vmap))) as *mut cvp_dma_buf_vmap), (((3735928495 as u32)) as *mut core::ffi::c_void));
    if (((((!(!(in_pkt).is_null()))) || ((!(!(wncc_metadata).is_null()))))) || ((!(!(wncc_oob).is_null())))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: invalid params\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"_wncc_map_metadata_bufs\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    num_layers = (*(wncc_oob)).num_layers;
    metadata_bufs_offset = (*(wncc_oob)).metadata_bufs_offset;
    if ((((num_layers) < ((((1 as i32)) as u32)))) || (((num_layers) > ((((4 as i32)) as u32))))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: invalid wncc num layers\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"_wncc_map_metadata_bufs\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((((metadata_bufs_offset) as u64)) > ({ let __a: u64 = (((1960u64)).wrapping_sub(((((num_layers) as u64)).wrapping_mul((44u64))))); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: invalid wncc metadata bufs offset\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"_wncc_map_metadata_bufs\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    wncc_metadata_bufs = (((((((((&raw mut (*(in_pkt)).pkt_data)) as *mut u32)).wrapping_offset((metadata_bufs_offset) as isize))) as *mut u32)) as *mut cvp_buf_type);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (num_layers))) { break '__kf_loop_1; }
            dmabuf = dma_buf_get(((*(wncc_metadata_bufs).wrapping_offset((i) as isize))).fd);
            if __kforge_is_err(((dmabuf) as *const core::ffi::c_void)) {
                rc = ((__kforge_ptr_err(((dmabuf) as *const core::ffi::c_void))) as i32);
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: dma_buf_get() failed for wncc_metadata_bufs[%d], rc %d\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"_wncc_map_metadata_bufs\0".as_ptr()) as *const u8), i, rc) };
                            }
                        }
                    }
                }
                break '__kf_loop_1;
            }
            if (((*(dmabuf)).size) < (((((((*((((&raw mut (*(wncc_oob)).layers)) as *mut eva_kmd_wncc_layer)).wrapping_offset((i) as isize))).num_addrs) as u64)).wrapping_mul((16u64))))) {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: wncc_metadata_bufs[%d] size insufficient for num addrs in oob\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"_wncc_map_metadata_bufs\0".as_ptr()) as *const u8), i) };
                            }
                        }
                    }
                }
                dma_buf_put(dmabuf);
                rc = ((22 as i32)).wrapping_neg();
                break '__kf_loop_1;
            }
            rc = dma_buf_begin_cpu_access(dmabuf, (((1 as i32)) as u32));
            if (rc) != 0 {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: dma_buf_begin_cpu_access() failed for wncc_metadata_bufs[%d], rc %d\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"_wncc_map_metadata_bufs\0".as_ptr()) as *const u8), i, rc) };
                            }
                        }
                    }
                }
                dma_buf_put(dmabuf);
                break '__kf_loop_1;
            }
            rc = msm_cvp_dma_buf_vmap(dmabuf, (((&raw mut (vmap))) as *mut cvp_dma_buf_vmap));
            if (rc) != 0 {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: dma_buf_vmap() failed for wncc_metadata_bufs[%d]\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"_wncc_map_metadata_bufs\0".as_ptr()) as *const u8), i) };
                            }
                        }
                    }
                }
                dma_buf_end_cpu_access(dmabuf, (((1 as i32)) as u32));
                dma_buf_put(dmabuf);
                break '__kf_loop_1;
            }
            {
                if (((msm_cvp_debug) & ((61416 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016msm_cvp: %4s: %s: wncc_metadata_bufs[%d] map.is_iomem is %d\0".as_ptr()) as *const u8), get_debug_level_str((61416 as i32)), ((b"_wncc_map_metadata_bufs\0".as_ptr()) as *const u8), i, ((((vmap).map).is_iomem) as i32)) };
                        }
                    }
                }
            }
            (*(wncc_metadata).wrapping_offset((i) as isize)) = (((vmap).vaddr) as *mut eva_kmd_wncc_metadata);
            dma_buf_put(dmabuf);
        }
    }
    if (rc) != 0 {
        _wncc_unmap_metadata_bufs(in_pkt, wncc_oob, wncc_metadata);
    }
    return rc;
}

// source line 994
unsafe extern "C" fn _wncc_unmap_metadata_bufs(mut in_pkt: *mut eva_kmd_hfi_packet, mut wncc_oob: *mut eva_kmd_oob_wncc, mut wncc_metadata: *mut *mut eva_kmd_wncc_metadata) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut wncc_metadata_bufs: *mut cvp_buf_type = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_buf_type);
    let mut dmabuf: *mut dma_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
    let mut vmap: cvp_dma_buf_vmap = { let mut __init: cvp_dma_buf_vmap = core::mem::zeroed();
__init };
    let mut num_layers: u32 = 0 as u32;
    let mut metadata_bufs_offset: u32 = 0 as u32;
    if (((((!(!(in_pkt).is_null()))) || ((!(!(wncc_metadata).is_null()))))) || ((!(!(wncc_oob).is_null())))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: invalid params\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"_wncc_unmap_metadata_bufs\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    num_layers = (*(wncc_oob)).num_layers;
    metadata_bufs_offset = (*(wncc_oob)).metadata_bufs_offset;
    if ((((num_layers) < ((((1 as i32)) as u32)))) || (((num_layers) > ((((4 as i32)) as u32))))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: invalid wncc num layers\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"_wncc_unmap_metadata_bufs\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((((metadata_bufs_offset) as u64)) > ({ let __a: u64 = (((1960u64)).wrapping_sub(((((num_layers) as u64)).wrapping_mul((44u64))))); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: invalid wncc metadata bufs offset\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"_wncc_unmap_metadata_bufs\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    wncc_metadata_bufs = (((((((((&raw mut (*(in_pkt)).pkt_data)) as *mut u32)).wrapping_offset((metadata_bufs_offset) as isize))) as *mut u32)) as *mut cvp_buf_type);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (num_layers))) { break '__kf_loop_1; }
            if (!(!((*(wncc_metadata).wrapping_offset((i) as isize))).is_null())) {
                continue '__kf_loop_1;
            }
            dmabuf = dma_buf_get(((*(wncc_metadata_bufs).wrapping_offset((i) as isize))).fd);
            if __kforge_is_err(((dmabuf) as *const core::ffi::c_void)) {
                rc = (((__kforge_ptr_err(((dmabuf) as *const core::ffi::c_void))).wrapping_neg()) as i32);
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: dma_buf_get() failed for wncc_metadata_bufs[%d], rc %d\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"_wncc_unmap_metadata_bufs\0".as_ptr()) as *const u8), i, rc) };
                            }
                        }
                    }
                }
                break '__kf_loop_1;
            }
            cvp_buf_map_set_vaddr((((&raw mut (vmap))) as *mut cvp_dma_buf_vmap), (((*(wncc_metadata).wrapping_offset((i) as isize))) as *mut core::ffi::c_void));
            msm_cvp_dma_buf_vunmap(dmabuf, (((&raw mut (vmap))) as *mut cvp_dma_buf_vmap));
            (*(wncc_metadata).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut eva_kmd_wncc_metadata);
            rc = dma_buf_end_cpu_access(dmabuf, (((1 as i32)) as u32));
            dma_buf_put(dmabuf);
            if (rc) != 0 {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: dma_buf_end_cpu_access() failed for wncc_metadata_bufs[%d], rc %d\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"_wncc_unmap_metadata_bufs\0".as_ptr()) as *const u8), i, rc) };
                            }
                        }
                    }
                }
                break '__kf_loop_1;
            }
        }
    }
    return rc;
}

// source line 1057
unsafe extern "C" fn init_wncc_bufs() -> i32 {
    let mut i: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_exit_fail: {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((8 as i32)))) { break '__kf_loop_1; }
                (*((((&raw mut (wncc_buf_pool).bufs)) as *mut *mut eva_kmd_oob_wncc)).wrapping_offset((i) as isize)) = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((131064u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((131064u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut eva_kmd_oob_wncc);
                if (!(!((*((((&raw mut (wncc_buf_pool).bufs)) as *mut *mut eva_kmd_oob_wncc)).wrapping_offset((i) as isize))).is_null())) {
                    { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old };
                    break '__lbl_exit_fail;
                }
            }
        }
        (wncc_buf_pool).used_bitmap = (0 as u32);
        (wncc_buf_pool).allocated = ((1 as i32)) != 0;
        return (0 as i32);
    } // label: exit_fail
    '__kf_loop_2: while ((i) >= ((0 as i32))) {
        kfree((((*((((&raw mut (wncc_buf_pool).bufs)) as *mut *mut eva_kmd_oob_wncc)).wrapping_offset((i) as isize))) as *const core::ffi::c_void));
        { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old };
    }
    return ((12 as i32)).wrapping_neg();
    0 as i32
}

// source line 1081
unsafe extern "C" fn alloc_wncc_buf(mut wob: *mut wncc_oob_buf) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    mutex_lock((((&raw mut (wncc_buf_pool).lock)) as *mut mutex));
    if (!((wncc_buf_pool).allocated)) {
        rc = init_wncc_bufs();
        if (rc) != 0 {
            mutex_unlock((((&raw mut (wncc_buf_pool).lock)) as *mut mutex));
            return rc;
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((8 as i32)))) { break '__kf_loop_1; }
            if (!(((((((wncc_buf_pool).used_bitmap) as u64)) & ((((1 as u64)) << ((i) as u32))))) != 0)) {
                { let __lp = ((&raw mut (wncc_buf_pool).used_bitmap)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << ((i) as u32))) as u32))); *__lp = __nv; __nv };
                (*(wob)).bitmap_idx = ((i) as u32);
                (*(wob)).buf = (*((((&raw mut (wncc_buf_pool).bufs)) as *mut *mut eva_kmd_oob_wncc)).wrapping_offset((i) as isize));
                mutex_unlock((((&raw mut (wncc_buf_pool).lock)) as *mut mutex));
                return (0 as i32);
            }
        }
    }
    mutex_unlock((((&raw mut (wncc_buf_pool).lock)) as *mut mutex));
    (*(wob)).bitmap_idx = (((255 as i32)) as u32);
    (*(wob)).buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((131064u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((131064u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut eva_kmd_oob_wncc);
    if (!(!((*(wob)).buf).is_null())) {
        rc = ((12 as i32)).wrapping_neg();
    } else {
        rc = (0 as i32);
    }
    return rc;
}

// source line 1115
unsafe extern "C" fn free_wncc_buf(mut wob: *mut wncc_oob_buf) {
    if (!(!(wob).is_null())) {
        return;
    }
    if (((*(wob)).bitmap_idx) == ((((255 as i32)) as u32))) {
        kfree((((*(wob)).buf) as *const core::ffi::c_void));
        return;
    }
    if (((*(wob)).bitmap_idx) < ((((8 as i32)) as u32))) {
        mutex_lock((((&raw mut (wncc_buf_pool).lock)) as *mut mutex));
        { let __lp = ((&raw mut (wncc_buf_pool).used_bitmap)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((((1 as u64)) << (((*(wob)).bitmap_idx) as u32))))) as u32))); *__lp = __nv; __nv };
        memset((((*(wob)).buf) as *mut core::ffi::c_void), (0 as i32), (131064u64));
        (*(wob)).buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut eva_kmd_oob_wncc);
        mutex_unlock((((&raw mut (wncc_buf_pool).lock)) as *mut mutex));
    }
}

// source line 1134
unsafe extern "C" fn eva_calculate_crc(mut pbuf: *mut u32, mut size: u32) -> u32 {
    let mut crc_value: u64 = (0 as u64);
    {
        let mut i: u32 = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ({ let __a: u64 = ((size) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))) { break '__kf_loop_1; }
            { let __old = crc_value; let __nv = __old.wrapping_add((((*((pbuf).wrapping_offset((i) as isize)))) as u64)); crc_value = __nv; __nv };
        }
    }
    return ((((crc_value) & ((((4294967295 as u32)) as u64)))) as u32);
}

// source line 1143
unsafe extern "C" fn msm_cvp_proc_oob_wncc(mut inst: *mut msm_cvp_inst, mut in_pkt: *mut eva_kmd_hfi_packet) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut wncc_oob: *mut eva_kmd_oob_wncc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut eva_kmd_oob_wncc);
    let mut wob: wncc_oob_buf = core::mem::zeroed::<wncc_oob_buf>();
    let mut wncc_metadata: [*mut eva_kmd_wncc_metadata; 4] = core::mem::zeroed::<[*mut eva_kmd_wncc_metadata; 4]>();
    let mut wncc_metadata_bufs: *mut cvp_buf_type = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_buf_type);
    let mut dmabuf: *mut dma_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut empty: bool = false;
    let mut buf_id: u32 = 0 as u32;
    let mut buf_idx: u32 = 0 as u32;
    let mut buf_offset: u32 = 0 as u32;
    let mut iova: u32 = 0 as u32;
    '__lbl_exit: {
        rc = (0 as i32);
        empty = ((0 as i32)) != 0;
        if (((((!(!(inst).is_null()))) || ((!(!((*(inst)).core).is_null()))))) || ((!(!(in_pkt).is_null())))) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: invalid params\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_proc_oob_wncc\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        rc = alloc_wncc_buf((((&raw mut (wob))) as *mut wncc_oob_buf));
        if (rc) != 0 {
            return ((12 as i32)).wrapping_neg();
        }
        wncc_oob = (wob).buf;
        rc = _wncc_copy_oob_from_user(in_pkt, wncc_oob);
        if (rc) != 0 {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: OOB buf copying failed\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_proc_oob_wncc\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
            }
            break '__lbl_exit;
        }
        memset((((((&raw mut (wncc_metadata))) as *mut *mut eva_kmd_wncc_metadata)) as *mut core::ffi::c_void), (0 as i32), (32 as u64));
        rc = _wncc_map_metadata_bufs(in_pkt, wncc_oob, (((&raw mut (wncc_metadata))) as *mut *mut eva_kmd_wncc_metadata));
        if (rc) != 0 {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: failed to map wncc metadata bufs\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_proc_oob_wncc\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
            }
            break '__lbl_exit;
        }
        mutex_lock((((&raw mut ((*(inst)).cvpwnccbufs).lock)) as *mut mutex));
        if (((((*(inst)).cvpwnccbufs_num) == ((0 as u32)))) || ((((*(inst)).cvpwnccbufs_table) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_wncc_buffer))))) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: no wncc bufs currently mapped\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_proc_oob_wncc\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
            }
            empty = ((1 as i32)) != 0;
            rc = ((22 as i32)).wrapping_neg();
        }
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !((((!(empty))) && (((i) < ((*(wncc_oob)).num_layers))))) { break '__kf_loop_1; }
                {
                    j = (0 as u32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((j) < (((*((((&raw mut (*(wncc_oob)).layers)) as *mut eva_kmd_wncc_layer)).wrapping_offset((i) as isize))).num_addrs))) { break '__kf_loop_2; }
                        buf_id = ((*((((&raw mut ((*((((&raw mut (*(wncc_oob)).layers)) as *mut eva_kmd_wncc_layer)).wrapping_offset((i) as isize))).addrs)) as *mut eva_kmd_wncc_addr)).wrapping_offset((j) as isize))).buffer_id;
                        if ((((buf_id) < ((((1 as i32)) as u32)))) || (((buf_id) >= ((((2401 as i32)) as u32))))) {
                            {
                                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                                        {
                                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: invalid wncc buf id %u in layer #%u address #%u\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_proc_oob_wncc\0".as_ptr()) as *const u8), buf_id, i, j) };
                                        }
                                    }
                                }
                            }
                            rc = ((22 as i32)).wrapping_neg();
                            break '__kf_loop_2;
                        }
                        buf_idx = ((buf_id).wrapping_sub((((1 as i32)) as u32)));
                        if ((((*((*(inst)).cvpwnccbufs_table).wrapping_offset((buf_idx) as isize))).iova) == ((0 as u32))) {
                            {
                                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                                        {
                                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: unmapped wncc buf id %u in layer #%u address #%u\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_proc_oob_wncc\0".as_ptr()) as *const u8), buf_id, i, j) };
                                        }
                                    }
                                }
                            }
                            rc = ((22 as i32)).wrapping_neg();
                            break '__kf_loop_2;
                        }
                        buf_offset = ((*((((&raw mut ((*((((&raw mut (*(wncc_oob)).layers)) as *mut eva_kmd_wncc_layer)).wrapping_offset((i) as isize))).addrs)) as *mut eva_kmd_wncc_addr)).wrapping_offset((j) as isize))).offset;
                        if ((buf_offset) >= (((*((*(inst)).cvpwnccbufs_table).wrapping_offset((buf_idx) as isize))).size)) {
                            {
                                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                                        {
                                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: invalid wncc buf offset %u in layer #%u address #%u\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_proc_oob_wncc\0".as_ptr()) as *const u8), buf_offset, i, j) };
                                        }
                                    }
                                }
                            }
                            rc = ((22 as i32)).wrapping_neg();
                            break '__kf_loop_2;
                        }
                        iova = ((((*((*(inst)).cvpwnccbufs_table).wrapping_offset((buf_idx) as isize))).iova).wrapping_add(buf_offset));
                        eva_kmd_wncc_metadata::__bf_set_iova_lsb((((((*((((&raw mut (wncc_metadata))) as *mut *mut eva_kmd_wncc_metadata)).wrapping_offset((i) as isize))).wrapping_offset((j) as isize))) as *mut eva_kmd_wncc_metadata), ((iova) as u64));
                        eva_kmd_wncc_metadata::__bf_set_iova_msb((((((*((((&raw mut (wncc_metadata))) as *mut *mut eva_kmd_wncc_metadata)).wrapping_offset((i) as isize))).wrapping_offset((j) as isize))) as *mut eva_kmd_wncc_metadata), ((((iova) >> (((22 as i32)) as u32))) as u64));
                    }
                }
                wncc_metadata_bufs = (((((((((&raw mut (*(in_pkt)).pkt_data)) as *mut u32)).wrapping_offset(((*(wncc_oob)).metadata_bufs_offset) as isize))) as *mut u32)) as *mut cvp_buf_type);
                dmabuf = dma_buf_get(((*(wncc_metadata_bufs).wrapping_offset((i) as isize))).fd);
                if __kforge_is_err(((dmabuf) as *const core::ffi::c_void)) {
                    rc = ((__kforge_ptr_err(((dmabuf) as *const core::ffi::c_void))) as i32);
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: dma_buf_get() failed for wncc_metadata_bufs[%d], rc %d\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_proc_oob_wncc\0".as_ptr()) as *const u8), i, rc) };
                                }
                            }
                        }
                    }
                    break '__kf_loop_1;
                }
                if (((*(dmabuf)).size) < (((((*(wncc_metadata_bufs).wrapping_offset((i) as isize))).size) as u64))) {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: wncc_metadata_bufs[%d] size %d is more than dma buf size %d\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_proc_oob_wncc\0".as_ptr()) as *const u8), i, ((*(wncc_metadata_bufs).wrapping_offset((i) as isize))).size, (*(dmabuf)).size) };
                                }
                            }
                        }
                    }
                    dma_buf_put(dmabuf);
                    rc = ((22 as i32)).wrapping_neg();
                    break '__kf_loop_1;
                }
                dma_buf_put(dmabuf);
                if ((((((*(wncc_metadata_bufs).wrapping_offset((i) as isize))).debug_flags) & ((((1 as i32)) as u32)))) != ((0 as u32))) {
                    ((*(wncc_metadata_bufs).wrapping_offset((i) as isize))).crc = eva_calculate_crc((((*((((&raw mut (wncc_metadata))) as *mut *mut eva_kmd_wncc_metadata)).wrapping_offset((i) as isize))) as *mut u32), ((*(wncc_metadata_bufs).wrapping_offset((i) as isize))).size);
                    {
                        if (((msm_cvp_debug) & ((64 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016msm_cvp: %4s: %s: updated CRC 0x%x\0".as_ptr()) as *const u8), get_debug_level_str((64 as i32)), ((b"msm_cvp_proc_oob_wncc\0".as_ptr()) as *const u8), ((*(wncc_metadata_bufs).wrapping_offset((i) as isize))).crc) };
                                }
                            }
                        }
                    }
                }
            }
        }
        mutex_unlock((((&raw mut ((*(inst)).cvpwnccbufs).lock)) as *mut mutex));
        if (_wncc_unmap_metadata_bufs(in_pkt, wncc_oob, (((&raw mut (wncc_metadata))) as *mut *mut eva_kmd_wncc_metadata))) != 0 {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: failed to unmap wncc metadata bufs\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_proc_oob_wncc\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
            }
        }
    } // label: exit
    free_wncc_buf((((&raw mut (wob))) as *mut wncc_oob_buf));
    return rc;
    0 as i32
}

// source line 1281
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cvp_proc_oob(mut inst: *mut msm_cvp_inst, mut in_pkt: *mut eva_kmd_hfi_packet) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut cmd_hdr: *mut cvp_hfi_cmd_session_hdr = ((in_pkt) as *mut cvp_hfi_cmd_session_hdr);
    if (((((!(!(inst).is_null()))) || ((!(!((*(inst)).core).is_null()))))) || ((!(!(in_pkt).is_null())))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: invalid params\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_proc_oob\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    match ((core::ptr::read_unaligned(((&raw mut (*(cmd_hdr)).packet_type)) as *const u32)) as i128) {
        67178590 => '__kf_sw_1: {
            rc = msm_cvp_proc_oob_wncc(inst, in_pkt);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return rc;
}

// source line 1304
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cvp_cache_operations(mut smem: *mut msm_cvp_smem, mut r#type: u32, mut offset: u32, mut size: u32) {
    let mut cache_op: u32 = 0 as u32;
    if msm_cvp_cacheop_disabled {
        return;
    }
    if (!(!(smem).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: invalid params\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_cache_operations\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return;
    }
    match ((r#type) as i128) {
        1 => '__kf_sw_1: {
            cache_op = (0 as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            cache_op = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            cache_op = (((2 as i32)) as u32);
        },
    }
    {
        if (((msm_cvp_debug) & ((64 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: %s: cache operation enabled for dma_buf: %llx, cache_op: %d, offset: %d, size: %d\n\0".as_ptr()) as *const u8), get_debug_level_str((64 as i32)), ((b"msm_cvp_cache_operations\0".as_ptr()) as *const u8), (*(smem)).dma_buf, cache_op, offset, size) };
                }
            }
        }
    }
    msm_cvp_smem_cache_operations((*(smem)).dma_buf, cache_op, ((offset) as u64), ((size) as u64));
}

// source line 1334
unsafe extern "C" fn msm_cvp_session_find_smem(mut inst: *mut msm_cvp_inst, mut dma_buf: *mut dma_buf, mut pkt_type: u32) -> *mut msm_cvp_smem {
    let mut smem: *mut msm_cvp_smem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_smem);
    let mut frame: *mut msm_cvp_frame = (((3735928559 as u32)) as *mut msm_cvp_frame);
    let mut buf: *mut cvp_internal_buf = (((3735928559 as u32)) as *mut cvp_internal_buf);
    let mut i: i32 = 0 as i32;
    if ((((*(inst)).dma_cache).nr) > ((((64 as i32)) as u32))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_smem);
    }
    mutex_lock((((&raw mut ((*(inst)).dma_cache).lock)) as *mut mutex));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (((*(inst)).dma_cache).nr))) { break '__kf_loop_1; }
            if (((*((*((((&raw mut ((*(inst)).dma_cache).entries)) as *mut *mut msm_cvp_smem)).wrapping_offset((i) as isize)))).dma_buf) == (dma_buf)) {
                {
                    set_bit(((i) as i64), (((((&raw mut ((*(inst)).dma_cache).usage_bitmap)) as *mut u64)) as *mut u64));
                    {
                        if (((msm_cvp_debug) & ((64 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016msm_cvp: %4s: Set %x bit %d dma_cache bitmap 0x%llx\n\0".as_ptr()) as *const u8), get_debug_level_str((64 as i32)), (*(inst)).sess_id, i, ((*(inst)).dma_cache).usage_bitmap) };
                                }
                            }
                        }
                    }
                }
                smem = (*((((&raw mut ((*(inst)).dma_cache).entries)) as *mut *mut msm_cvp_smem)).wrapping_offset((i) as isize));
                (*(smem)).bitmap_index = ((i) as u32);
                (*(smem)).pkt_type = pkt_type;
                atomic_inc((((&raw mut (*(smem)).refcount)) as *mut atomic_t));
                msm_cvp_smem_put_dma_buf((((*(smem)).dma_buf) as *mut core::ffi::c_void));
                mutex_unlock((((&raw mut ((*(inst)).dma_cache).lock)) as *mut mutex));
                print_smem((((64 as i32)) as u32), ((b"found in cache\0".as_ptr()) as *const u8), inst, smem);
                return smem;
            }
        }
    }
    mutex_unlock((((&raw mut ((*(inst)).dma_cache).lock)) as *mut mutex));
    mutex_lock((((&raw mut ((*(inst)).persistbufs).lock)) as *mut mutex));
    {
        buf = { {
}
((((((((*((((&raw mut ((*(inst)).persistbufs).list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cvp_internal_buf) };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut cvp_internal_buf = { {
}
(((((((((*(buf)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cvp_internal_buf) }; buf = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(buf)).list)) as *mut list_head)) as *const list_head), (((((&raw mut ((*(inst)).persistbufs).list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
            smem = (*(buf)).smem;
            if ((!(smem).is_null()) && ((((*(smem)).dma_buf) == (dma_buf)))) {
                atomic_inc((((&raw mut (*(smem)).refcount)) as *mut atomic_t));
                msm_cvp_smem_put_dma_buf((((*(smem)).dma_buf) as *mut core::ffi::c_void));
                mutex_unlock((((&raw mut ((*(inst)).persistbufs).lock)) as *mut mutex));
                print_smem((((64 as i32)) as u32), ((b"found in persist\0".as_ptr()) as *const u8), inst, smem);
                return smem;
            }
        }
    }
    mutex_unlock((((&raw mut ((*(inst)).persistbufs).lock)) as *mut mutex));
    mutex_lock((((&raw mut ((*(inst)).frames).lock)) as *mut mutex));
    {
        frame = { {
}
((((((((*((((&raw mut ((*(inst)).frames).list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_cvp_frame) };
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __v: *mut msm_cvp_frame = { {
}
(((((((((*(frame)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_cvp_frame) }; frame = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(frame)).list)) as *mut list_head)) as *const list_head), (((((&raw mut ((*(inst)).frames).list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_3; }
            {
                i = (0 as i32);
                let mut __kf_first_4: bool = true;
                '__kf_loop_4: loop {
                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < ((*(frame)).nr))) { break '__kf_loop_4; }
                    smem = ((*((((&raw mut (*(frame)).bufs)) as *mut cvp_internal_buf)).wrapping_offset((i) as isize))).smem;
                    if ((!(smem).is_null()) && ((((*(smem)).dma_buf) == (dma_buf)))) {
                        atomic_inc((((&raw mut (*(smem)).refcount)) as *mut atomic_t));
                        msm_cvp_smem_put_dma_buf((((*(smem)).dma_buf) as *mut core::ffi::c_void));
                        mutex_unlock((((&raw mut ((*(inst)).frames).lock)) as *mut mutex));
                        print_smem((((64 as i32)) as u32), ((b"found in frame\0".as_ptr()) as *const u8), inst, smem);
                        return smem;
                    }
                }
            }
        }
    }
    mutex_unlock((((&raw mut ((*(inst)).frames).lock)) as *mut mutex));
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_smem);
}

// source line 1401
unsafe extern "C" fn msm_cvp_session_add_smem(mut inst: *mut msm_cvp_inst, mut smem: *mut msm_cvp_smem) -> i32 {
    let mut i: u32 = 0 as u32;
    let mut smem2: *mut msm_cvp_smem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_smem);
    mutex_lock((((&raw mut ((*(inst)).dma_cache).lock)) as *mut mutex));
    if ((((*(inst)).dma_cache).nr) < ((((64 as i32)) as u32))) {
        (*((((&raw mut ((*(inst)).dma_cache).entries)) as *mut *mut msm_cvp_smem)).wrapping_offset((((*(inst)).dma_cache).nr) as isize)) = smem;
        {
            set_bit(((((*(inst)).dma_cache).nr) as i64), (((((&raw mut ((*(inst)).dma_cache).usage_bitmap)) as *mut u64)) as *mut u64));
            {
                if (((msm_cvp_debug) & ((64 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016msm_cvp: %4s: Set %x bit %d dma_cache bitmap 0x%llx\n\0".as_ptr()) as *const u8), get_debug_level_str((64 as i32)), (*(inst)).sess_id, ((*(inst)).dma_cache).nr, ((*(inst)).dma_cache).usage_bitmap) };
                        }
                    }
                }
            }
        }
        (*(smem)).bitmap_index = ((*(inst)).dma_cache).nr;
        { let __lp = ((&raw mut ((*(inst)).dma_cache).nr)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        i = (*(smem)).bitmap_index;
    } else {
        i = ((find_first_zero_bit((((((&raw mut ((*(inst)).dma_cache).usage_bitmap)) as *mut u64)) as *const u64), (((64 as i32)) as u64))) as u32);
        if ((i) < ((((64 as i32)) as u32))) {
            smem2 = (*((((&raw mut ((*(inst)).dma_cache).entries)) as *mut *mut msm_cvp_smem)).wrapping_offset((i) as isize));
            msm_cvp_unmap_smem(inst, smem2, ((b"unmap cpu\0".as_ptr()) as *const u8));
            msm_cvp_smem_put_dma_buf((((*(smem2)).dma_buf) as *mut core::ffi::c_void));
            cvp_kmem_cache_free((((&raw mut (*(cvp_driver)).smem_cache)) as *mut cvp_kmem_cache), ((smem2) as *mut core::ffi::c_void));
            (*((((&raw mut ((*(inst)).dma_cache).entries)) as *mut *mut msm_cvp_smem)).wrapping_offset((i) as isize)) = smem;
            (*(smem)).bitmap_index = i;
            {
                set_bit(((i) as i64), (((((&raw mut ((*(inst)).dma_cache).usage_bitmap)) as *mut u64)) as *mut u64));
                {
                    if (((msm_cvp_debug) & ((64 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016msm_cvp: %4s: Set %x bit %d dma_cache bitmap 0x%llx\n\0".as_ptr()) as *const u8), get_debug_level_str((64 as i32)), (*(inst)).sess_id, i, ((*(inst)).dma_cache).usage_bitmap) };
                            }
                        }
                    }
                }
            }
        } else {
            atomic_inc((((&raw mut (*(smem)).refcount)) as *mut atomic_t));
            {
                if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: reached limit, fallback to buf mapping list\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ((b"msm_cvp_session_add_smem\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
            }
            {
                if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: fd %d, dma_buf %#llx, smem->refcount %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ((b"msm_cvp_session_add_smem\0".as_ptr()) as *const u8), (*(smem)).fd, (*(smem)).dma_buf, atomic_read((((((&raw mut (*(smem)).refcount)) as *mut atomic_t)) as *const atomic_t))) };
                        }
                    }
                }
            }
            mutex_unlock((((&raw mut ((*(inst)).dma_cache).lock)) as *mut mutex));
            return ((12 as i32)).wrapping_neg();
        }
    }
    atomic_inc((((&raw mut (*(smem)).refcount)) as *mut atomic_t));
    mutex_unlock((((&raw mut ((*(inst)).dma_cache).lock)) as *mut mutex));
    {
        if (((msm_cvp_debug) & ((64 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: %s: Added entry %d into cache\n\0".as_ptr()) as *const u8), get_debug_level_str((64 as i32)), ((b"msm_cvp_session_add_smem\0".as_ptr()) as *const u8), i) };
                }
            }
        }
    }
    {
        if (((msm_cvp_debug) & ((64 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: %s: fd %d, dma_buf %#llx, smem->refcount %d\n\0".as_ptr()) as *const u8), get_debug_level_str((64 as i32)), ((b"msm_cvp_session_add_smem\0".as_ptr()) as *const u8), (*(smem)).fd, (*(smem)).dma_buf, atomic_read((((((&raw mut (*(smem)).refcount)) as *mut atomic_t)) as *const atomic_t))) };
                }
            }
        }
    }
    return (0 as i32);
}

// source line 1448
unsafe extern "C" fn msm_cvp_session_get_smem(mut inst: *mut msm_cvp_inst, mut buf: *mut cvp_buf_type, mut is_persist: bool, mut pkt_type: u32) -> *mut msm_cvp_smem {
    let mut rc: i32 = 0 as i32;
    let mut found: i32 = 0 as i32;
    let mut smem: *mut msm_cvp_smem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_smem);
    let mut dma_buf: *mut dma_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
    '__lbl_exit: {
        '__lbl_exit2: {
            rc = (0 as i32);
            found = (1 as i32);
            smem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_smem);
            dma_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
            if (((*(buf)).fd) < ((0 as i32))) {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: Invalid fd = %d\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_session_get_smem\0".as_ptr()) as *const u8), (*(buf)).fd) };
                            }
                        }
                    }
                }
                return (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_smem);
            }
            dma_buf = msm_cvp_smem_get_dma_buf((*(buf)).fd);
            if (!(!(dma_buf).is_null())) {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: Invalid fd = %d\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_session_get_smem\0".as_ptr()) as *const u8), (*(buf)).fd) };
                            }
                        }
                    }
                }
                return (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_smem);
            }
            if is_persist {
                smem = ((cvp_kmem_cache_zalloc((((&raw mut (*(cvp_driver)).smem_cache)) as *mut cvp_kmem_cache), (3264 as u32))) as *mut msm_cvp_smem);
                if (!(!(smem).is_null())) {
                    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_smem);
                }
                (*(smem)).dma_buf = dma_buf;
                (*(smem)).bitmap_index = (((64 as i32)) as u32);
                (*(smem)).pkt_type = pkt_type;
                { let __lp = ((&raw mut (*(smem)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((256 as i32)) as u32))); *__lp = __nv; __nv };
                (*(smem)).fd = (((*(buf)).fd) as u32);
                atomic_inc((((&raw mut (*(smem)).refcount)) as *mut atomic_t));
                rc = msm_cvp_map_smem(inst, smem, ((b"map cpu\0".as_ptr()) as *const u8));
                if (rc) != 0 {
                    break '__lbl_exit;
                }
                if (!((((((*(buf)).size) <= ((*(smem)).size))) && ((((*(buf)).size) <= ((((*(smem)).size).wrapping_sub((*(buf)).offset)))))))) {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: invalid offset %d or size %d persist\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_session_get_smem\0".as_ptr()) as *const u8), (*(buf)).offset, (*(buf)).size) };
                                }
                            }
                        }
                    }
                    break '__lbl_exit2;
                }
                return smem;
            }
            smem = msm_cvp_session_find_smem(inst, dma_buf, pkt_type);
            if (!(!(smem).is_null())) {
                found = (0 as i32);
                smem = ((cvp_kmem_cache_zalloc((((&raw mut (*(cvp_driver)).smem_cache)) as *mut cvp_kmem_cache), (3264 as u32))) as *mut msm_cvp_smem);
                if (!(!(smem).is_null())) {
                    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_smem);
                }
                (*(smem)).dma_buf = dma_buf;
                (*(smem)).bitmap_index = (((64 as i32)) as u32);
                (*(smem)).pkt_type = pkt_type;
                (*(smem)).fd = (((*(buf)).fd) as u32);
                if is_params_pkt(((pkt_type) as i32)) {
                    { let __lp = ((&raw mut (*(smem)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((256 as i32)) as u32))); *__lp = __nv; __nv };
                }
                rc = msm_cvp_map_smem(inst, smem, ((b"map cpu\0".as_ptr()) as *const u8));
                if (rc) != 0 {
                    break '__lbl_exit;
                }
                if (!((((((*(buf)).size) <= ((*(smem)).size))) && ((((*(buf)).size) <= ((((*(smem)).size).wrapping_sub((*(buf)).offset)))))))) {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: invalid buf %d %d fd %d dma 0x%llx %s %d type %#x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_session_get_smem\0".as_ptr()) as *const u8), (*(buf)).offset, (*(buf)).size, (*(buf)).fd, dma_buf, (*(dma_buf)).name, (*(dma_buf)).size, pkt_type) };
                                }
                            }
                        }
                    }
                    break '__lbl_exit2;
                }
                rc = msm_cvp_session_add_smem(inst, smem);
                if (((rc) != 0) && (((rc) != (((12 as i32)).wrapping_neg())))) {
                    break '__lbl_exit2;
                }
                return smem;
            }
            if (!((((((*(buf)).size) <= ((*(smem)).size))) && ((((*(buf)).size) <= ((((*(smem)).size).wrapping_sub((*(buf)).offset)))))))) {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: invalid offset %d or size %d found\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_session_get_smem\0".as_ptr()) as *const u8), (*(buf)).offset, (*(buf)).size) };
                            }
                        }
                    }
                }
                if (found) != 0 {
                    mutex_lock((((&raw mut ((*(inst)).dma_cache).lock)) as *mut mutex));
                    atomic_dec((((&raw mut (*(smem)).refcount)) as *mut atomic_t));
                    mutex_unlock((((&raw mut ((*(inst)).dma_cache).lock)) as *mut mutex));
                    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_smem);
                }
                break '__lbl_exit2;
            }
            return smem;
        } // label: exit2
        msm_cvp_unmap_smem(inst, smem, ((b"unmap cpu\0".as_ptr()) as *const u8));
    } // label: exit
    msm_cvp_smem_put_dma_buf(((dma_buf) as *mut core::ffi::c_void));
    cvp_kmem_cache_free((((&raw mut (*(cvp_driver)).smem_cache)) as *mut cvp_kmem_cache), ((smem) as *mut core::ffi::c_void));
    smem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_smem);
    return smem;
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_smem)
}

// source line 1543
unsafe extern "C" fn msm_cvp_unmap_user_persist_buf(mut inst: *mut msm_cvp_inst, mut buf: *mut cvp_buf_type, mut pkt_type: u32, mut buf_idx: u32, mut iova: *mut u32) -> i32 {
    let mut ptr: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut pbuf: *mut cvp_internal_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_internal_buf);
    let mut smem: *mut msm_cvp_smem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_smem);
    let mut dma_buf: *mut dma_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
    if (!(!(inst).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: invalid params\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_unmap_user_persist_buf\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    dma_buf = msm_cvp_smem_get_dma_buf((*(buf)).fd);
    if (!(!(dma_buf).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut ((*(inst)).persistbufs).lock)) as *mut mutex));
    mutex_lock((((&raw mut ((*(inst)).dma_cache).lock)) as *mut mutex));
    {
        { { let __v: *mut list_head = (*((((&raw mut ((*(inst)).persistbufs).list)) as *mut list_head))).next; ptr = __v; __v }; { let __v: *mut list_head = (*(ptr)).next; next = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut list_head = next; ptr = __v; __v }; { let __v: *mut list_head = (*(ptr)).next; next = __v; __v } }; }
            if !((!((list_is_head(((ptr) as *const list_head), (((((&raw mut ((*(inst)).persistbufs).list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            pbuf = { {
}
(((((((ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cvp_internal_buf) };
            smem = (*(pbuf)).smem;
            if ((((dma_buf) == ((*(smem)).dma_buf))) && (((((*(smem)).flags) & ((((256 as i32)) as u32)))) != 0)) {
                if atomic_dec_and_test((((&raw mut (*(smem)).refcount)) as *mut atomic_t)) {
                    (*(iova)) = (*(smem)).device_addr;
                    {
                        if (((msm_cvp_debug) & ((64 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016msm_cvp: %4s: Unmap persist fd %d, dma_buf %#llx iova %#x\n\0".as_ptr()) as *const u8), get_debug_level_str((64 as i32)), (*(pbuf)).fd, (*(smem)).dma_buf, (*(iova))) };
                                }
                            }
                        }
                    }
                    list_del((((&raw mut (*(pbuf)).list)) as *mut list_head));
                    if (((((is_params_pkt(((pkt_type) as i32))) as i32)) != 0) && ((((*(smem)).bitmap_index) < ((((64 as i32)) as u32))))) {
                        {
                            clear_bit((((*(smem)).bitmap_index) as i64), (((((&raw mut ((*(inst)).dma_cache).usage_bitmap)) as *mut u64)) as *mut u64));
                            {
                                if (((msm_cvp_debug) & ((64 as i32)))) != 0 {
                                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                                        {
                                            { {
}
_printk(((b"\x016msm_cvp: %4s: clear %x bit %d dma_cache bitmap 0x%llx\n\0".as_ptr()) as *const u8), get_debug_level_str((64 as i32)), (*(inst)).sess_id, (*(smem)).bitmap_index, ((*(inst)).dma_cache).usage_bitmap) };
                                        }
                                    }
                                }
                            }
                        }
                        print_smem((((64 as i32)) as u32), ((b"Map dereference\0".as_ptr()) as *const u8), inst, smem);
                        { let __lp = ((&raw mut (*(smem)).buf_idx)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((268435456 as i32)) as u32))); *__lp = __nv; __nv };
                    } else {
                        msm_cvp_unmap_smem(inst, smem, ((b"unmap user persist\0".as_ptr()) as *const u8));
                        msm_cvp_smem_put_dma_buf((((*(smem)).dma_buf) as *mut core::ffi::c_void));
                        cvp_kmem_cache_free((((&raw mut (*(cvp_driver)).smem_cache)) as *mut cvp_kmem_cache), ((smem) as *mut core::ffi::c_void));
                        smem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_smem);
                    }
                    cvp_kmem_cache_free((((&raw mut (*(cvp_driver)).buf_cache)) as *mut cvp_kmem_cache), ((pbuf) as *mut core::ffi::c_void));
                    mutex_unlock((((&raw mut ((*(inst)).dma_cache).lock)) as *mut mutex));
                    mutex_unlock((((&raw mut ((*(inst)).persistbufs).lock)) as *mut mutex));
                    dma_buf_put(dma_buf);
                    return (0 as i32);
                }
                {
                    if (((msm_cvp_debug) & ((4 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016msm_cvp: %4s: %s - pbuf in use, smem refcount: %d\0".as_ptr()) as *const u8), get_debug_level_str((4 as i32)), ((b"msm_cvp_unmap_user_persist_buf\0".as_ptr()) as *const u8), (*((*(pbuf)).smem)).refcount) };
                            }
                        }
                    }
                }
                mutex_unlock((((&raw mut ((*(inst)).dma_cache).lock)) as *mut mutex));
                mutex_unlock((((&raw mut ((*(inst)).persistbufs).lock)) as *mut mutex));
                dma_buf_put(dma_buf);
                return ((11 as i32)).wrapping_neg();
            }
        }
    }
    mutex_unlock((((&raw mut ((*(inst)).dma_cache).lock)) as *mut mutex));
    mutex_unlock((((&raw mut ((*(inst)).persistbufs).lock)) as *mut mutex));
    dma_buf_put(dma_buf);
    return ((22 as i32)).wrapping_neg();
}

// source line 1612
unsafe extern "C" fn msm_cvp_map_user_persist_buf(mut inst: *mut msm_cvp_inst, mut buf: *mut cvp_buf_type, mut pkt_type: u32, mut buf_idx: u32, mut iova: *mut u32) -> i32 {
    let mut smem: *mut msm_cvp_smem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_smem);
    let mut ptr: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut pbuf: *mut cvp_internal_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_internal_buf);
    let mut dma_buf: *mut dma_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
    let mut ret: i32 = 0 as i32;
    '__lbl_exit: {
        smem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_smem);
        if (!(!(inst).is_null())) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: invalid params\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_map_user_persist_buf\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        dma_buf = msm_cvp_smem_get_dma_buf((*(buf)).fd);
        if (!(!(dma_buf).is_null())) {
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut ((*(inst)).persistbufs).lock)) as *mut mutex));
        if (!(!((((*(inst)).persistbufs).list).next).is_null())) {
            mutex_unlock((((&raw mut ((*(inst)).persistbufs).lock)) as *mut mutex));
            return ((22 as i32)).wrapping_neg();
        }
        {
            { { let __v: *mut list_head = (*((((&raw mut ((*(inst)).persistbufs).list)) as *mut list_head))).next; ptr = __v; __v }; { let __v: *mut list_head = (*(ptr)).next; next = __v; __v } };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut list_head = next; ptr = __v; __v }; { let __v: *mut list_head = (*(ptr)).next; next = __v; __v } }; }
                if !((!((list_is_head(((ptr) as *const list_head), (((((&raw mut ((*(inst)).persistbufs).list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                if (!(!(ptr).is_null())) {
                    return ((22 as i32)).wrapping_neg();
                }
                pbuf = { {
}
(((((((ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cvp_internal_buf) };
                if ((dma_buf) == ((*((*(pbuf)).smem)).dma_buf)) {
                    (*(pbuf)).size = (if (((*(pbuf)).size) >= ((*(buf)).size)) { (*(pbuf)).size } else { (*(buf)).size });
                    (*(iova)) = (((*((*(pbuf)).smem)).device_addr).wrapping_add((*(buf)).offset));
                    mutex_unlock((((&raw mut ((*(inst)).persistbufs).lock)) as *mut mutex));
                    atomic_inc((((&raw mut (*((*(pbuf)).smem)).refcount)) as *mut atomic_t));
                    dma_buf_put(dma_buf);
                    {
                        if (((msm_cvp_debug) & ((64 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016msm_cvp: %4s: map persist Reuse fd %d, dma_buf %#llx\n\0".as_ptr()) as *const u8), get_debug_level_str((64 as i32)), (*(pbuf)).fd, (*((*(pbuf)).smem)).dma_buf) };
                                }
                            }
                        }
                    }
                    return (0 as i32);
                }
            }
        }
        mutex_unlock((((&raw mut ((*(inst)).persistbufs).lock)) as *mut mutex));
        dma_buf_put(dma_buf);
        pbuf = ((cvp_kmem_cache_zalloc((((&raw mut (*(cvp_driver)).buf_cache)) as *mut cvp_kmem_cache), (3264 as u32))) as *mut cvp_internal_buf);
        if (!(!(pbuf).is_null())) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s failed to allocate kmem obj\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_map_user_persist_buf\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
            }
            return ((12 as i32)).wrapping_neg();
        }
        if is_params_pkt(((pkt_type) as i32)) {
            smem = msm_cvp_session_get_smem(inst, buf, ((0 as i32)) != 0, pkt_type);
        } else {
            smem = msm_cvp_session_get_smem(inst, buf, ((1 as i32)) != 0, pkt_type);
        }
        if (!(!(smem).is_null())) {
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        (*(smem)).pkt_type = pkt_type;
        (*(smem)).buf_idx = buf_idx;
        (*(smem)).fd = (((*(buf)).fd) as u32);
        (*(pbuf)).smem = smem;
        (*(pbuf)).fd = (*(buf)).fd;
        (*(pbuf)).size = (*(buf)).size;
        (*(pbuf)).offset = (*(buf)).offset;
        (*(pbuf)).ownership = (((1 as i32)) as u32);
        mutex_lock((((&raw mut ((*(inst)).persistbufs).lock)) as *mut mutex));
        list_add_tail((((&raw mut (*(pbuf)).list)) as *mut list_head), (((&raw mut ((*(inst)).persistbufs).list)) as *mut list_head));
        mutex_unlock((((&raw mut ((*(inst)).persistbufs).lock)) as *mut mutex));
        print_internal_buffer((((64 as i32)) as u32), ((b"map persist\0".as_ptr()) as *const u8), inst, pbuf);
        (*(iova)) = (((*(smem)).device_addr).wrapping_add((*(buf)).offset));
        return (0 as i32);
    } // label: exit
    cvp_kmem_cache_free((((&raw mut (*(cvp_driver)).buf_cache)) as *mut cvp_kmem_cache), ((pbuf) as *mut core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 1707
unsafe extern "C" fn msm_cvp_map_frame_buf(mut inst: *mut msm_cvp_inst, mut buf: *mut cvp_buf_type, mut frame: *mut msm_cvp_frame, mut pkt_type: u32, mut buf_idx: u32) -> u32 {
    let mut iova: u32 = (0 as u32);
    let mut smem: *mut msm_cvp_smem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_smem);
    let mut core: *mut msm_cvp_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_core);
    let mut ops_tbl: *mut cvp_hfi_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_ops);
    let mut dev: *mut iris_hfi_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iris_hfi_device);
    let mut nr: u32 = 0 as u32;
    let mut r#type: u32 = 0 as u32;
    let mut ipcc_reg_base_iova: u32 = 0 as u32;
    let mut ipcc_reg_size: u32 = 0 as u32;
    core = (*(cvp_driver)).cvp_core;
    if !(core).is_null() {
        ops_tbl = (*(core)).dev_ops;
        if !(ops_tbl).is_null() {
            dev = (((*(ops_tbl)).hfi_device_data) as *mut iris_hfi_device);
        }
    }
    if (!(!(dev).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as u32);
    }
    ipcc_reg_base_iova = (*((*(dev)).res)).ipcc_reg_base_iova;
    ipcc_reg_size = (*((*(dev)).res)).ipcc_reg_size;
    if (((!(!(inst).is_null()))) || ((!(!(frame).is_null())))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: invalid params\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_map_frame_buf\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return (0 as u32);
    }
    nr = (*(frame)).nr;
    if ((nr) == ((((40 as i32)) as u32))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: max frame buffer reached\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_map_frame_buf\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return (0 as u32);
    }
    smem = msm_cvp_session_get_smem(inst, buf, ((0 as i32)) != 0, pkt_type);
    if (!(!(smem).is_null())) {
        return (0 as u32);
    }
    (*(smem)).buf_idx = buf_idx;
    ((*((((&raw mut (*(frame)).bufs)) as *mut cvp_internal_buf)).wrapping_offset((nr) as isize))).fd = (*(buf)).fd;
    ((*((((&raw mut (*(frame)).bufs)) as *mut cvp_internal_buf)).wrapping_offset((nr) as isize))).smem = smem;
    ((*((((&raw mut (*(frame)).bufs)) as *mut cvp_internal_buf)).wrapping_offset((nr) as isize))).size = (*(buf)).size;
    ((*((((&raw mut (*(frame)).bufs)) as *mut cvp_internal_buf)).wrapping_offset((nr) as isize))).offset = (*(buf)).offset;
    print_internal_buffer((((64 as i32)) as u32), ((b"map cpu\0".as_ptr()) as *const u8), inst, (((((((&raw mut (*(frame)).bufs)) as *mut cvp_internal_buf)).wrapping_offset((nr) as isize))) as *mut cvp_internal_buf));
    { let __lp = ((&raw mut (*(frame)).nr)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    r#type = (((3 as i32)) as u32);
    msm_cvp_cache_operations(smem, r#type, (*(buf)).offset, (*(buf)).size);
    iova = (((*(smem)).device_addr).wrapping_add((*(buf)).offset));
    if trigger_smmu_fault {
        { let __old = frame_count; let __nv = (__old).wrapping_add(1); frame_count = __nv; __old };
        if (({ let __a: u32 = frame_count; let __b: u32 = (((200 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) == ((0 as u32))) {
            { let __old = iova; let __nv = __old.wrapping_sub((((16777216 as i32)) as u32)); iova = __nv; __nv };
            if ((((iova) >= (ipcc_reg_base_iova))) && (((iova) <= (((ipcc_reg_base_iova).wrapping_add(ipcc_reg_size)))))) {
                { let __old = iova; let __nv = __old.wrapping_add(((ipcc_reg_size).wrapping_mul((((2 as i32)) as u32)))); iova = __nv; __nv };
            }
            frame_count = (0 as u32);
            trigger_smmu_fault = ((0 as i32)) != 0;
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: generating fault address %#x\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), iova) };
                        }
                    }
                }
            }
        }
    }
    return iova;
}

// source line 1786
unsafe extern "C" fn msm_cvp_unmap_frame_buf(mut inst: *mut msm_cvp_inst, mut frame: *mut msm_cvp_frame) {
    let mut i: u32 = 0 as u32;
    let mut r#type: u32 = 0 as u32;
    let mut smem: *mut msm_cvp_smem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_smem);
    let mut buf: *mut cvp_internal_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_internal_buf);
    r#type = (((2 as i32)) as u32);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((i) < ((*(frame)).nr))) { break '__kf_loop_1; }
            buf = (((((((&raw mut (*(frame)).bufs)) as *mut cvp_internal_buf)).wrapping_offset((i) as isize))) as *mut cvp_internal_buf);
            smem = (*(buf)).smem;
            msm_cvp_cache_operations(smem, r#type, (*(buf)).offset, (*(buf)).size);
            if (((*(smem)).bitmap_index) >= ((((64 as i32)) as u32))) {
                if atomic_dec_and_test((((&raw mut (*(smem)).refcount)) as *mut atomic_t)) {
                    msm_cvp_unmap_smem(inst, smem, ((b"unmap cpu\0".as_ptr()) as *const u8));
                    dma_heap_buffer_free((*(smem)).dma_buf);
                    { let __lp = ((&raw mut (*(smem)).buf_idx)) as *mut u32; let __old = *__lp; let __nv = (__old | ((3735879680 as u32))); *__lp = __nv; __nv };
                    cvp_kmem_cache_free((((&raw mut (*(cvp_driver)).smem_cache)) as *mut cvp_kmem_cache), ((smem) as *mut core::ffi::c_void));
                    (*(buf)).smem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_smem);
                }
            } else {
                mutex_lock((((&raw mut ((*(inst)).dma_cache).lock)) as *mut mutex));
                if atomic_dec_and_test((((&raw mut (*(smem)).refcount)) as *mut atomic_t)) {
                    {
                        clear_bit((((*(smem)).bitmap_index) as i64), (((((&raw mut ((*(inst)).dma_cache).usage_bitmap)) as *mut u64)) as *mut u64));
                        {
                            if (((msm_cvp_debug) & ((64 as i32)))) != 0 {
                                if ((msm_cvp_debug_out) == ((0 as i32))) {
                                    {
                                        { {
}
_printk(((b"\x016msm_cvp: %4s: clear %x bit %d dma_cache bitmap 0x%llx\n\0".as_ptr()) as *const u8), get_debug_level_str((64 as i32)), (*(inst)).sess_id, (*(smem)).bitmap_index, ((*(inst)).dma_cache).usage_bitmap) };
                                    }
                                }
                            }
                        }
                    }
                    print_smem((((64 as i32)) as u32), ((b"Map dereference\0".as_ptr()) as *const u8), inst, smem);
                    { let __lp = ((&raw mut (*(smem)).buf_idx)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((268435456 as i32)) as u32))); *__lp = __nv; __nv };
                }
                mutex_unlock((((&raw mut ((*(inst)).dma_cache).lock)) as *mut mutex));
            }
        }
    }
    cvp_kmem_cache_free((((&raw mut (*(cvp_driver)).frame_cache)) as *mut cvp_kmem_cache), ((frame) as *mut core::ffi::c_void));
}

// source line 1829
unsafe extern "C" fn backup_frame_buffers(mut inst: *mut msm_cvp_inst, mut frame: *mut msm_cvp_frame) {
    let mut i: i32 = (((*(frame)).nr) as i32);
    if ((((i) == ((0 as i32)))) || (((i) > ((40 as i32))))) {
        return;
    }
    ((*(inst)).last_frame).ktid = (*(frame)).ktid;
    ((*(inst)).last_frame).nr = (*(frame)).nr;
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old };
            if (((*(((*((((&raw mut (*(frame)).bufs)) as *mut cvp_internal_buf)).wrapping_offset((i) as isize))).smem)).bitmap_index) < ((((64 as i32)) as u32))) {
                ((*(inst)).last_frame).nr = (0 as u32);
                return;
            }
            (*((((&raw mut ((*(inst)).last_frame).smem)) as *mut msm_cvp_smem)).wrapping_offset((i) as isize)) = (*(((*((((&raw mut (*(frame)).bufs)) as *mut cvp_internal_buf)).wrapping_offset((i) as isize))).smem));
        }
        if !((i) != 0) { break '__kf_loop_1; }
    }
}

// source line 1856
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cvp_unmap_frame(mut inst: *mut msm_cvp_inst, mut ktid: u64) {
    let mut frame: *mut msm_cvp_frame = (((3735928559 as u32)) as *mut msm_cvp_frame);
    let mut dummy1: *mut msm_cvp_frame = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_frame);
    let mut found: bool = false;
    if (!(!(inst).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: invalid params\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_unmap_frame\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return;
    }
    { let __old = ktid; let __nv = (__old & ((9223372036854775807 as u64))); ktid = __nv; __nv };
    {
        if (((msm_cvp_debug) & ((64 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: %s: (%#x) unmap frame %llu\n\0".as_ptr()) as *const u8), get_debug_level_str((64 as i32)), ((b"msm_cvp_unmap_frame\0".as_ptr()) as *const u8), (*(inst)).sess_id, ktid) };
                }
            }
        }
    }
    found = ((0 as i32)) != 0;
    mutex_lock((((&raw mut ((*(inst)).frames).lock)) as *mut mutex));
    {
        { { let __v: *mut msm_cvp_frame = { {
}
((((((((*((((&raw mut ((*(inst)).frames).list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_cvp_frame) }; frame = __v; __v }; { let __v: *mut msm_cvp_frame = { {
}
(((((((((*(frame)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_cvp_frame) }; dummy1 = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut msm_cvp_frame = dummy1; frame = __v; __v }; { let __v: *mut msm_cvp_frame = { {
}
(((((((((*(dummy1)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_cvp_frame) }; dummy1 = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(frame)).list)) as *mut list_head)) as *const list_head), (((((&raw mut ((*(inst)).frames).list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(frame)).ktid) == (ktid)) {
                found = ((1 as i32)) != 0;
                list_del((((&raw mut (*(frame)).list)) as *mut list_head));
                {
                    if (((msm_cvp_debug) & ((8 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016msm_cvp: %4s: %s: pkt_type %08x sess_id %08x trans_id <> ktid %llu\n\0".as_ptr()) as *const u8), get_debug_level_str((8 as i32)), ((b"msm_cvp_unmap_frame\0".as_ptr()) as *const u8), (*(frame)).pkt_type, (*(inst)).sess_id, (*(frame)).ktid) };
                            }
                        }
                    }
                }
                backup_frame_buffers(inst, frame);
                msm_cvp_unmap_frame_buf(inst, frame);
                break '__kf_loop_1;
            }
        }
    }
    mutex_unlock((((&raw mut ((*(inst)).frames).lock)) as *mut mutex));
    if (!(found)) {
        if (((msm_cvp_debug) & ((8 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: %s frame %llu not found!\n\0".as_ptr()) as *const u8), get_debug_level_str((8 as i32)), ((b"msm_cvp_unmap_frame\0".as_ptr()) as *const u8), ktid) };
                }
            }
        }
    }
}

// source line 1898
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cvp_unmap_user_persist(mut inst: *mut msm_cvp_inst, mut in_pkt: *mut eva_kmd_hfi_packet, mut offset: u32, mut buf_num: u32) -> i32 {
    let mut buf: *mut cvp_buf_type = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_buf_type);
    let mut cmd_hdr: *mut cvp_hfi_cmd_session_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_cmd_session_hdr);
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut iova: u32 = 0 as u32;
    if (((!((offset) != 0))) || ((!((buf_num) != 0)))) {
        return (0 as i32);
    }
    if ((((offset) as u64)) < ((11 as u64))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: Incorrect offset in cmd %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_unmap_user_persist\0".as_ptr()) as *const u8), offset) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    cmd_hdr = ((in_pkt) as *mut cvp_hfi_cmd_session_hdr);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (buf_num))) { break '__kf_loop_1; }
            buf = (((((((((&raw mut (*(in_pkt)).pkt_data)) as *mut u32)).wrapping_offset((offset) as isize))) as *mut u32)) as *mut cvp_buf_type);
            { let __old = offset; let __nv = __old.wrapping_add((((11 as u64)) as u32)); offset = __nv; __nv };
            if (((((*(buf)).fd) < ((0 as i32)))) || ((!(((*(buf)).size) != 0)))) {
                continue '__kf_loop_1;
            }
            ret = msm_cvp_unmap_user_persist_buf(inst, buf, core::ptr::read_unaligned(((&raw mut (*(cmd_hdr)).packet_type)) as *const u32), ((i) as u32), (((&raw mut (iova))) as *mut u32));
            if (ret) != 0 {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: buf %d unmap failed.\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_unmap_user_persist\0".as_ptr()) as *const u8), i) };
                            }
                        }
                    }
                }
                return ret;
            }
            (*(buf)).fd = ((iova) as i32);
        }
    }
    return (0 as i32);
}

// source line 1936
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cvp_map_user_persist(mut inst: *mut msm_cvp_inst, mut in_pkt: *mut eva_kmd_hfi_packet, mut offset: u32, mut buf_num: u32, mut fd_arr: *mut u32) -> i32 {
    let mut buf: *mut cvp_buf_type = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_buf_type);
    let mut cmd_hdr: *mut cvp_hfi_cmd_session_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_cmd_session_hdr);
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut iova: u32 = 0 as u32;
    let mut ktid: u64 = 0 as u64;
    if (((!((offset) != 0))) || ((!((buf_num) != 0)))) {
        return (0 as i32);
    }
    if ((((offset) as u64)) < ((11 as u64))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: Incorrect offset in cmd %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_map_user_persist\0".as_ptr()) as *const u8), offset) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    ktid = ((atomic64_inc_return((((&raw mut (*((*(inst)).core)).kernel_trans_id)) as *mut atomic64_t))) as u64);
    { let __old = ktid; let __nv = (__old & ((9223372036854775807 as u64))); ktid = __nv; __nv };
    cmd_hdr = ((in_pkt) as *mut cvp_hfi_cmd_session_hdr);
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(cmd_hdr)).client_data)) as *mut cvp_hfi_client)).kdata)) as *mut u64, ktid);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (buf_num))) { break '__kf_loop_1; }
            buf = (((((((((&raw mut (*(in_pkt)).pkt_data)) as *mut u32)).wrapping_offset((offset) as isize))) as *mut u32)) as *mut cvp_buf_type);
            { let __old = offset; let __nv = __old.wrapping_add((((11 as u64)) as u32)); offset = __nv; __nv };
            if (((((*(buf)).fd) < ((0 as i32)))) || ((!(((*(buf)).size) != 0)))) {
                continue '__kf_loop_1;
            }
            ret = msm_cvp_map_user_persist_buf(inst, buf, core::ptr::read_unaligned(((&raw mut (*(cmd_hdr)).packet_type)) as *const u32), ((i) as u32), (((&raw mut (iova))) as *mut u32));
            if (ret) != 0 {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: buf %d map failed.\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_map_user_persist\0".as_ptr()) as *const u8), i) };
                            }
                        }
                    }
                }
                return ret;
            }
            (*(fd_arr).wrapping_offset((i) as isize)) = (((*(buf)).fd) as u32);
            (*(buf)).fd = ((iova) as i32);
        }
    }
    return (0 as i32);
}

// source line 1984
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cvp_map_frame(mut inst: *mut msm_cvp_inst, mut in_pkt: *mut eva_kmd_hfi_packet, mut offset: u32, mut buf_num: u32) -> i32 {
    let mut buf: *mut cvp_buf_type = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_buf_type);
    let mut i: i32 = 0 as i32;
    let mut iova: u32 = 0 as u32;
    let mut ktid: u64 = 0 as u64;
    let mut frame: *mut msm_cvp_frame = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_frame);
    let mut cmd_hdr: *mut cvp_hfi_cmd_session_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_cmd_session_hdr);
    let mut instance: *mut msm_cvp_inst = (((3735928559 as u32)) as *mut msm_cvp_inst);
    let mut core: *mut msm_cvp_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_core);
    core = (*(cvp_driver)).cvp_core;
    if (!(!(core).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    ktid = ((atomic64_inc_return((((&raw mut (*((*(inst)).core)).kernel_trans_id)) as *mut atomic64_t))) as u64);
    { let __old = ktid; let __nv = (__old & ((9223372036854775807 as u64))); ktid = __nv; __nv };
    cmd_hdr = ((in_pkt) as *mut cvp_hfi_cmd_session_hdr);
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(cmd_hdr)).client_data)) as *mut cvp_hfi_client)).kdata)) as *mut u64, ktid);
    if (((!((offset) != 0))) || ((!((buf_num) != 0)))) {
        return (0 as i32);
    }
    if ((((offset) as u64)) < ((11 as u64))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: Incorrect offset in cmd %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_map_frame\0".as_ptr()) as *const u8), offset) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        if (((msm_cvp_debug) & ((8 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: %s:   pkt_type %08x sess_id %08x trans_id %u ktid %llu\n\0".as_ptr()) as *const u8), get_debug_level_str((8 as i32)), ((b"msm_cvp_map_frame\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(cmd_hdr)).packet_type)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(cmd_hdr)).session_id)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(cmd_hdr)).client_data)) as *mut cvp_hfi_client)).transaction_id)) as *const u32), ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(cmd_hdr)).client_data)) as *mut cvp_hfi_client)).kdata)) as *const u64)) & ((9223372036854775807 as u64)))) };
                }
            }
        }
    }
    frame = ((cvp_kmem_cache_zalloc((((&raw mut (*(cvp_driver)).frame_cache)) as *mut cvp_kmem_cache), (3264 as u32))) as *mut msm_cvp_frame);
    if (!(!(frame).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(frame)).ktid = ktid;
    (*(frame)).nr = (0 as u32);
    (*(frame)).pkt_type = core::ptr::read_unaligned(((&raw mut (*(cmd_hdr)).packet_type)) as *const u32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (buf_num))) { break '__kf_loop_1; }
            buf = (((((((((&raw mut (*(in_pkt)).pkt_data)) as *mut u32)).wrapping_offset((offset) as isize))) as *mut u32)) as *mut cvp_buf_type);
            { let __old = offset; let __nv = __old.wrapping_add((((11 as u64)) as u32)); offset = __nv; __nv };
            if (((((*(buf)).fd) < ((0 as i32)))) || ((!(((*(buf)).size) != 0)))) {
                (*(buf)).fd = (0 as i32);
                (*(buf)).size = (0 as u32);
                continue '__kf_loop_1;
            }
            iova = msm_cvp_map_frame_buf(inst, buf, frame, core::ptr::read_unaligned(((&raw mut (*(cmd_hdr)).packet_type)) as *const u32), ((i) as u32));
            if (!((iova) != 0)) {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: buf %d register failed.\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_map_frame\0".as_ptr()) as *const u8), i) };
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
_printk(((b"\x016[%d,%d] msm_cvp: %4s: smem_leak_count %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), (*(core)).smem_leak_count) };
                            }
                        }
                    }
                }
                mutex_lock((((&raw mut (*(core)).lock)) as *mut mutex));
                {
                    instance = { {
}
((((((((*((((&raw mut (*(core)).instances)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_cvp_inst) };
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut msm_cvp_inst = { {
}
(((((((((*(instance)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_cvp_inst) }; instance = __v; __v }; }
                        if !((!((list_is_head((((((&raw mut (*(instance)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(core)).instances)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                        msm_cvp_print_inst_bufs(instance, ((0 as i32)) != 0);
                    }
                }
                mutex_unlock((((&raw mut (*(core)).lock)) as *mut mutex));
                msm_cvp_unmap_frame_buf(inst, frame);
                return ((22 as i32)).wrapping_neg();
            }
            (*(buf)).fd = ((iova) as i32);
        }
    }
    mutex_lock((((&raw mut ((*(inst)).frames).lock)) as *mut mutex));
    list_add_tail((((&raw mut (*(frame)).list)) as *mut list_head), (((&raw mut ((*(inst)).frames).list)) as *mut list_head));
    mutex_unlock((((&raw mut ((*(inst)).frames).lock)) as *mut mutex));
    {
        if (((msm_cvp_debug) & ((64 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: %s: map frame %llu\n\0".as_ptr()) as *const u8), get_debug_level_str((64 as i32)), ((b"msm_cvp_map_frame\0".as_ptr()) as *const u8), ktid) };
                }
            }
        }
    }
    return (0 as i32);
}

// source line 2070
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cvp_session_deinit_buffers(mut inst: *mut msm_cvp_inst) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut cbuf: *mut cvp_internal_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_internal_buf);
    let mut dummy: *mut cvp_internal_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_internal_buf);
    let mut frame: *mut msm_cvp_frame = (((3735928559 as u32)) as *mut msm_cvp_frame);
    let mut dummy1: *mut msm_cvp_frame = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_frame);
    let mut smem: *mut msm_cvp_smem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_smem);
    let mut session: *mut cvp_hal_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hal_session);
    let mut buf: eva_kmd_buffer = core::mem::zeroed::<eva_kmd_buffer>();
    let mut ptr: *mut list_head = (((57005 as i32)) as *mut list_head);
    let mut next: *mut list_head = (((57005 as i32)) as *mut list_head);
    session = (((*(inst)).session) as *mut cvp_hal_session);
    mutex_lock((((&raw mut ((*(inst)).frames).lock)) as *mut mutex));
    {
        { { let __v: *mut msm_cvp_frame = { {
}
((((((((*((((&raw mut ((*(inst)).frames).list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_cvp_frame) }; frame = __v; __v }; { let __v: *mut msm_cvp_frame = { {
}
(((((((((*(frame)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_cvp_frame) }; dummy1 = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut msm_cvp_frame = dummy1; frame = __v; __v }; { let __v: *mut msm_cvp_frame = { {
}
(((((((((*(dummy1)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_cvp_frame) }; dummy1 = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(frame)).list)) as *mut list_head)) as *const list_head), (((((&raw mut ((*(inst)).frames).list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            list_del((((&raw mut (*(frame)).list)) as *mut list_head));
            msm_cvp_unmap_frame_buf(inst, frame);
        }
    }
    mutex_unlock((((&raw mut ((*(inst)).frames).lock)) as *mut mutex));
    mutex_lock((((&raw mut ((*(inst)).persistbufs).lock)) as *mut mutex));
    {
        { { let __v: *mut list_head = (*((((&raw mut ((*(inst)).persistbufs).list)) as *mut list_head))).next; ptr = __v; __v }; { let __v: *mut list_head = (*(ptr)).next; next = __v; __v } };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { { let __v: *mut list_head = next; ptr = __v; __v }; { let __v: *mut list_head = (*(ptr)).next; next = __v; __v } }; }
            if !((!((list_is_head(((ptr) as *const list_head), (((((&raw mut ((*(inst)).persistbufs).list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
            if (!(!(ptr).is_null())) {
                return ((22 as i32)).wrapping_neg();
            }
            cbuf = { {
}
(((((((ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cvp_internal_buf) };
            smem = (*(cbuf)).smem;
            if (!(!(smem).is_null())) {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s invalid persist smem\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_session_deinit_buffers\0".as_ptr()) as *const u8)) };
                            }
                        }
                    }
                }
                mutex_unlock((((&raw mut ((*(inst)).persistbufs).lock)) as *mut mutex));
                return ((22 as i32)).wrapping_neg();
            }
            if (((*(cbuf)).ownership) != ((0 as u32))) {
                {
                    if (((msm_cvp_debug) & ((64 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016msm_cvp: %4s: %s: sess_id %x : fd %d %pK size %d\0".as_ptr()) as *const u8), get_debug_level_str((64 as i32)), ((b"free user persistent\0".as_ptr()) as *mut u8), (*(inst)).sess_id, (*(cbuf)).fd, (*(smem)).dma_buf, (*(cbuf)).size) };
                            }
                        }
                    }
                }
                list_del((((&raw mut (*(cbuf)).list)) as *mut list_head));
                if (((*(smem)).bitmap_index) >= ((((64 as i32)) as u32))) {
                    if ((*(smem)).device_addr) != 0 {
                        msm_cvp_unmap_smem(inst, smem, ((b"unmap persist\0".as_ptr()) as *const u8));
                        msm_cvp_smem_put_dma_buf((((*((*(cbuf)).smem)).dma_buf) as *mut core::ffi::c_void));
                        (*(smem)).device_addr = (0 as u32);
                    }
                    cvp_kmem_cache_free((((&raw mut (*(cvp_driver)).smem_cache)) as *mut cvp_kmem_cache), ((smem) as *mut core::ffi::c_void));
                    (*(cbuf)).smem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_smem);
                    cvp_kmem_cache_free((((&raw mut (*(cvp_driver)).buf_cache)) as *mut cvp_kmem_cache), ((cbuf) as *mut core::ffi::c_void));
                } else {
                    (*(cbuf)).smem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_smem);
                    cvp_kmem_cache_free((((&raw mut (*(cvp_driver)).buf_cache)) as *mut cvp_kmem_cache), ((cbuf) as *mut core::ffi::c_void));
                }
            }
        }
    }
    mutex_unlock((((&raw mut ((*(inst)).persistbufs).lock)) as *mut mutex));
    mutex_lock((((&raw mut ((*(inst)).dma_cache).lock)) as *mut mutex));
    {
        i = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (((*(inst)).dma_cache).nr))) { break '__kf_loop_3; }
            smem = (*((((&raw mut ((*(inst)).dma_cache).entries)) as *mut *mut msm_cvp_smem)).wrapping_offset((i) as isize));
            if ((atomic_read((((((&raw mut (*(smem)).refcount)) as *mut atomic_t)) as *const atomic_t))) == ((0 as i32))) {
                print_smem((((64 as i32)) as u32), ((b"free\0".as_ptr()) as *const u8), inst, smem);
            } else {
                if (!(((((*(smem)).flags) & ((((256 as i32)) as u32)))) != 0)) {
                    print_smem((((2 as i32)) as u32), ((b"in use\0".as_ptr()) as *const u8), inst, smem);
                }
            }
            msm_cvp_unmap_smem(inst, smem, ((b"unmap cpu\0".as_ptr()) as *const u8));
            msm_cvp_smem_put_dma_buf((((*(smem)).dma_buf) as *mut core::ffi::c_void));
            cvp_kmem_cache_free((((&raw mut (*(cvp_driver)).smem_cache)) as *mut cvp_kmem_cache), ((smem) as *mut core::ffi::c_void));
            (*((((&raw mut ((*(inst)).dma_cache).entries)) as *mut *mut msm_cvp_smem)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_smem);
        }
    }
    mutex_unlock((((&raw mut ((*(inst)).dma_cache).lock)) as *mut mutex));
    cbuf = (((3735928559 as u32)) as *mut cvp_internal_buf);
    mutex_lock((((&raw mut ((*(inst)).cvpdspbufs).lock)) as *mut mutex));
    {
        { { let __v: *mut cvp_internal_buf = { {
}
((((((((*((((&raw mut ((*(inst)).cvpdspbufs).list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cvp_internal_buf) }; cbuf = __v; __v }; { let __v: *mut cvp_internal_buf = { {
}
(((((((((*(cbuf)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cvp_internal_buf) }; dummy = __v; __v } };
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { { let __v: *mut cvp_internal_buf = dummy; cbuf = __v; __v }; { let __v: *mut cvp_internal_buf = { {
}
(((((((((*(dummy)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cvp_internal_buf) }; dummy = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(cbuf)).list)) as *mut list_head)) as *const list_head), (((((&raw mut ((*(inst)).cvpdspbufs).list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_4; }
            print_internal_buffer((((64 as i32)) as u32), ((b"remove dspbufs\0".as_ptr()) as *const u8), inst, cbuf);
            if (((*(cbuf)).ownership) == ((((1 as i32)) as u32))) {
                msm_cvp_unmap_smem(inst, (*(cbuf)).smem, ((b"unmap dsp\0".as_ptr()) as *const u8));
                msm_cvp_smem_put_dma_buf((((*((*(cbuf)).smem)).dma_buf) as *mut core::ffi::c_void));
            } else {
                if (((*(cbuf)).ownership) == ((((2 as i32)) as u32))) {
                    rc = cvp_dsp_fastrpc_unmap((*(inst)).dsp_handle, cbuf);
                    if (rc) != 0 {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: failed to unmap buf from DSP\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_session_deinit_buffers\0".as_ptr()) as *const u8)) };
                                }
                            }
                        }
                    }
                    rc = cvp_release_dsp_buffers(inst, cbuf);
                    if (rc) != 0 {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s Fail to free buffer 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_session_deinit_buffers\0".as_ptr()) as *const u8), rc) };
                                }
                            }
                        }
                    }
                }
            }
            list_del((((&raw mut (*(cbuf)).list)) as *mut list_head));
            cvp_kmem_cache_free((((&raw mut (*(cvp_driver)).buf_cache)) as *mut cvp_kmem_cache), ((cbuf) as *mut core::ffi::c_void));
        }
    }
    mutex_unlock((((&raw mut ((*(inst)).cvpdspbufs).lock)) as *mut mutex));
    mutex_lock((((&raw mut ((*(inst)).cvpwnccbufs).lock)) as *mut mutex));
    if (((*(inst)).cvpwnccbufs_num) != ((0 as u32))) {
        if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: cvpwnccbufs not empty, contains %d bufs\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ((b"msm_cvp_session_deinit_buffers\0".as_ptr()) as *const u8), (*(inst)).cvpwnccbufs_num) };
                }
            }
        }
    }
    {
        { { let __v: *mut cvp_internal_buf = { {
}
((((((((*((((&raw mut ((*(inst)).cvpwnccbufs).list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cvp_internal_buf) }; cbuf = __v; __v }; { let __v: *mut cvp_internal_buf = { {
}
(((((((((*(cbuf)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cvp_internal_buf) }; dummy = __v; __v } };
        let mut __kf_first_5: bool = true;
        '__kf_loop_5: loop {
            if __kf_first_5 { __kf_first_5 = false; } else { { { let __v: *mut cvp_internal_buf = dummy; cbuf = __v; __v }; { let __v: *mut cvp_internal_buf = { {
}
(((((((((*(dummy)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cvp_internal_buf) }; dummy = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(cbuf)).list)) as *mut list_head)) as *const list_head), (((((&raw mut ((*(inst)).cvpwnccbufs).list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_5; }
            print_internal_buffer((((64 as i32)) as u32), ((b"remove wnccbufs\0".as_ptr()) as *const u8), inst, cbuf);
            (buf).fd = (((*(cbuf)).fd) as u32);
            (*((((&raw mut (buf).reserved)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((*(cbuf)).ktid) as u32);
            mutex_unlock((((&raw mut ((*(inst)).cvpwnccbufs).lock)) as *mut mutex));
            msm_cvp_unmap_buf_wncc(inst, (((&raw mut (buf))) as *mut eva_kmd_buffer));
            mutex_lock((((&raw mut ((*(inst)).cvpwnccbufs).lock)) as *mut mutex));
        }
    }
    mutex_unlock((((&raw mut ((*(inst)).cvpwnccbufs).lock)) as *mut mutex));
    return rc;
}

// source line 2192
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cvp_populate_dsp_buf_info(mut buf: *mut cvp_internal_buf, mut session: *mut cvp_hal_session, mut session_id: u32, mut core: *mut msm_cvp_core) {
    let mut dev_ops: *mut cvp_hfi_ops = (*(core)).dev_ops;
    let mut cvp_device: *mut iris_hfi_device = (((*(dev_ops)).hfi_device_data) as *mut iris_hfi_device);
    let mut dsp_debugQ_info: cvp_iface_q_info = (*((((&raw mut (*(cvp_device)).dsp_iface_queues)) as *mut cvp_iface_q_info)).wrapping_offset(((2 as i32)) as isize));
    let mut trace_buf: *mut cvp_dsp_trace_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_dsp_trace_buf);
    let mut dsp_debug_trace: *mut cvp_dsp_trace = ((((dsp_debugQ_info).q_array).align_virtual_addr) as *mut cvp_dsp_trace);
    if (!(!(dsp_debug_trace).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: dsp trace is NULL\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                    }
                }
            }
        }
        return;
    }
    {
        let mut idx: i32 = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
            if !(((idx) < ((16 as i32)))) { break '__kf_loop_1; }
            if ((((*((((&raw mut (*(dsp_debug_trace)).sessions)) as *mut cvp_dsp_trace_session)).wrapping_offset((idx) as isize))).session_id) == (session_id)) {
                let mut buf_cnt: u32 = ((*((((&raw mut (*(dsp_debug_trace)).sessions)) as *mut cvp_dsp_trace_session)).wrapping_offset((idx) as isize))).buf_cnt;
                if ((buf_cnt) < ((((256 as i32)) as u32))) {
                    {
                        let mut buf_idx: i32 = (0 as i32);
                        let mut __kf_first_2: bool = true;
                        '__kf_loop_2: loop {
                            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = buf_idx; let __nv = (__old).wrapping_add(1); buf_idx = __nv; __old }; }
                            if !(((((buf_idx) as u32)) < (buf_cnt))) { break '__kf_loop_2; }
                            trace_buf = (((((((&raw mut ((*((((&raw mut (*(dsp_debug_trace)).sessions)) as *mut cvp_dsp_trace_session)).wrapping_offset((idx) as isize))).buf)) as *mut cvp_dsp_trace_buf)).wrapping_offset((buf_idx) as isize))) as *mut cvp_dsp_trace_buf);
                            if (((*((*(buf)).smem)).device_addr) == ((*(trace_buf)).iova)) {
                                (*((*(buf)).smem)).buf_idx = (*(trace_buf)).buf_idx;
                                (*((*(buf)).smem)).pkt_type = (*(trace_buf)).pkt_type;
                                (*((*(buf)).smem)).fd = (*(trace_buf)).fd;
                                return;
                            }
                        }
                    }
                }
            }
        }
    }
}

// source line 2230
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cvp_print_inst_bufs(mut inst: *mut msm_cvp_inst, mut log: bool) {
    let mut buf: *mut cvp_internal_buf = (((3735928559 as u32)) as *mut cvp_internal_buf);
    let mut frame: *mut msm_cvp_frame = (((3735928559 as u32)) as *mut msm_cvp_frame);
    let mut core: *mut msm_cvp_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_core);
    let mut snap: *mut inst_snapshot = (core::ptr::null_mut::<core::ffi::c_void>() as *mut inst_snapshot);
    let mut i: i32 = (0 as i32);
    let mut c: i32 = (0 as i32);
    let mut session: *mut cvp_hal_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hal_session);
    let mut session_id: u32 = 0 as u32;
    session = (((*(inst)).session) as *mut cvp_hal_session);
    session_id = (*(inst)).sess_id;
    core = (*(cvp_driver)).cvp_core;
    if (((((log) as i32)) != 0) && (((((*(core)).log).snapshot_index) < ((((16 as i32)) as u32))))) {
        snap = (((((((&raw mut ((*(core)).log).snapshot)) as *mut inst_snapshot)).wrapping_offset((((*(core)).log).snapshot_index) as isize))) as *mut inst_snapshot);
        (*(snap)).session = (*(inst)).session;
        { let __lp = ((&raw mut ((*(core)).log).snapshot_index)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    if (!(!(inst).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s - invalid param %pK\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_print_inst_bufs\0".as_ptr()) as *const u8), inst) };
                    }
                }
            }
        }
        return;
    }
    {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: ---Buffer details for inst: %pK %s of type: %d---\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), inst, (((&raw mut (*(inst)).proc_name)) as *mut u8), (*(inst)).session_type) };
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
_printk(((b"\x016[%d,%d] msm_cvp: %4s: dma_cache entries %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((*(inst)).dma_cache).nr) };
                }
            }
        }
    }
    mutex_lock((((&raw mut ((*(inst)).dma_cache).lock)) as *mut mutex));
    if ((((*(inst)).dma_cache).nr) <= ((((64 as i32)) as u32))) {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (((*(inst)).dma_cache).nr))) { break '__kf_loop_1; }
                _log_smem(snap, inst, (*((((&raw mut ((*(inst)).dma_cache).entries)) as *mut *mut msm_cvp_smem)).wrapping_offset((i) as isize)), log);
            }
        }
    }
    mutex_unlock((((&raw mut ((*(inst)).dma_cache).lock)) as *mut mutex));
    i = (0 as i32);
    {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: frame buffer list\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                }
            }
        }
    }
    mutex_lock((((&raw mut ((*(inst)).frames).lock)) as *mut mutex));
    {
        frame = { {
}
((((((((*((((&raw mut ((*(inst)).frames).list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_cvp_frame) };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut msm_cvp_frame = { {
}
(((((((((*(frame)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_cvp_frame) }; frame = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(frame)).list)) as *mut list_head)) as *const list_head), (((((&raw mut ((*(inst)).frames).list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
            { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
            if ((i) <= ((4 as i32))) {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: frame no %d tid %llx bufs\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), i, (*(frame)).ktid) };
                            }
                        }
                    }
                }
                {
                    c = (0 as i32);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = c; let __nv = (__old).wrapping_add(1); c = __nv; __old }; }
                        if !(((((c) as u32)) < ((*(frame)).nr))) { break '__kf_loop_3; }
                        _log_smem(snap, inst, ((*((((&raw mut (*(frame)).bufs)) as *mut cvp_internal_buf)).wrapping_offset((c) as isize))).smem, log);
                    }
                }
            }
        }
    }
    if ((i) > ((4 as i32))) {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Skipped %d frames' buffers\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((i).wrapping_sub((4 as i32)))) };
                }
            }
        }
    }
    mutex_unlock((((&raw mut ((*(inst)).frames).lock)) as *mut mutex));
    mutex_lock((((&raw mut ((*(inst)).cvpdspbufs).lock)) as *mut mutex));
    {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: dsp buffer list:\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                }
            }
        }
    }
    {
        buf = { {
}
((((((((*((((&raw mut ((*(inst)).cvpdspbufs).list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cvp_internal_buf) };
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __v: *mut cvp_internal_buf = { {
}
(((((((((*(buf)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cvp_internal_buf) }; buf = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(buf)).list)) as *mut list_head)) as *const list_head), (((((&raw mut ((*(inst)).cvpdspbufs).list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_4; }
            msm_cvp_populate_dsp_buf_info(buf, session, session_id, core);
            _log_buf(snap, (((8 as i32)) as u32), inst, buf, log);
        }
    }
    mutex_unlock((((&raw mut ((*(inst)).cvpdspbufs).lock)) as *mut mutex));
    mutex_lock((((&raw mut ((*(inst)).cvpwnccbufs).lock)) as *mut mutex));
    {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: wncc buffer list:\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                }
            }
        }
    }
    {
        buf = { {
}
((((((((*((((&raw mut ((*(inst)).cvpwnccbufs).list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cvp_internal_buf) };
        let mut __kf_first_5: bool = true;
        '__kf_loop_5: loop {
            if __kf_first_5 { __kf_first_5 = false; } else { { let __v: *mut cvp_internal_buf = { {
}
(((((((((*(buf)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cvp_internal_buf) }; buf = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(buf)).list)) as *mut list_head)) as *const list_head), (((((&raw mut ((*(inst)).cvpwnccbufs).list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_5; }
            print_cvp_buffer((((1 as i32)) as u32), ((b"bufdump\0".as_ptr()) as *const u8), inst, buf);
        }
    }
    mutex_unlock((((&raw mut ((*(inst)).cvpwnccbufs).lock)) as *mut mutex));
    mutex_lock((((&raw mut ((*(inst)).persistbufs).lock)) as *mut mutex));
    {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: persist buffer list:\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                }
            }
        }
    }
    {
        buf = { {
}
((((((((*((((&raw mut ((*(inst)).persistbufs).list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cvp_internal_buf) };
        let mut __kf_first_6: bool = true;
        '__kf_loop_6: loop {
            if __kf_first_6 { __kf_first_6 = false; } else { { let __v: *mut cvp_internal_buf = { {
}
(((((((((*(buf)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cvp_internal_buf) }; buf = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(buf)).list)) as *mut list_head)) as *const list_head), (((((&raw mut ((*(inst)).persistbufs).list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_6; }
            _log_buf(snap, (((256 as i32)) as u32), inst, buf, log);
        }
    }
    mutex_unlock((((&raw mut ((*(inst)).persistbufs).lock)) as *mut mutex));
    {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: last frame ktid %llx\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((*(inst)).last_frame).ktid) };
                }
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_7: bool = true;
        '__kf_loop_7: loop {
            if __kf_first_7 { __kf_first_7 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (((*(inst)).last_frame).nr))) { break '__kf_loop_7; }
            _log_smem(snap, inst, (((((((&raw mut ((*(inst)).last_frame).smem)) as *mut msm_cvp_smem)).wrapping_offset((i) as isize))) as *mut msm_cvp_smem), log);
        }
    }
    {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: unmapped wncc bufs\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                }
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_8: bool = true;
        '__kf_loop_8: loop {
            if __kf_first_8 { __kf_first_8 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (((*(inst)).unused_wncc_bufs).nr))) { break '__kf_loop_8; }
            _log_smem(snap, inst, (((((((&raw mut ((*(inst)).unused_wncc_bufs).smem)) as *mut msm_cvp_smem)).wrapping_offset((i) as isize))) as *mut msm_cvp_smem), log);
        }
    }
    {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: unmapped dsp bufs\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                }
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_9: bool = true;
        '__kf_loop_9: loop {
            if __kf_first_9 { __kf_first_9 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (((*(inst)).unused_dsp_bufs).nr))) { break '__kf_loop_9; }
            _log_smem(snap, inst, (((((((&raw mut ((*(inst)).unused_dsp_bufs).smem)) as *mut msm_cvp_smem)).wrapping_offset((i) as isize))) as *mut msm_cvp_smem), log);
        }
    }
}

// source line 2322
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cvp_allocate_arp_bufs(mut inst: *mut msm_cvp_inst, mut buffer_size: u32) -> *mut cvp_internal_buf {
    let mut buf: *mut cvp_internal_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_internal_buf);
    let mut buf_list: *mut msm_cvp_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_list);
    let mut smem_flags: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    '__lbl_fail_kzalloc: {
        '__lbl_err_no_smem: {
            '__lbl_err_no_mem: {
                smem_flags = (((1 as i32)) as u32);
                rc = (0 as i32);
                if (!(!(inst).is_null())) {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s Invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_allocate_arp_bufs\0".as_ptr()) as *const u8)) };
                                }
                            }
                        }
                    }
                    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_internal_buf);
                }
                buf_list = (((&raw mut (*(inst)).persistbufs)) as *mut msm_cvp_list);
                if (!((buffer_size) != 0)) {
                    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_internal_buf);
                }
                buf = ((cvp_kmem_cache_zalloc((((&raw mut (*(cvp_driver)).buf_cache)) as *mut cvp_kmem_cache), (3264 as u32))) as *mut cvp_internal_buf);
                if (!(!(buf).is_null())) {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s Out of memory\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_allocate_arp_bufs\0".as_ptr()) as *const u8)) };
                                }
                            }
                        }
                    }
                    break '__lbl_fail_kzalloc;
                }
                (*(buf)).smem = ((cvp_kmem_cache_zalloc((((&raw mut (*(cvp_driver)).smem_cache)) as *mut cvp_kmem_cache), (3264 as u32))) as *mut msm_cvp_smem);
                if (!(!((*(buf)).smem).is_null())) {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s Out of memory\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_allocate_arp_bufs\0".as_ptr()) as *const u8)) };
                                }
                            }
                        }
                    }
                    break '__lbl_err_no_smem;
                }
                (*((*(buf)).smem)).flags = smem_flags;
                rc = msm_cvp_smem_alloc(((buffer_size) as u64), (((1 as i32)) as u32), (0 as i32), (((((&raw mut (*((*(inst)).core)).resources)) as *mut msm_cvp_platform_resources)) as *mut core::ffi::c_void), (*(buf)).smem);
                if (rc) != 0 {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to allocate ARP memory\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                                }
                            }
                        }
                    }
                    break '__lbl_err_no_mem;
                }
                (*((*(buf)).smem)).pkt_type = { let __lp = ((&raw mut (*((*(buf)).smem)).buf_idx)) as *mut u32; let __v: u32 = (0 as u32); *__lp = __v; __v };
                atomic_inc((((&raw mut (*((*(buf)).smem)).refcount)) as *mut atomic_t));
                (*(buf)).size = (*((*(buf)).smem)).size;
                (*(buf)).r#type = (((5 as i32)) as u32);
                (*(buf)).ownership = (0 as u32);
                mutex_lock((((&raw mut (*(buf_list)).lock)) as *mut mutex));
                list_add_tail((((&raw mut (*(buf)).list)) as *mut list_head), (((&raw mut (*(buf_list)).list)) as *mut list_head));
                mutex_unlock((((&raw mut (*(buf_list)).lock)) as *mut mutex));
                return buf;
            } // label: err_no_mem
            cvp_kmem_cache_free((((&raw mut (*(cvp_driver)).smem_cache)) as *mut cvp_kmem_cache), (((*(buf)).smem) as *mut core::ffi::c_void));
        } // label: err_no_smem
        cvp_kmem_cache_free((((&raw mut (*(cvp_driver)).buf_cache)) as *mut cvp_kmem_cache), ((buf) as *mut core::ffi::c_void));
    } // label: fail_kzalloc
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_internal_buf);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_internal_buf)
}

// source line 2387
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cvp_release_arp_buffers(mut inst: *mut msm_cvp_inst) -> i32 {
    let mut smem: *mut msm_cvp_smem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_smem);
    let mut ptr: *mut list_head = (((57005 as i32)) as *mut list_head);
    let mut next: *mut list_head = (((57005 as i32)) as *mut list_head);
    let mut buf: *mut cvp_internal_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_internal_buf);
    let mut rc: i32 = (0 as i32);
    let mut core: *mut msm_cvp_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_core);
    let mut ops_tbl: *mut cvp_hfi_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_ops);
    if (!(!(inst).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Invalid instance pointer = %pK\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), inst) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    core = (*(inst)).core;
    if (!(!(core).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Invalid core pointer = %pK\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), core) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    ops_tbl = (*(core)).dev_ops;
    if (!(!(ops_tbl).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Invalid device pointer = %pK\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ops_tbl) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        if (((msm_cvp_debug) & ((64 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: release persist buffer!\n\0".as_ptr()) as *const u8), get_debug_level_str((64 as i32))) };
                }
            }
        }
    }
    mutex_lock((((&raw mut ((*(inst)).persistbufs).lock)) as *mut mutex));
    if (((((*(inst)).state) > ((((3 as i32)) as u32)))) && ((((*(inst)).state) <= ((((7 as i32)) as u32))))) {
        rc = (if ((!(ops_tbl).is_null()) && (((*(ops_tbl)).session_release_buffers).is_some())) { (((*(ops_tbl)).session_release_buffers).unwrap_unchecked())((*(inst)).session) } else { (0 as i32) });
        if (!((rc) != 0)) {
            mutex_unlock((((&raw mut ((*(inst)).persistbufs).lock)) as *mut mutex));
            rc = wait_for_sess_signal_receipt(inst, (((23 as i32)) as u32));
            if (rc) != 0 {
                if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: wait release_arp signal failed, rc %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ((b"cvp_release_arp_buffers\0".as_ptr()) as *const u8), rc) };
                        }
                    }
                }
            }
            mutex_lock((((&raw mut ((*(inst)).persistbufs).lock)) as *mut mutex));
        } else {
            {
                if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cvp_release_arp_buffers\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x016msm_cvp: %4s: Fail to send Rel prst buf\n\0".as_ptr()) as *const u8), get_debug_level_str((2 as i32))) };
}
 };
                    }
                }
            }
        }
    }
    {
        { { let __v: *mut list_head = (*((((&raw mut ((*(inst)).persistbufs).list)) as *mut list_head))).next; ptr = __v; __v }; { let __v: *mut list_head = (*(ptr)).next; next = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut list_head = next; ptr = __v; __v }; { let __v: *mut list_head = (*(ptr)).next; next = __v; __v } }; }
            if !((!((list_is_head(((ptr) as *const list_head), (((((&raw mut ((*(inst)).persistbufs).list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (!(!(ptr).is_null())) {
                return ((22 as i32)).wrapping_neg();
            }
            buf = { {
}
(((((((ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cvp_internal_buf) };
            smem = (*(buf)).smem;
            if (!(!(smem).is_null())) {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s invalid smem\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_release_arp_buffers\0".as_ptr()) as *const u8)) };
                            }
                        }
                    }
                }
                mutex_unlock((((&raw mut ((*(inst)).persistbufs).lock)) as *mut mutex));
                return ((22 as i32)).wrapping_neg();
            }
            if (((*(buf)).ownership) == ((0 as u32))) {
                {
                    if (((msm_cvp_debug) & ((64 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016msm_cvp: %4s: %s: %x : fd %d %pK size %d\0".as_ptr()) as *const u8), get_debug_level_str((64 as i32)), ((b"free arp\0".as_ptr()) as *mut u8), (*(inst)).sess_id, (*(buf)).fd, (*(smem)).dma_buf, (*(buf)).size) };
                            }
                        }
                    }
                }
                list_del((((&raw mut (*(buf)).list)) as *mut list_head));
                atomic_dec((((&raw mut (*(smem)).refcount)) as *mut atomic_t));
                msm_cvp_smem_free(smem);
                cvp_kmem_cache_free((((&raw mut (*(cvp_driver)).smem_cache)) as *mut cvp_kmem_cache), ((smem) as *mut core::ffi::c_void));
                (*(buf)).smem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_smem);
                cvp_kmem_cache_free((((&raw mut (*(cvp_driver)).buf_cache)) as *mut cvp_kmem_cache), ((buf) as *mut core::ffi::c_void));
            }
        }
    }
    mutex_unlock((((&raw mut ((*(inst)).persistbufs).lock)) as *mut mutex));
    return rc;
}

// source line 2462
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cvp_allocate_dsp_bufs(mut inst: *mut msm_cvp_inst, mut buf: *mut cvp_internal_buf, mut buffer_size: u32, mut secure_type: u32) -> i32 {
    let mut smem_flags: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    '__lbl_fail_kzalloc_smem_cache: {
        '__lbl_err_no_mem: {
            smem_flags = (((1 as i32)) as u32);
            rc = (0 as i32);
            if (!(!(inst).is_null())) {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s Invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_allocate_dsp_bufs\0".as_ptr()) as *const u8)) };
                            }
                        }
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
            if (!(!(buf).is_null())) {
                return ((22 as i32)).wrapping_neg();
            }
            if (!((buffer_size) != 0)) {
                return ((22 as i32)).wrapping_neg();
            }
            match ((secure_type) as i128) {
                0 => '__kf_sw_1: {
                    break '__kf_sw_1;
                },
                1 => '__kf_sw_1: {
                    { let __old = smem_flags; let __nv = (__old | ((((36 as i32)) as u32))); smem_flags = __nv; __nv };
                    break '__kf_sw_1;
                },
                2 => '__kf_sw_1: {
                    { let __old = smem_flags; let __nv = (__old | ((((20 as i32)) as u32))); smem_flags = __nv; __nv };
                    break '__kf_sw_1;
                },
                _ => '__kf_sw_1: {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s Invalid secure_type %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_allocate_dsp_bufs\0".as_ptr()) as *const u8), secure_type) };
                                }
                            }
                        }
                    }
                    return ((22 as i32)).wrapping_neg();
                },
            }
            {
                if (((msm_cvp_debug) & ((64 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016msm_cvp: %4s: %s smem_flags 0x%x\n\0".as_ptr()) as *const u8), get_debug_level_str((64 as i32)), ((b"cvp_allocate_dsp_bufs\0".as_ptr()) as *const u8), smem_flags) };
                        }
                    }
                }
            }
            (*(buf)).smem = ((cvp_kmem_cache_zalloc((((&raw mut (*(cvp_driver)).smem_cache)) as *mut cvp_kmem_cache), (3264 as u32))) as *mut msm_cvp_smem);
            if (!(!((*(buf)).smem).is_null())) {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s Out of memory\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_allocate_dsp_bufs\0".as_ptr()) as *const u8)) };
                            }
                        }
                    }
                }
                break '__lbl_fail_kzalloc_smem_cache;
            }
            (*((*(buf)).smem)).flags = smem_flags;
            rc = msm_cvp_smem_alloc(((buffer_size) as u64), (((1 as i32)) as u32), (0 as i32), (((((&raw mut (*((*(inst)).core)).resources)) as *mut msm_cvp_platform_resources)) as *mut core::ffi::c_void), (*(buf)).smem);
            if (rc) != 0 {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to allocate DSP buf\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                            }
                        }
                    }
                }
                break '__lbl_err_no_mem;
            }
            (*((*(buf)).smem)).pkt_type = { let __lp = ((&raw mut (*((*(buf)).smem)).buf_idx)) as *mut u32; let __v: u32 = (0 as u32); *__lp = __v; __v };
            atomic_inc((((&raw mut (*((*(buf)).smem)).refcount)) as *mut atomic_t));
            {
                if (((msm_cvp_debug) & ((64 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016msm_cvp: %4s: %s dma_buf %pK\n\0".as_ptr()) as *const u8), get_debug_level_str((64 as i32)), ((b"cvp_allocate_dsp_bufs\0".as_ptr()) as *const u8), (*((*(buf)).smem)).dma_buf) };
                        }
                    }
                }
            }
            (*(buf)).size = (*((*(buf)).smem)).size;
            (*(buf)).r#type = (((5 as i32)) as u32);
            (*(buf)).ownership = (((2 as i32)) as u32);
            return rc;
        } // label: err_no_mem
        cvp_kmem_cache_free((((&raw mut (*(cvp_driver)).smem_cache)) as *mut cvp_kmem_cache), (((*(buf)).smem) as *mut core::ffi::c_void));
    } // label: fail_kzalloc_smem_cache
    return rc;
    0 as i32
}

// source line 2527
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cvp_release_dsp_buffers(mut inst: *mut msm_cvp_inst, mut buf: *mut cvp_internal_buf) -> i32 {
    let mut smem: *mut msm_cvp_smem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_smem);
    let mut rc: i32 = (0 as i32);
    if (!(!(inst).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Invalid instance pointer = %pK\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), inst) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!(buf).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Invalid buffer pointer = %pK\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), inst) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    smem = (*(buf)).smem;
    if (!(!(smem).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s invalid smem\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_release_dsp_buffers\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(buf)).ownership) == ((((2 as i32)) as u32))) {
        {
            if (((msm_cvp_debug) & ((64 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: %s: %x : fd %x %s size %d\0".as_ptr()) as *const u8), get_debug_level_str((64 as i32)), ((b"cvp_release_dsp_buffers\0".as_ptr()) as *const u8), (*(inst)).sess_id, (*(buf)).fd, (*((*(smem)).dma_buf)).name, (*(buf)).size) };
                    }
                }
            }
        }
        if atomic_dec_and_test((((&raw mut (*(smem)).refcount)) as *mut atomic_t)) {
            msm_cvp_smem_free(smem);
            cvp_kmem_cache_free((((&raw mut (*(cvp_driver)).smem_cache)) as *mut cvp_kmem_cache), ((smem) as *mut core::ffi::c_void));
        }
    } else {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: wrong owner %d %x : fd %x %s size %d\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_release_dsp_buffers\0".as_ptr()) as *const u8), (*(buf)).ownership, (*(inst)).sess_id, (*(buf)).fd, (*((*(smem)).dma_buf)).name, (*(buf)).size) };
                    }
                }
            }
        }
    }
    return rc;
}

// source line 2568
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cvp_register_buffer(mut inst: *mut msm_cvp_inst, mut buf: *mut eva_kmd_buffer) -> i32 {
    let mut ops_tbl: *mut cvp_hfi_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_ops);
    let mut session: *mut cvp_hal_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hal_session);
    let mut s: *mut msm_cvp_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
    let mut rc: i32 = 0 as i32;
    '__lbl_exit: {
        rc = (0 as i32);
        if (((((!(!(inst).is_null()))) || ((!(!((*(inst)).core).is_null()))))) || ((!(!(buf).is_null())))) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: invalid params\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_register_buffer\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        s = cvp_get_inst_validate((*(inst)).core, ((inst) as *mut core::ffi::c_void));
        if (!(!(s).is_null())) {
            return ((104 as i32)).wrapping_neg();
        }
        session = (((*(inst)).session) as *mut cvp_hal_session);
        if (!(!(session).is_null())) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: invalid session\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_register_buffer\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        ops_tbl = (*((*(inst)).core)).dev_ops;
        print_client_buffer((((16384 as i32)) as u32), ((b"register\0".as_ptr()) as *const u8), inst, buf);
        if ((*(buf)).index) != 0 {
            rc = msm_cvp_map_buf_dsp(inst, buf);
        } else {
            rc = msm_cvp_map_buf_wncc(inst, buf);
        }
        {
            if (((msm_cvp_debug) & ((2048 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: %s: fd %d, iova 0x%x\n\0".as_ptr()) as *const u8), get_debug_level_str((2048 as i32)), ((b"msm_cvp_register_buffer\0".as_ptr()) as *const u8), (*(buf)).fd, (*((((&raw mut (*(buf)).reserved)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) };
                    }
                }
            }
        }
    } // label: exit
    cvp_put_inst(s);
    return rc;
    0 as i32
}

// source line 2605
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cvp_unregister_buffer(mut inst: *mut msm_cvp_inst, mut buf: *mut eva_kmd_buffer) -> i32 {
    let mut s: *mut msm_cvp_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
    let mut rc: i32 = (0 as i32);
    if (((((!(!(inst).is_null()))) || ((!(!((*(inst)).core).is_null()))))) || ((!(!(buf).is_null())))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: invalid params\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_unregister_buffer\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    s = cvp_get_inst_validate((*(inst)).core, ((inst) as *mut core::ffi::c_void));
    if (!(!(s).is_null())) {
        return ((104 as i32)).wrapping_neg();
    }
    print_client_buffer((((16384 as i32)) as u32), ((b"unregister\0".as_ptr()) as *const u8), inst, buf);
    if ((*(buf)).index) != 0 {
        rc = msm_cvp_unmap_buf_dsp(inst, buf);
    } else {
        rc = msm_cvp_unmap_buf_wncc(inst, buf);
    }
    cvp_put_inst(s);
    return rc;
}

// source line 2630
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cvp_dma_buf_vmap(mut dmabuf: *mut dma_buf, mut vmap: *mut cvp_dma_buf_vmap) -> i32 {
    let mut ret: i32 = (0 as i32);
    ret = dma_buf_vmap_unlocked(dmabuf, (((&raw mut (*(vmap)).map)) as *mut iosys_map));
    (*(vmap)).vaddr = ((*(vmap)).map).vaddr;
    return ret;
}

// source line 2649
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cvp_dma_buf_vunmap(mut dmabuf: *mut dma_buf, mut vmap: *mut cvp_dma_buf_vmap) {
    dma_buf_vunmap_unlocked(dmabuf, (((&raw mut (*(vmap)).map)) as *mut iosys_map));
}

