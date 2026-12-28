// ===========================================================================
// LAYER 1: Module Core Logic — firmware
// Source: qcom/opensource/video-driver/driver/vidc/src/firmware.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_msm_video_t29_trace_venus_hfi_var_done"]
    fn trace_venus_hfi_var_done(cp_start: u32, cp_size: u32, cp_nonpixel_start: u32, cp_nonpixel_size: u32);
}

// source line 35
unsafe extern "C" fn protect_cp_mem(mut core: *mut msm_vidc_core) -> i32 {
    let mut memprot: tzbsp_memprot = core::mem::zeroed::<tzbsp_memprot>();
    let mut cb: *mut context_bank_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut context_bank_info);
    let mut cnt: u32 = (0 as u32);
    let mut rc: i32 = (0 as i32);
    (memprot).cp_start = (0 as u32);
    (memprot).cp_size = (0 as u32);
    (memprot).cp_nonpixel_start = (0 as u32);
    (memprot).cp_nonpixel_size = (0 as u32);
    {
        cnt = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __nv }; }
            if !(((cnt) < ((*(core)).context_bank_tbl_count))) { break '__kf_loop_1; }
            cb = (((((*(core)).context_bank_tbl).wrapping_offset((cnt) as isize))) as *mut context_bank_info);
            if (((*(cb)).region) == ((((1 as i32)) as u32))) {
                (memprot).cp_size = ((*(cb)).addr_range).start;
                {
                    if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: memprot.cp_size: %#x\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"protect_cp_mem\0".as_ptr()) as *const u8), (memprot).cp_size) };
                    }
                }
            }
            if (((*(cb)).region) == ((((4 as i32)) as u32))) {
                (memprot).cp_nonpixel_start = ((*(cb)).addr_range).start;
                (memprot).cp_nonpixel_size = ((*(cb)).addr_range).size;
                {
                    if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: cp_nonpixel_start: %#x size: %#x\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"protect_cp_mem\0".as_ptr()) as *const u8), (memprot).cp_nonpixel_start, (memprot).cp_nonpixel_size) };
                    }
                }
            }
        }
    }
    rc = qcom_scm_mem_protect_video_var((memprot).cp_start, (memprot).cp_size, (memprot).cp_nonpixel_start, (memprot).cp_nonpixel_size);
    if (rc) != 0 {
        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Failed to protect memory(%d)\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), rc) };
        }
    }
    trace_venus_hfi_var_done((memprot).cp_start, (memprot).cp_size, (memprot).cp_nonpixel_start, (memprot).cp_nonpixel_size);
    return rc;
}

// source line 77
unsafe extern "C" fn __load_fw_to_memory(mut pdev: *mut platform_device, mut fw_name: *const u8) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut firmware: *const firmware = (core::ptr::null_mut::<core::ffi::c_void>() as *const firmware);
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut firmware_name: [u8; 128] = core::mem::zeroed::<[u8; 128]>();
    let mut node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut res: resource = core::mem::zeroed::<resource>();
    let mut phys: u64 = 0 as u64;
    let mut res_size: u64 = 0 as u64;
    let mut fw_size: i64 = 0 as i64;
    let mut virt: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut pas_id: i32 = 0 as i32;
    '__lbl_exit: {
        rc = (0 as i32);
        firmware = (core::ptr::null_mut::<core::ffi::c_void>() as *const firmware);
        firmware_name = { let mut __init: [u8; 128] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
        node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
        res = { let mut __init: resource = core::mem::zeroed();
__init.start = (0 as u64);
__init };
        phys = (0 as u64);
        res_size = (0 as u64);
        fw_size = (0 as i64);
        virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        pas_id = (0 as i32);
        if (((((!(!(fw_name).is_null()))) || ((!(((*(fw_name))) != 0))))) || ((!(!(pdev).is_null())))) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: Invalid inputs\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__load_fw_to_memory\0".as_ptr()) as *const u8)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        if ((strlen(fw_name)) >= ((((124 as i32)) as u64))) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: Invalid fw name\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__load_fw_to_memory\0".as_ptr()) as *const u8)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        core = ((dev_get_drvdata((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device))) as *mut msm_vidc_core);
        if (!(!(core).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: core not found in device %s\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__load_fw_to_memory\0".as_ptr()) as *const u8), dev_name((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device))) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        scnprintf((((&raw mut (firmware_name))) as *mut u8), (128 as u64), ((b"%s.mbn\0".as_ptr()) as *const u8), fw_name);
        pas_id = ((((*((*(core)).platform)).data).pas_id) as i32);
        node = of_parse_phandle(((((*(pdev)).dev).of_node) as *const device_node), ((b"memory-region\0".as_ptr()) as *const u8), (0 as i32));
        if (!(!(node).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: failed to read \"memory-region\"\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__load_fw_to_memory\0".as_ptr()) as *const u8)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        rc = of_address_to_resource(node, (0 as i32), (((&raw mut (res))) as *mut resource));
        if (rc) != 0 {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: failed to read \"memory-region\", error %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__load_fw_to_memory\0".as_ptr()) as *const u8), rc) };
                }
            }
            break '__lbl_exit;
        }
        phys = (res).start;
        res_size = resource_size((((((&raw mut (res))) as *mut resource)) as *const resource));
        rc = request_firmware((((&raw mut (firmware))) as *mut *const firmware), (((((&raw mut (firmware_name))) as *mut u8)) as *const u8), (((&raw mut (*(pdev)).dev)) as *mut device));
        if (rc) != 0 {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: failed to request fw \"%s\", error %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__load_fw_to_memory\0".as_ptr()) as *const u8), (((&raw mut (firmware_name))) as *mut u8), rc) };
                }
            }
            break '__lbl_exit;
        }
        fw_size = qcom_mdt_get_size(firmware);
        if ((((fw_size) < ((0 as i64)))) || (((res_size) < (((fw_size) as u64))))) {
            rc = ((22 as i32)).wrapping_neg();
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: out of bound fw image fw size: %ld, res_size: %lu\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__load_fw_to_memory\0".as_ptr()) as *const u8), fw_size, res_size) };
                }
            }
            break '__lbl_exit;
        }
        virt = memremap(phys, res_size, (((4 as i32)) as u64));
        if (!(!(virt).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: failed to remap fw memory phys %pa[p]\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__load_fw_to_memory\0".as_ptr()) as *const u8), (((&raw mut (phys))) as *mut u64)) };
                }
            }
            return ((12 as i32)).wrapping_neg();
        }
        pm_stay_awake(((*(pdev)).dev).parent);
        rc = qcom_mdt_load((((&raw mut (*(pdev)).dev)) as *mut device), firmware, (((((&raw mut (firmware_name))) as *mut u8)) as *const u8), pas_id, virt, phys, res_size, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64));
        pm_relax(((*(pdev)).dev).parent);
        if (rc) != 0 {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: error %d loading fw \"%s\"\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__load_fw_to_memory\0".as_ptr()) as *const u8), rc, (((&raw mut (firmware_name))) as *mut u8)) };
                }
            }
            break '__lbl_exit;
        }
        rc = qcom_scm_pas_auth_and_reset(((pas_id) as u32));
        if (rc) != 0 {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: error %d authenticating fw \"%s\"\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__load_fw_to_memory\0".as_ptr()) as *const u8), rc, (((&raw mut (firmware_name))) as *mut u8)) };
                }
            }
            break '__lbl_exit;
        }
        memunmap(virt);
        release_firmware(firmware);
        {
            if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: firmware \"%s\" loaded successfully\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__load_fw_to_memory\0".as_ptr()) as *const u8), (((&raw mut (firmware_name))) as *mut u8)) };
            }
        }
        return pas_id;
    } // label: exit
    if !(virt).is_null() {
        memunmap(virt);
    }
    if !(firmware).is_null() {
        release_firmware(firmware);
    }
    return rc;
    0 as i32
}

// source line 182
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fw_load(mut core: *mut msm_vidc_core) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_fail_protect_mem: {
        if (!(((*(core)).fw_cookie) != 0)) {
            (*(core)).fw_cookie = __load_fw_to_memory((*(core)).pdev, ((*((*(core)).platform)).data).fwname);
            if (((*(core)).fw_cookie) <= ((0 as i32))) {
                {
                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: firmware download failed %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"fw_load\0".as_ptr()) as *const u8), (*(core)).fw_cookie) };
                    }
                }
                (*(core)).fw_cookie = (0 as i32);
                return ((12 as i32)).wrapping_neg();
            }
        }
        rc = protect_cp_mem(core);
        if (rc) != 0 {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: protect memory failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"fw_load\0".as_ptr()) as *const u8)) };
                }
            }
            break '__lbl_fail_protect_mem;
        }
        return rc;
    } // label: fail_protect_mem
    if ((*(core)).fw_cookie) != 0 {
        qcom_scm_pas_shutdown((((*(core)).fw_cookie) as u32));
    }
    (*(core)).fw_cookie = (0 as i32);
    return rc;
    0 as i32
}

// source line 211
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fw_unload(mut core: *mut msm_vidc_core) -> i32 {
    let mut ret: i32 = 0 as i32;
    if (!(((*(core)).fw_cookie) != 0)) {
        return ((22 as i32)).wrapping_neg();
    }
    {
        if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: unloading video firmware\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"fw_unload\0".as_ptr()) as *const u8)) };
        }
    }
    ret = qcom_scm_pas_shutdown((((*(core)).fw_cookie) as u32));
    if (ret) != 0 {
        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Firmware unload failed rc=%d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ret) };
        }
    }
    (*(core)).fw_cookie = (0 as i32);
    return ret;
}

// source line 228
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fw_suspend(mut core: *mut msm_vidc_core) -> i32 {
    return qcom_scm_set_remote_state((0 as u32), (0 as u32));
}

// source line 233
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fw_resume(mut core: *mut msm_vidc_core) -> i32 {
    return qcom_scm_set_remote_state((((1 as i32)) as u32), (0 as u32));
}

// source line 238
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fw_coredump(mut core: *mut msm_vidc_core) {
    let mut rc: i32 = (0 as i32);
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut res: resource = { let mut __init: resource = core::mem::zeroed();
__init.start = (0 as u64);
__init };
    let mut mem_phys: u64 = (0 as u64);
    let mut res_size: u64 = (0 as u64);
    let mut mem_va: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut data: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut dump: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut total_size: u64 = 0 as u64;
    pdev = (*(core)).pdev;
    node = of_parse_phandle(((((*(pdev)).dev).of_node) as *const device_node), ((b"memory-region\0".as_ptr()) as *const u8), (0 as i32));
    if (!(!(node).is_null())) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: DT error getting \"memory-region\" property\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"fw_coredump\0".as_ptr()) as *const u8)) };
            }
        }
        return;
    }
    rc = of_address_to_resource(node, (0 as i32), (((&raw mut (res))) as *mut resource));
    if (rc) != 0 {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: error %d while getting \"memory-region\" resource\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"fw_coredump\0".as_ptr()) as *const u8), rc) };
            }
        }
        return;
    }
    mem_phys = (res).start;
    res_size = resource_size((((((&raw mut (res))) as *mut resource)) as *const resource));
    mem_va = memremap(mem_phys, res_size, (((4 as i32)) as u64));
    if (!(!(mem_va).is_null())) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: unable to remap firmware memory\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"fw_coredump\0".as_ptr()) as *const u8)) };
            }
        }
        return;
    }
    total_size = ((((res_size).wrapping_add((3133440 as u64)))).wrapping_add((((4096 as i32)) as u64)));
    data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = vmalloc_noprof(total_size);
    {
    }
} else {
    _res = vmalloc_noprof(total_size);
}
_res } }) as *mut u8);
    if (!(!(data).is_null())) {
        memunmap(mem_va);
        return;
    }
    dump = data;
    memcpy(((data) as *mut core::ffi::c_void), ((mem_va) as *const core::ffi::c_void), res_size);
    memunmap(mem_va);
    { let __old = data; let __nv = __old.wrapping_offset((res_size) as isize); data = __nv; __nv };
    memcpy(((data) as *mut core::ffi::c_void), ((((*(core)).iface_q_table).align_virtual_addr) as *const core::ffi::c_void), (3133440 as u64));
    { let __old = data; let __nv = __old.wrapping_offset(((3133440 as u64)) as isize); data = __nv; __nv };
    memcpy(((data) as *mut core::ffi::c_void), ((((*(core)).sfr).align_virtual_addr) as *const core::ffi::c_void), (((4096 as i32)) as u64));
    dev_coredumpv((((&raw mut (*(pdev)).dev)) as *mut device), ((dump) as *mut core::ffi::c_void), total_size, (3264 as u32));
}

