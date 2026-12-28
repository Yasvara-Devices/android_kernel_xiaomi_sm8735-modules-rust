// ===========================================================================
// LAYER 1: Module Core Logic — msm_audio_ion
// Source: qcom/opensource/audio-kernel/dsp/msm_audio_ion.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    pub static mut msm_audio_ion_fd_list: msm_audio_ion_fd_list_private = unsafe { { let mut __init: msm_audio_ion_fd_list_private = core::mem::zeroed();
__init } };
    pub static mut msm_audio_ion_fd_list_init: bool = ((0 as i32)) != 0;
    #[unsafe(no_mangle)]
    #[used(compiler)]
    pub static msm_audio_ion_dt_match: [of_device_id; 3] = unsafe { { let mut __init: [of_device_id; 3] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 109u8;
__init[0].compatible[6] = 115u8;
__init[0].compatible[7] = 109u8;
__init[0].compatible[8] = 45u8;
__init[0].compatible[9] = 97u8;
__init[0].compatible[10] = 117u8;
__init[0].compatible[11] = 100u8;
__init[0].compatible[12] = 105u8;
__init[0].compatible[13] = 111u8;
__init[0].compatible[14] = 45u8;
__init[0].compatible[15] = 105u8;
__init[0].compatible[16] = 111u8;
__init[0].compatible[17] = 110u8;
__init[1].compatible[0] = 113u8;
__init[1].compatible[1] = 99u8;
__init[1].compatible[2] = 111u8;
__init[1].compatible[3] = 109u8;
__init[1].compatible[4] = 44u8;
__init[1].compatible[5] = 109u8;
__init[1].compatible[6] = 115u8;
__init[1].compatible[7] = 109u8;
__init[1].compatible[8] = 45u8;
__init[1].compatible[9] = 97u8;
__init[1].compatible[10] = 117u8;
__init[1].compatible[11] = 100u8;
__init[1].compatible[12] = 105u8;
__init[1].compatible[13] = 111u8;
__init[1].compatible[14] = 45u8;
__init[1].compatible[15] = 105u8;
__init[1].compatible[16] = 111u8;
__init[1].compatible[17] = 110u8;
__init[1].compatible[18] = 45u8;
__init[1].compatible[19] = 99u8;
__init[1].compatible[20] = 109u8;
__init[1].compatible[21] = 97u8;
__init } };
    pub static msm_audio_ion_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(msm_audio_ion_open);
__init.release = Some(msm_audio_ion_release);
__init.unlocked_ioctl = Some(msm_audio_ion_ioctl);
__init } };
    pub static mut msm_audio_ion_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.driver.name = ((b"msm-audio-ion\0".as_ptr()) as *const u8);
__init.driver.owner = (((&raw mut (__this_module))) as *mut module);
__init.driver.of_match_table = (((&raw const (msm_audio_ion_dt_match))) as *const of_device_id);
__init.driver.suppress_bind_attrs = ((1 as i32)) != 0;
__init.probe = Some(msm_audio_ion_probe);
__init.remove = Some(msm_audio_ion_remove);
__init } };
}
use __globals::msm_audio_ion_fd_list;
use __globals::msm_audio_ion_fd_list_init;
use __globals::msm_audio_ion_dt_match;
use __globals::msm_audio_ion_fops;
use __globals::msm_audio_ion_driver;

core::arch::global_asm!(".globl __mod_device_table__kmod_audpkt_ion_dlkm__of__msm_audio_ion_dt_match\n.set __mod_device_table__kmod_audpkt_ion_dlkm__of__msm_audio_ion_dt_match, msm_audio_ion_dt_match\n.type __mod_device_table__kmod_audpkt_ion_dlkm__of__msm_audio_ion_dt_match, %object\n.size __mod_device_table__kmod_audpkt_ion_dlkm__of__msm_audio_ion_dt_match, 600");
core::arch::global_asm!(".globl init_module\n.set init_module, msm_audio_ion_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, msm_audio_ion_exit");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_audio_get_phy_addr: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_audio_get_phy_addr ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_audio_ion_crash_handler: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_audio_ion_crash_handler ; .previous");

// source line 94
unsafe extern "C" fn msm_audio_ion_add_allocation(mut msm_audio_ion_data: *mut msm_audio_ion_private, mut alloc_data: *mut msm_audio_alloc_data) {
    mutex_lock((((&raw mut (*(msm_audio_ion_data)).list_mutex)) as *mut mutex));
    list_add_tail((((&raw mut (*(alloc_data)).list)) as *mut list_head), (((&raw mut (*(msm_audio_ion_data)).alloc_list)) as *mut list_head));
    mutex_unlock((((&raw mut (*(msm_audio_ion_data)).list_mutex)) as *mut mutex));
}

// source line 110
unsafe extern "C" fn msm_audio_ion_map_kernel(mut dma_buf: *mut dma_buf, mut ion_data: *mut msm_audio_ion_private, mut iosys_vmap: *mut iosys_map) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut alloc_data: *mut msm_audio_alloc_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_audio_alloc_data);
    '__lbl_exit: {
        rc = (0 as i32);
        alloc_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_audio_alloc_data);
        rc = dma_buf_begin_cpu_access(dma_buf, (0 as u32));
        if (rc) != 0 {
            { {
}
_printk(((b"\x013%s: kmap dma_buf_begin_cpu_access fail\n\0".as_ptr()) as *const u8), ((b"msm_audio_ion_map_kernel\0".as_ptr()) as *const u8)) };
            break '__lbl_exit;
        }
        rc = dma_buf_vmap_unlocked(dma_buf, iosys_vmap);
        if (rc) != 0 {
            { {
}
_printk(((b"\x013%s: kernel mapping of dma_buf failed\n\0".as_ptr()) as *const u8), ((b"msm_audio_ion_map_kernel\0".as_ptr()) as *const u8)) };
            dma_buf_end_cpu_access(dma_buf, (0 as u32));
            break '__lbl_exit;
        }
        mutex_lock((((&raw mut (*(ion_data)).list_mutex)) as *mut mutex));
        {
            alloc_data = { {
}
((((((((*((((&raw mut (*(ion_data)).alloc_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_audio_alloc_data) };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut msm_audio_alloc_data = { {
}
(((((((((*(alloc_data)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_audio_alloc_data) }; alloc_data = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(alloc_data)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(ion_data)).alloc_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                if (((*(alloc_data)).dma_buf) == (dma_buf)) {
                    (*(alloc_data)).vmap = iosys_vmap;
                    break '__kf_loop_1;
                }
            }
        }
        mutex_unlock((((&raw mut (*(ion_data)).list_mutex)) as *mut mutex));
    } // label: exit
    return rc;
    0 as i32
}

// source line 153
unsafe extern "C" fn msm_audio_dma_buf_map(mut dma_buf: *mut dma_buf, mut addr: *mut u64, mut len: *mut u64, mut is_iova: bool, mut ion_data: *mut msm_audio_ion_private) -> i32 {
    let mut alloc_data: *mut msm_audio_alloc_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_audio_alloc_data);
    let mut rc: i32 = 0 as i32;
    let mut iosys_vmap: *mut iosys_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iosys_map);
    let mut cb_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_free_alloc_data: {
        '__lbl_detach_dma_buf: {
            alloc_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_audio_alloc_data);
            rc = (0 as i32);
            iosys_vmap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iosys_map);
            cb_dev = (*(ion_data)).cb_dev;
            iosys_vmap = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((16u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((16u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut iosys_map);
            if (!(!(iosys_vmap).is_null())) {
                return ((12 as i32)).wrapping_neg();
            }
            alloc_data = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((56u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((56u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut msm_audio_alloc_data);
            if (!(!(alloc_data).is_null())) {
                kfree(((iosys_vmap) as *const core::ffi::c_void));
                return ((12 as i32)).wrapping_neg();
            }
            (*(alloc_data)).dma_buf = dma_buf;
            (*(alloc_data)).len = (*(dma_buf)).size;
            (*(len)) = (*(dma_buf)).size;
            (*(alloc_data)).attach = dma_buf_attach((*(alloc_data)).dma_buf, cb_dev);
            if __kforge_is_err((((*(alloc_data)).attach) as *const core::ffi::c_void)) {
                rc = ((__kforge_ptr_err((((*(alloc_data)).attach) as *const core::ffi::c_void))) as i32);
                { {
}
_dev_err(((cb_dev) as *const device), ((b"%s: Fail to attach dma_buf to CB, rc = %d\n\0".as_ptr()) as *const u8), ((b"msm_audio_dma_buf_map\0".as_ptr()) as *const u8), rc);
 };
                break '__lbl_free_alloc_data;
            }
            (*(alloc_data)).table = dma_buf_map_attachment_unlocked((*(alloc_data)).attach, (0 as u32));
            if __kforge_is_err((((*(alloc_data)).table) as *const core::ffi::c_void)) {
                rc = ((__kforge_ptr_err((((*(alloc_data)).table) as *const core::ffi::c_void))) as i32);
                { {
}
_dev_err(((cb_dev) as *const device), ((b"%s: Fail to map attachment, rc = %d[TF-NOSOUND][ION]\n\0".as_ptr()) as *const u8), ((b"msm_audio_dma_buf_map\0".as_ptr()) as *const u8), rc);
 };
                break '__lbl_detach_dma_buf;
            }
            if (!(is_iova)) {
                (*(addr)) = sg_phys((*((*(alloc_data)).table)).sgl);
                rc = msm_audio_ion_map_kernel(((((dma_buf) as *mut core::ffi::c_void)) as *mut dma_buf), ion_data, iosys_vmap);
                if (rc) != 0 {
                    { {
}
_printk(((b"\x013%s: ION memory mapping for AUDIO failed, err:%d\n\0".as_ptr()) as *const u8), ((b"msm_audio_dma_buf_map\0".as_ptr()) as *const u8), rc) };
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_detach_dma_buf;
                }
                (*(alloc_data)).vmap = iosys_vmap;
            } else {
                (*(addr)) = (*((*((*(alloc_data)).table)).sgl)).dma_address;
                kfree(((iosys_vmap) as *const core::ffi::c_void));
            }
            msm_audio_ion_add_allocation(ion_data, alloc_data);
            return rc;
        } // label: detach_dma_buf
        dma_buf_detach((*(alloc_data)).dma_buf, (*(alloc_data)).attach);
    } // label: free_alloc_data
    kfree(((iosys_vmap) as *const core::ffi::c_void));
    kfree(((alloc_data) as *const core::ffi::c_void));
    alloc_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_audio_alloc_data);
    return rc;
    0 as i32
}

// source line 238
unsafe extern "C" fn msm_audio_dma_buf_unmap(mut dma_buf: *mut dma_buf, mut ion_data: *mut msm_audio_ion_private) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut alloc_data: *mut msm_audio_alloc_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_audio_alloc_data);
    let mut ptr: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut found: bool = ((0 as i32)) != 0;
    let mut cb_dev: *mut device = (*(ion_data)).cb_dev;
    {
        { { let __v: *mut list_head = (*((((&raw mut (*(ion_data)).alloc_list)) as *mut list_head))).next; ptr = __v; __v }; { let __v: *mut list_head = (*(ptr)).next; next = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut list_head = next; ptr = __v; __v }; { let __v: *mut list_head = (*(ptr)).next; next = __v; __v } }; }
            if !((!((list_is_head(((ptr) as *const list_head), (((((&raw mut (*(ion_data)).alloc_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            alloc_data = { {
}
(((((((ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_audio_alloc_data) };
            if (((*(alloc_data)).dma_buf) == (dma_buf)) {
                found = ((1 as i32)) != 0;
                dma_buf_unmap_attachment_unlocked((*(alloc_data)).attach, (*(alloc_data)).table, (0 as u32));
                dma_buf_detach((*(alloc_data)).dma_buf, (*(alloc_data)).attach);
                dma_buf_put((*(alloc_data)).dma_buf);
                list_del((((&raw mut (*(alloc_data)).list)) as *mut list_head));
                kfree((((*(alloc_data)).vmap) as *const core::ffi::c_void));
                kfree(((alloc_data) as *const core::ffi::c_void));
                alloc_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_audio_alloc_data);
                break '__kf_loop_1;
            }
        }
    }
    if (!(found)) {
        { {
}
_dev_err(((cb_dev) as *const device), ((b"%s: cannot find allocation, dma_buf %pK\0".as_ptr()) as *const u8), ((b"msm_audio_dma_buf_unmap\0".as_ptr()) as *const u8), dma_buf);
 };
        rc = ((22 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 290
unsafe extern "C" fn msm_audio_ion_get_phys(mut dma_buf: *mut dma_buf, mut addr: *mut u64, mut len: *mut u64, mut is_iova: bool, mut ion_data: *mut msm_audio_ion_private) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_err: {
        rc = (0 as i32);
        rc = msm_audio_dma_buf_map(dma_buf, addr, len, is_iova, ion_data);
        if (rc) != 0 {
            { {
}
_printk(((b"\x013%s: failed to map DMA buf, err = %d\n\0".as_ptr()) as *const u8), ((b"msm_audio_ion_get_phys\0".as_ptr()) as *const u8), rc) };
            break '__lbl_err;
        }
        if ((((((*(ion_data)).smmu_enabled) as i32)) != 0) && ((((is_iova) as i32)) != 0)) {
            { let __lp = (addr) as *mut u64; let __old = *__lp; let __nv = (__old | ((*(ion_data)).smmu_sid_bits)); *__lp = __nv; __nv };
        }
        (0 as i32);
    } // label: err
    return rc;
    0 as i32
}

// source line 312
unsafe extern "C" fn msm_audio_ion_unmap_kernel(mut dma_buf: *mut dma_buf, mut ion_data: *mut msm_audio_ion_private) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut iosys_vmap: *mut iosys_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iosys_map);
    let mut alloc_data: *mut msm_audio_alloc_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_audio_alloc_data);
    let mut cb_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    '__lbl_err: {
        rc = (0 as i32);
        iosys_vmap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iosys_map);
        alloc_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_audio_alloc_data);
        cb_dev = (*(ion_data)).cb_dev;
        {
            alloc_data = { {
}
((((((((*((((&raw mut (*(ion_data)).alloc_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_audio_alloc_data) };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut msm_audio_alloc_data = { {
}
(((((((((*(alloc_data)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_audio_alloc_data) }; alloc_data = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(alloc_data)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(ion_data)).alloc_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                if (((*(alloc_data)).dma_buf) == (dma_buf)) {
                    iosys_vmap = (*(alloc_data)).vmap;
                    break '__kf_loop_1;
                }
            }
        }
        if (!(!(iosys_vmap).is_null())) {
            { {
}
_dev_err(((cb_dev) as *const device), ((b"%s: cannot find allocation for dma_buf %pK\0".as_ptr()) as *const u8), ((b"msm_audio_ion_unmap_kernel\0".as_ptr()) as *const u8), dma_buf);
 };
            rc = ((2 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        dma_buf_vunmap_unlocked(dma_buf, iosys_vmap);
        rc = dma_buf_end_cpu_access(dma_buf, (0 as u32));
        if (rc) != 0 {
            { {
}
_dev_err(((cb_dev) as *const device), ((b"%s: kmap dma_buf_end_cpu_access fail\n\0".as_ptr()) as *const u8), ((b"msm_audio_ion_unmap_kernel\0".as_ptr()) as *const u8));
 };
            break '__lbl_err;
        }
    } // label: err
    return rc;
    0 as i32
}

// source line 357
unsafe extern "C" fn msm_audio_ion_buf_map(mut dma_buf: *mut dma_buf, mut paddr: *mut u64, mut plen: *mut u64, mut iosys_vmap: *mut iosys_map, mut ion_data: *mut msm_audio_ion_private) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut is_iova: bool = false;
    '__lbl_err: {
        rc = (0 as i32);
        is_iova = ((1 as i32)) != 0;
        if (((((!(!(dma_buf).is_null()))) || ((!(!(paddr).is_null()))))) || ((!(!(plen).is_null())))) {
            { {
}
_printk(((b"\x013%s: Invalid params\n\0".as_ptr()) as *const u8), ((b"msm_audio_ion_buf_map\0".as_ptr()) as *const u8)) };
            return ((22 as i32)).wrapping_neg();
        }
        rc = msm_audio_ion_get_phys(dma_buf, paddr, plen, is_iova, ion_data);
        if (rc) != 0 {
            { {
}
_printk(((b"\x013%s: ION Get Physical for AUDIO failed, rc = %d\n\0".as_ptr()) as *const u8), ((b"msm_audio_ion_buf_map\0".as_ptr()) as *const u8), rc) };
            dma_buf_put(dma_buf);
            break '__lbl_err;
        }
        rc = msm_audio_ion_map_kernel(dma_buf, ion_data, iosys_vmap);
        if (rc) != 0 {
            { {
}
_printk(((b"\x013%s: ION memory mapping for AUDIO failed, err:%d\n\0".as_ptr()) as *const u8), ((b"msm_audio_ion_buf_map\0".as_ptr()) as *const u8), rc) };
            rc = ((12 as i32)).wrapping_neg();
            mutex_lock((((&raw mut (*(ion_data)).list_mutex)) as *mut mutex));
            msm_audio_dma_buf_unmap(dma_buf, ion_data);
            mutex_unlock((((&raw mut (*(ion_data)).list_mutex)) as *mut mutex));
            break '__lbl_err;
        }
    } // label: err
    return rc;
    0 as i32
}

// source line 392
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_audio_fd_list_debug() {
    let mut msm_audio_fd_data: *mut msm_audio_fd_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_audio_fd_data);
    {
        msm_audio_fd_data = { {
}
((((((((*((((&raw mut (msm_audio_ion_fd_list).fd_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_audio_fd_data) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut msm_audio_fd_data = { {
}
(((((((((*(msm_audio_fd_data)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_audio_fd_data) }; msm_audio_fd_data = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(msm_audio_fd_data)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (msm_audio_ion_fd_list).fd_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            (0 as i32);
        }
    }
}

// source line 404
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_audio_update_fd_list(mut msm_audio_fd_data: *mut msm_audio_fd_data) {
    let mut msm_audio_fd_data1: *mut msm_audio_fd_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_audio_fd_data);
    mutex_lock((((&raw mut (msm_audio_ion_fd_list).list_mutex)) as *mut mutex));
    {
        msm_audio_fd_data1 = { {
}
((((((((*((((&raw mut (msm_audio_ion_fd_list).fd_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_audio_fd_data) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut msm_audio_fd_data = { {
}
(((((((((*(msm_audio_fd_data1)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_audio_fd_data) }; msm_audio_fd_data1 = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(msm_audio_fd_data1)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (msm_audio_ion_fd_list).fd_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(msm_audio_fd_data1)).fd) == ((*(msm_audio_fd_data)).fd)) {
                { {
}
_printk(((b"\x013%s fd already present, not updating the list\0".as_ptr()) as *const u8), ((b"msm_audio_update_fd_list\0".as_ptr()) as *const u8)) };
                mutex_unlock((((&raw mut (msm_audio_ion_fd_list).list_mutex)) as *mut mutex));
                return;
            }
        }
    }
    list_add_tail((((&raw mut (*(msm_audio_fd_data)).list)) as *mut list_head), (((&raw mut (msm_audio_ion_fd_list).fd_list)) as *mut list_head));
    mutex_unlock((((&raw mut (msm_audio_ion_fd_list).list_mutex)) as *mut mutex));
}

// source line 422
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_audio_delete_fd_entry(mut handle: *mut core::ffi::c_void, mut handle_fd: i32) {
    let mut msm_audio_fd_data: *mut msm_audio_fd_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_audio_fd_data);
    let mut ptr: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    if (((!(!(handle).is_null()))) || ((!((handle_fd) != 0)))) {
        { {
}
_printk(((b"\x013%s Invalid handle or fd\n\0".as_ptr()) as *const u8), ((b"msm_audio_delete_fd_entry\0".as_ptr()) as *const u8)) };
        return;
    }
    mutex_lock((((&raw mut (msm_audio_ion_fd_list).list_mutex)) as *mut mutex));
    {
        { { let __v: *mut list_head = (*((((&raw mut (msm_audio_ion_fd_list).fd_list)) as *mut list_head))).next; ptr = __v; __v }; { let __v: *mut list_head = (*(ptr)).next; next = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut list_head = next; ptr = __v; __v }; { let __v: *mut list_head = (*(ptr)).next; next = __v; __v } }; }
            if !((!((list_is_head(((ptr) as *const list_head), (((((&raw mut (msm_audio_ion_fd_list).fd_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            msm_audio_fd_data = { {
}
(((((((ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_audio_fd_data) };
            if (((((*(msm_audio_fd_data)).handle) == (handle))) && ((((*(msm_audio_fd_data)).fd) == (handle_fd)))) {
                (0 as i32);
                list_del((((&raw mut (*(msm_audio_fd_data)).list)) as *mut list_head));
                kfree(((msm_audio_fd_data) as *const core::ffi::c_void));
                break '__kf_loop_1;
            }
        }
    }
    mutex_unlock((((&raw mut (msm_audio_ion_fd_list).list_mutex)) as *mut mutex));
}

// source line 449
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_audio_get_phy_addr(mut fd: i32, mut paddr: *mut u64, mut pa_len: *mut u64) -> i32 {
    let mut msm_audio_fd_data: *mut msm_audio_fd_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_audio_fd_data);
    let mut status: i32 = ((22 as i32)).wrapping_neg();
    if (!(!(paddr).is_null())) {
        { {
}
_printk(((b"\x013%s Invalid paddr param status %d\n\0".as_ptr()) as *const u8), ((b"msm_audio_get_phy_addr\0".as_ptr()) as *const u8), status) };
        return status;
    }
    (0 as i32);
    mutex_lock((((&raw mut (msm_audio_ion_fd_list).list_mutex)) as *mut mutex));
    {
        msm_audio_fd_data = { {
}
((((((((*((((&raw mut (msm_audio_ion_fd_list).fd_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_audio_fd_data) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut msm_audio_fd_data = { {
}
(((((((((*(msm_audio_fd_data)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_audio_fd_data) }; msm_audio_fd_data = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(msm_audio_fd_data)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (msm_audio_ion_fd_list).fd_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(msm_audio_fd_data)).fd) == (fd)) {
                (*(paddr)) = (*(msm_audio_fd_data)).paddr;
                (*(pa_len)) = (*(msm_audio_fd_data)).plen;
                status = (0 as i32);
                (0 as i32);
                mutex_unlock((((&raw mut (msm_audio_ion_fd_list).list_mutex)) as *mut mutex));
                return status;
            }
        }
    }
    mutex_unlock((((&raw mut (msm_audio_ion_fd_list).list_mutex)) as *mut mutex));
    return status;
}

// source line 477
unsafe extern "C" fn msm_audio_set_hyp_assign(mut fd: i32, mut assign: bool) -> i32 {
    let mut msm_audio_fd_data: *mut msm_audio_fd_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_audio_fd_data);
    let mut status: i32 = ((22 as i32)).wrapping_neg();
    (0 as i32);
    mutex_lock((((&raw mut (msm_audio_ion_fd_list).list_mutex)) as *mut mutex));
    {
        msm_audio_fd_data = { {
}
((((((((*((((&raw mut (msm_audio_ion_fd_list).fd_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_audio_fd_data) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut msm_audio_fd_data = { {
}
(((((((((*(msm_audio_fd_data)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_audio_fd_data) }; msm_audio_fd_data = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(msm_audio_fd_data)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (msm_audio_ion_fd_list).fd_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(msm_audio_fd_data)).fd) == (fd)) {
                status = (0 as i32);
                (0 as i32);
                (*(msm_audio_fd_data)).hyp_assign = assign;
                mutex_unlock((((&raw mut (msm_audio_ion_fd_list).list_mutex)) as *mut mutex));
                return status;
            }
        }
    }
    mutex_unlock((((&raw mut (msm_audio_ion_fd_list).list_mutex)) as *mut mutex));
    return status;
}

// source line 498
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_audio_get_handle(mut fd: i32, mut handle: *mut *mut core::ffi::c_void) {
    let mut msm_audio_fd_data: *mut msm_audio_fd_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_audio_fd_data);
    (0 as i32);
    mutex_lock((((&raw mut (msm_audio_ion_fd_list).list_mutex)) as *mut mutex));
    (*(handle)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    {
        msm_audio_fd_data = { {
}
((((((((*((((&raw mut (msm_audio_ion_fd_list).fd_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_audio_fd_data) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut msm_audio_fd_data = { {
}
(((((((((*(msm_audio_fd_data)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_audio_fd_data) }; msm_audio_fd_data = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(msm_audio_fd_data)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (msm_audio_ion_fd_list).fd_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(msm_audio_fd_data)).fd) == (fd)) {
                (*(handle)) = (((((*(msm_audio_fd_data)).handle) as *mut dma_buf)) as *mut core::ffi::c_void);
                (0 as i32);
                break '__kf_loop_1;
            }
        }
    }
    mutex_unlock((((&raw mut (msm_audio_ion_fd_list).list_mutex)) as *mut mutex));
}

// source line 530
unsafe extern "C" fn msm_audio_ion_import(mut dma_buf: *mut *mut dma_buf, mut fd: i32, mut ionflag: *mut u64, mut bufsz: u64, mut paddr: *mut u64, mut plen: *mut u64, mut iosys_vmap: *mut iosys_map, mut ion_data: *mut msm_audio_ion_private) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_err: {
        '__lbl_err_ion_flag: {
            rc = (0 as i32);
            if (!(((((((*(ion_data)).device_status) as i32)) & ((1 as i32)))) != 0)) {
                (0 as i32);
                return ((517 as i32)).wrapping_neg();
            }
            if (((((!(!(dma_buf).is_null()))) || ((!(!(paddr).is_null()))))) || ((!(!(plen).is_null())))) {
                { {
}
_printk(((b"\x013%s: Invalid params\n\0".as_ptr()) as *const u8), ((b"msm_audio_ion_import\0".as_ptr()) as *const u8)) };
                return ((22 as i32)).wrapping_neg();
            }
            (*(dma_buf)) = dma_buf_get(fd);
            (0 as i32);
            if IS_ERR_OR_NULL((((((*(dma_buf))) as *mut core::ffi::c_void)) as *const core::ffi::c_void)) {
                { {
}
_printk(((b"\x013%s: dma_buf_get failed\n\0".as_ptr()) as *const u8), ((b"msm_audio_ion_import\0".as_ptr()) as *const u8)) };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_err;
            }
            if ((ionflag) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u64))) {
                rc = dma_buf_get_flags((*(dma_buf)), ionflag);
                if (rc) != 0 {
                    { {
}
_printk(((b"\x013%s: could not get flags for the dma_buf\n\0".as_ptr()) as *const u8), ((b"msm_audio_ion_import\0".as_ptr()) as *const u8)) };
                    break '__lbl_err_ion_flag;
                }
            }
            if (*(ion_data)).smmu_enabled {
                rc = msm_audio_ion_buf_map((*(dma_buf)), paddr, plen, iosys_vmap, ion_data);
                if (rc) != 0 {
                    { {
}
_printk(((b"\x013%s: failed to map ION buf, rc = %d [TF-NOSOUND]\n\0".as_ptr()) as *const u8), ((b"msm_audio_ion_import\0".as_ptr()) as *const u8), rc) };
                    break '__lbl_err;
                }
                (0 as i32);
            } else {
                msm_audio_dma_buf_map((*(dma_buf)), paddr, plen, ((1 as i32)) != 0, ion_data);
            }
            return (0 as i32);
        } // label: err_ion_flag
        dma_buf_put((*(dma_buf)));
    } // label: err
    (*(dma_buf)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
    return rc;
    0 as i32
}

// source line 593
unsafe extern "C" fn msm_audio_ion_free(mut dma_buf: *mut dma_buf, mut ion_data: *mut msm_audio_ion_private) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (!(!(dma_buf).is_null())) {
        { {
}
_printk(((b"\x013%s: dma_buf invalid\n\0".as_ptr()) as *const u8), ((b"msm_audio_ion_free\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(ion_data)).list_mutex)) as *mut mutex));
    if (*(ion_data)).smmu_enabled {
        ret = msm_audio_ion_unmap_kernel(dma_buf, ion_data);
        if (ret) != 0 {
            mutex_unlock((((&raw mut (*(ion_data)).list_mutex)) as *mut mutex));
            return ret;
        }
    }
    msm_audio_dma_buf_unmap(dma_buf, ion_data);
    mutex_unlock((((&raw mut (*(ion_data)).list_mutex)) as *mut mutex));
    return (0 as i32);
}

// source line 617
unsafe extern "C" fn msm_audio_hyp_unassign(mut msm_audio_fd_data: *mut msm_audio_fd_data) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut src_vmid_unmap_list: u64 = (137443147776 as u64);
    let mut dst_vmids_unmap: [qcom_scm_vmperm; 1] = { let mut __init: [qcom_scm_vmperm; 1] = core::mem::zeroed();
__init[0].vmid = (3 as i32);
__init[0].perm = (7 as i32);
__init };
    if (*(msm_audio_fd_data)).hyp_assign {
        ret = qcom_scm_assign_mem((*(msm_audio_fd_data)).paddr, (*(msm_audio_fd_data)).plen, (((&raw mut (src_vmid_unmap_list))) as *mut u64), (((((&raw mut (dst_vmids_unmap))) as *mut qcom_scm_vmperm)) as *const qcom_scm_vmperm), (((1 as u64)) as u32));
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013%s: qcom assign unmap failed result = %d addr = 0x%llx size = %zu\n\0".as_ptr()) as *const u8), ((b"msm_audio_hyp_unassign\0".as_ptr()) as *const u8), ret, (*(msm_audio_fd_data)).paddr, (*(msm_audio_fd_data)).plen) };
        }
        (*(msm_audio_fd_data)).hyp_assign = ((0 as i32)) != 0;
        (0 as i32);
    }
    return ret;
}

// source line 643
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_audio_ion_crash_handler() {
    let mut msm_audio_fd_data: *mut msm_audio_fd_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_audio_fd_data);
    let mut ptr: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut handle: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ion_data: *mut msm_audio_ion_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_audio_ion_private);
    (0 as i32);
    if (!(msm_audio_ion_fd_list_init)) {
        { {
}
_printk(((b"\x013%s: list not initialized yet, hence returning .... \0".as_ptr()) as *const u8), ((b"msm_audio_ion_crash_handler\0".as_ptr()) as *const u8)) };
        return;
    }
    mutex_lock((((&raw mut (msm_audio_ion_fd_list).list_mutex)) as *mut mutex));
    {
        msm_audio_fd_data = { {
}
((((((((*((((&raw mut (msm_audio_ion_fd_list).fd_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_audio_fd_data) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut msm_audio_fd_data = { {
}
(((((((((*(msm_audio_fd_data)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_audio_fd_data) }; msm_audio_fd_data = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(msm_audio_fd_data)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (msm_audio_ion_fd_list).fd_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if !(msm_audio_fd_data).is_null() {
                handle = (*(msm_audio_fd_data)).handle;
                ion_data = ((dev_get_drvdata((((*(msm_audio_fd_data)).dev) as *const device))) as *mut msm_audio_ion_private);
                if (*(msm_audio_fd_data)).hyp_assign {
                    msm_audio_hyp_unassign(msm_audio_fd_data);
                }
                if !(handle).is_null() {
                    msm_audio_ion_free(((handle) as *mut dma_buf), ion_data);
                }
            }
        }
    }
    {
        { { let __v: *mut list_head = (*((((&raw mut (msm_audio_ion_fd_list).fd_list)) as *mut list_head))).next; ptr = __v; __v }; { let __v: *mut list_head = (*(ptr)).next; next = __v; __v } };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { { let __v: *mut list_head = next; ptr = __v; __v }; { let __v: *mut list_head = (*(ptr)).next; next = __v; __v } }; }
            if !((!((list_is_head(((ptr) as *const list_head), (((((&raw mut (msm_audio_ion_fd_list).fd_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
            if !(ptr).is_null() {
                msm_audio_fd_data = { {
}
(((((((ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_audio_fd_data) };
                if !(msm_audio_fd_data).is_null() {
                    list_del((((&raw mut (*(msm_audio_fd_data)).list)) as *mut list_head));
                    kfree(((msm_audio_fd_data) as *const core::ffi::c_void));
                }
            }
        }
    }
    mutex_unlock((((&raw mut (msm_audio_ion_fd_list).list_mutex)) as *mut mutex));
}

// source line 683
unsafe extern "C" fn msm_audio_ion_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut ion_data: *mut msm_audio_ion_private = { {
}
((((((((*(inode)).i_cdev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((112 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_audio_ion_private) };
    let mut dev: *mut device = (*(ion_data)).chardev;
    (0 as i32);
    get_device(dev);
    return ret;
}

// source line 696
unsafe extern "C" fn msm_audio_ion_release(mut inode: *mut inode, mut file: *mut file) -> i32 {
    let mut ion_data: *mut msm_audio_ion_private = { {
}
((((((((*(inode)).i_cdev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((112 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_audio_ion_private) };
    let mut dev: *mut device = (*(ion_data)).chardev;
    (0 as i32);
    put_device(dev);
    return (0 as i32);
}

// source line 708
unsafe extern "C" fn msm_audio_ion_ioctl(mut file: *mut file, mut ioctl_num: u32, mut ioctl_param: u64) -> i64 {
    let mut mem_handle: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut paddr: u64 = 0 as u64;
    let mut pa_len: u64 = (0 as u64);
    let mut iosys_vmap: *mut iosys_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iosys_map);
    let mut ret: i32 = (0 as i32);
    let mut src_vmid_map_list: u64 = (8 as u64);
    let mut dst_vmids_map: [qcom_scm_vmperm; 2] = { let mut __init: [qcom_scm_vmperm; 2] = core::mem::zeroed();
__init[0].vmid = (22 as i32);
__init[0].perm = (6 as i32);
__init[1].vmid = (37 as i32);
__init[1].perm = (6 as i32);
__init };
    let mut src_vmid_unmap_list: u64 = (137443147776 as u64);
    let mut dst_vmids_unmap: [qcom_scm_vmperm; 1] = { let mut __init: [qcom_scm_vmperm; 1] = core::mem::zeroed();
__init[0].vmid = (3 as i32);
__init[0].perm = (7 as i32);
__init };
    let mut msm_audio_fd_data: *mut msm_audio_fd_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_audio_fd_data);
    let mut ion_data: *mut msm_audio_ion_private = { {
}
((((((((*((*(file)).f_inode)).i_cdev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((112 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_audio_ion_private) };
    (0 as i32);
    match ((ioctl_num) as i128) {
        1074028897 => '__kf_sw_1: {
            iosys_vmap = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((64u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((64u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut iosys_map);
            if (!(!(iosys_vmap).is_null())) {
                return ((((12 as i32)).wrapping_neg()) as i64);
            }
            msm_audio_fd_data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((64u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((64u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut msm_audio_fd_data);
            if (!(!(msm_audio_fd_data).is_null())) {
                kfree(((iosys_vmap) as *const core::ffi::c_void));
                return ((((12 as i32)).wrapping_neg()) as i64);
            }
            ret = msm_audio_ion_import((((((&raw mut (mem_handle))) as *mut *mut core::ffi::c_void)) as *mut *mut dma_buf), ((ioctl_param) as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64), (0 as u64), (((&raw mut (paddr))) as *mut u64), (((&raw mut (pa_len))) as *mut u64), iosys_vmap, ion_data);
            if ((ret) < ((0 as i32))) {
                { {
}
_printk(((b"\x013%s Memory map Failed %d\n\0".as_ptr()) as *const u8), ((b"msm_audio_ion_ioctl\0".as_ptr()) as *const u8), ret) };
                kfree(((iosys_vmap) as *const core::ffi::c_void));
                kfree(((msm_audio_fd_data) as *const core::ffi::c_void));
                return ((ret) as i64);
            }
            (*(msm_audio_fd_data)).fd = ((ioctl_param) as i32);
            (*(msm_audio_fd_data)).handle = mem_handle;
            (*(msm_audio_fd_data)).paddr = paddr;
            (*(msm_audio_fd_data)).plen = pa_len;
            (*(msm_audio_fd_data)).dev = (*(ion_data)).cb_dev;
            msm_audio_update_fd_list(msm_audio_fd_data);
            break '__kf_sw_1;
        },
        1074028898 => '__kf_sw_1: {
            msm_audio_get_handle(((ioctl_param) as i32), (((&raw mut (mem_handle))) as *mut *mut core::ffi::c_void));
            ret = msm_audio_ion_free(((mem_handle) as *mut dma_buf), ion_data);
            if ((ret) < ((0 as i32))) {
                { {
}
_printk(((b"\x013%s Ion free failed %d\n\0".as_ptr()) as *const u8), ((b"msm_audio_ion_ioctl\0".as_ptr()) as *const u8), ret) };
                if ((ret) == (((2 as i32)).wrapping_neg())) {
                    msm_audio_delete_fd_entry(mem_handle, ((ioctl_param) as i32));
                }
                return (0 as i64);
            }
            msm_audio_delete_fd_entry(mem_handle, ((ioctl_param) as i32));
            break '__kf_sw_1;
        },
        1074028909 => '__kf_sw_1: {
            ret = msm_audio_get_phy_addr(((ioctl_param) as i32), (((&raw mut (paddr))) as *mut u64), (((&raw mut (pa_len))) as *mut u64));
            if ((ret) < ((0 as i32))) {
                { {
}
_printk(((b"\x013%s get phys addr failed %d\n\0".as_ptr()) as *const u8), ((b"msm_audio_ion_ioctl\0".as_ptr()) as *const u8), ret) };
                return ((ret) as i64);
            }
            ret = qcom_scm_assign_mem(paddr, pa_len, (((&raw mut (src_vmid_map_list))) as *mut u64), (((((&raw mut (dst_vmids_map))) as *mut qcom_scm_vmperm)) as *const qcom_scm_vmperm), (((2 as u64)) as u32));
            if ((ret) < ((0 as i32))) {
                { {
}
_printk(((b"\x013%s: qcom_assign failed result = %d addr = 0x%llx size = %lu\n\0".as_ptr()) as *const u8), ((b"msm_audio_ion_ioctl\0".as_ptr()) as *const u8), ret, paddr, pa_len) };
                return ((ret) as i64);
            }
            (0 as i32);
            msm_audio_set_hyp_assign(((ioctl_param) as i32), ((1 as i32)) != 0);
            break '__kf_sw_1;
        },
        1074028910 => '__kf_sw_1: {
            ret = msm_audio_get_phy_addr(((ioctl_param) as i32), (((&raw mut (paddr))) as *mut u64), (((&raw mut (pa_len))) as *mut u64));
            if ((ret) < ((0 as i32))) {
                { {
}
_printk(((b"\x013%s get phys addr failed %d\n\0".as_ptr()) as *const u8), ((b"msm_audio_ion_ioctl\0".as_ptr()) as *const u8), ret) };
                return ((ret) as i64);
            }
            ret = qcom_scm_assign_mem(paddr, pa_len, (((&raw mut (src_vmid_unmap_list))) as *mut u64), (((((&raw mut (dst_vmids_unmap))) as *mut qcom_scm_vmperm)) as *const qcom_scm_vmperm), (((1 as u64)) as u32));
            if ((ret) < ((0 as i32))) {
                { {
}
_printk(((b"\x013%s: qcom scm unassign failed result = %d addr = 0x%llx size = %lu\n\0".as_ptr()) as *const u8), ((b"msm_audio_ion_ioctl\0".as_ptr()) as *const u8), ret, paddr, pa_len) };
                return ((ret) as i64);
            }
            (0 as i32);
            msm_audio_set_hyp_assign(((ioctl_param) as i32), ((0 as i32)) != 0);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013%s Entered default. Invalid ioctl num %u\0".as_ptr()) as *const u8), ((b"msm_audio_ion_ioctl\0".as_ptr()) as *const u8), ioctl_num) };
            ret = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return ((ret) as i64);
}

// source line 819
unsafe extern "C" fn msm_audio_ion_reg_chrdev(mut ion_data: *mut msm_audio_ion_private) -> i32 {
    let mut ret: i32 = 0 as i32;
    '__lbl_err_class: {
        '__lbl_err_device: {
            '__lbl_err_cdev: {
                ret = (0 as i32);
                ret = alloc_chrdev_region((((&raw mut (*(ion_data)).ion_major)) as *mut u32), (0 as u32), (((1 as i32)) as u32), (((*(ion_data)).driver_name) as *const u8));
                if ((ret) < ((0 as i32))) {
                    { {
}
_printk(((b"\x013%s alloc_chr_dev_region failed ret : %d\n\0".as_ptr()) as *const u8), ((b"msm_audio_ion_reg_chrdev\0".as_ptr()) as *const u8), ret) };
                    return ret;
                }
                (0 as i32);
                (*(ion_data)).ion_class = class_create((((*(ion_data)).driver_name) as *const u8));
                if __kforge_is_err((((*(ion_data)).ion_class) as *const core::ffi::c_void)) {
                    ret = ((__kforge_ptr_err((((*(ion_data)).ion_class) as *const core::ffi::c_void))) as i32);
                    { {
}
_printk(((b"\x013%s class create failed. ret : %d\0".as_ptr()) as *const u8), ((b"msm_audio_ion_reg_chrdev\0".as_ptr()) as *const u8), ret) };
                    break '__lbl_err_class;
                }
                (*(ion_data)).chardev = device_create((((*(ion_data)).ion_class) as *const class), (core::ptr::null_mut::<core::ffi::c_void>() as *mut device), (*(ion_data)).ion_major, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((*(ion_data)).driver_name) as *const u8));
                if __kforge_is_err((((*(ion_data)).chardev) as *const core::ffi::c_void)) {
                    ret = ((__kforge_ptr_err((((*(ion_data)).chardev) as *const core::ffi::c_void))) as i32);
                    { {
}
_printk(((b"\x013%s device create failed ret : %d\n\0".as_ptr()) as *const u8), ((b"msm_audio_ion_reg_chrdev\0".as_ptr()) as *const u8), ret) };
                    break '__lbl_err_device;
                }
                cdev_init((((&raw mut (*(ion_data)).cdev)) as *mut cdev), (((&raw const (msm_audio_ion_fops))) as *const file_operations));
                ret = cdev_add((((&raw mut (*(ion_data)).cdev)) as *mut cdev), (*(ion_data)).ion_major, (((1 as i32)) as u32));
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013%s cdev add failed, ret : %d\n\0".as_ptr()) as *const u8), ((b"msm_audio_ion_reg_chrdev\0".as_ptr()) as *const u8), ret) };
                    break '__lbl_err_cdev;
                }
                return ret;
            } // label: err_cdev
            device_destroy((((*(ion_data)).ion_class) as *const class), (*(ion_data)).ion_major);
        } // label: err_device
        class_destroy((((*(ion_data)).ion_class) as *const class));
    } // label: err_class
    unregister_chrdev_region((0 as u32), (((1 as i32)) as u32));
    return ret;
    0 as i32
}

// source line 862
unsafe extern "C" fn msm_audio_ion_unreg_chrdev(mut ion_data: *mut msm_audio_ion_private) -> i32 {
    cdev_del((((&raw mut (*(ion_data)).cdev)) as *mut cdev));
    device_destroy((((*(ion_data)).ion_class) as *const class), (*(ion_data)).ion_major);
    class_destroy((((*(ion_data)).ion_class) as *const class));
    unregister_chrdev_region((0 as u32), (((1 as i32)) as u32));
    return (0 as i32);
}

// source line 870
unsafe extern "C" fn msm_audio_ion_probe(mut pdev: *mut platform_device) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut smmu_sid: u64 = (0 as u64);
    let mut smmu_sid_mask: u64 = (0 as u64);
    let mut msm_audio_ion_dt: *const u8 = ((b"qcom,smmu-enabled\0".as_ptr()) as *const u8);
    let mut msm_audio_ion_non_hyp: *const u8 = ((b"qcom,non-hyp-assign\0".as_ptr()) as *const u8);
    let mut msm_audio_ion_smmu: *const u8 = ((b"qcom,smmu-version\0".as_ptr()) as *const u8);
    let mut msm_audio_ion_smmu_sid_mask: *const u8 = ((b"qcom,smmu-sid-mask\0".as_ptr()) as *const u8);
    let mut smmu_enabled: bool = false;
    let mut is_non_hypervisor_en: bool = false;
    let mut dev: *mut device = (((&raw mut (*(pdev)).dev)) as *mut device);
    let mut iommuspec: of_phandle_args = core::mem::zeroed::<of_phandle_args>();
    let mut msm_audio_ion_data: *mut msm_audio_ion_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_audio_ion_private);
    { {
}
_dev_err(((dev) as *const device), ((b"%s: msm_audio_ion_probe\n\0".as_ptr()) as *const u8), ((b"msm_audio_ion_probe\0".as_ptr()) as *const u8));
 };
    if (((*(dev)).of_node) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node))) {
        { {
}
_dev_err(((dev) as *const device), ((b"%s: device tree is not found\n\0".as_ptr()) as *const u8), ((b"msm_audio_ion_probe\0".as_ptr()) as *const u8));
 };
        return (0 as i32);
    }
    msm_audio_ion_data = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), (216u64), (3264 as u32))) as *mut msm_audio_ion_private);
    if (!(!(msm_audio_ion_data).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    is_non_hypervisor_en = of_property_read_bool((((*(dev)).of_node) as *const device_node), msm_audio_ion_non_hyp);
    (*(msm_audio_ion_data)).is_non_hypervisor = is_non_hypervisor_en;
    smmu_enabled = of_property_read_bool((((*(dev)).of_node) as *const device_node), msm_audio_ion_dt);
    (*(msm_audio_ion_data)).smmu_enabled = smmu_enabled;
    if (!(smmu_enabled)) {
        {  };
    }
    {  };
    if smmu_enabled {
        (*(msm_audio_ion_data)).driver_name = ((b"msm_audio_ion\0".as_ptr()) as *mut u8);
        rc = of_property_read_u32((((*(dev)).of_node) as *const device_node), msm_audio_ion_smmu, (((&raw mut (*(msm_audio_ion_data)).smmu_version)) as *mut u32));
        if (rc) != 0 {
            { {
}
_dev_err(((dev) as *const device), ((b"%s: qcom,smmu_version missing in DT node\n\0".as_ptr()) as *const u8), ((b"msm_audio_ion_probe\0".as_ptr()) as *const u8));
 };
            return rc;
        }
        {  };
        rc = of_property_read_u64((((*(dev)).of_node) as *const device_node), msm_audio_ion_smmu_sid_mask, (((&raw mut (smmu_sid_mask))) as *mut u64));
        if (rc) != 0 {
            { {
}
_dev_err(((dev) as *const device), ((b"%s: qcom,smmu-sid-mask missing in DT node, using default\n\0".as_ptr()) as *const u8), ((b"msm_audio_ion_probe\0".as_ptr()) as *const u8));
 };
            smmu_sid_mask = (18446744073709551615 as u64);
        }
        rc = of_parse_phandle_with_args((((*(dev)).of_node) as *const device_node), ((b"iommus\0".as_ptr()) as *const u8), ((b"#iommu-cells\0".as_ptr()) as *const u8), (0 as i32), (((&raw mut (iommuspec))) as *mut of_phandle_args));
        if (rc) != 0 {
            { {
}
_dev_err(((dev) as *const device), ((b"%s: could not get smmu SID, ret = %d\n\0".as_ptr()) as *const u8), ((b"msm_audio_ion_probe\0".as_ptr()) as *const u8), rc);
 };
        } else {
            smmu_sid = (((((*((((&raw mut (iommuspec).args)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as u64)) & (smmu_sid_mask));
        }
        (*(msm_audio_ion_data)).smmu_sid_bits = ((smmu_sid) << (((32 as i32)) as u32));
    } else {
        (*(msm_audio_ion_data)).driver_name = ((b"msm_audio_ion_cma\0".as_ptr()) as *mut u8);
    }
    if (!((rc) != 0)) {
        { let __lp = ((&raw mut (*(msm_audio_ion_data)).device_status)) as *mut u8; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u8))); *__lp = __nv; __nv };
    }
    (*(msm_audio_ion_data)).cb_dev = dev;
    dev_set_drvdata(dev, ((msm_audio_ion_data) as *mut core::ffi::c_void));
    if (!(msm_audio_ion_fd_list_init)) {
        INIT_LIST_HEAD((((&raw mut (msm_audio_ion_fd_list).fd_list)) as *mut list_head));
        {
            static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
            __mutex_init((((&raw mut (msm_audio_ion_fd_list).list_mutex)) as *mut mutex), ((b"&(msm_audio_ion_fd_list.list_mutex)\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
        }
        msm_audio_ion_fd_list_init = ((1 as i32)) != 0;
    }
    INIT_LIST_HEAD((((&raw mut (*(msm_audio_ion_data)).alloc_list)) as *mut list_head));
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(msm_audio_ion_data)).list_mutex)) as *mut mutex), ((b"&(msm_audio_ion_data->list_mutex)\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    rc = msm_audio_ion_reg_chrdev(msm_audio_ion_data);
    if (rc) != 0 {
        { {
}
_printk(((b"\x013%s register char dev failed, rc : %d\0".as_ptr()) as *const u8), ((b"msm_audio_ion_probe\0".as_ptr()) as *const u8), rc) };
        return rc;
    }
    return rc;
}

// source line 981
unsafe extern "C" fn msm_audio_ion_remove(mut pdev: *mut platform_device) {
    let mut ion_data: *mut msm_audio_ion_private = ((dev_get_drvdata((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device))) as *mut msm_audio_ion_private);
    (*(ion_data)).smmu_enabled = ((0 as i32)) != 0;
    (*(ion_data)).device_status = (0 as u8);
    msm_audio_ion_unreg_chrdev(ion_data);
}

// source line 1000
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
pub unsafe extern "C" fn msm_audio_ion_init() -> i32 {
    (0 as i32);
    return __platform_driver_register((((&raw mut (msm_audio_ion_driver))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"audpkt_ion_dlkm\0".as_ptr()) as *const u8));
}

// source line 1006
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_audio_ion_exit() {
    platform_driver_unregister((((&raw mut (msm_audio_ion_driver))) as *mut platform_driver));
}

