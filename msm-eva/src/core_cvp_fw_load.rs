// ===========================================================================
// LAYER 1: Module Core Logic — cvp_fw_load
// Source: qcom/opensource/eva-kernel/msm/eva/cvp_fw_load.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 27
unsafe extern "C" fn __load_fw_to_memory(mut pdev: *mut platform_device, mut fw_name: *const u8) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut firmware: *const firmware = (core::ptr::null_mut::<core::ffi::c_void>() as *const firmware);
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
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: Invalid inputs\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"__load_fw_to_memory\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        if ((strlen(fw_name)) >= ((((124 as i32)) as u64))) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: Invalid fw name\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"__load_fw_to_memory\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        scnprintf((((&raw mut (firmware_name))) as *mut u8), (128 as u64), ((b"%s.mbn\0".as_ptr()) as *const u8), fw_name);
        rc = of_property_read_u32(((((*(pdev)).dev).of_node) as *const device_node), ((b"pas-id\0".as_ptr()) as *const u8), (((((&raw mut (pas_id))) as *mut i32)) as *mut u32));
        if (rc) != 0 {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: error %d while reading DT for \"pas-id\"\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"__load_fw_to_memory\0".as_ptr()) as *const u8), rc) };
                        }
                    }
                }
            }
            break '__lbl_exit;
        }
        node = of_parse_phandle(((((*(pdev)).dev).of_node) as *const device_node), ((b"memory-region\0".as_ptr()) as *const u8), (0 as i32));
        if (!(!(node).is_null())) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: DT error getting \"memory-region\" property\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"__load_fw_to_memory\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        rc = of_address_to_resource(node, (0 as i32), (((&raw mut (res))) as *mut resource));
        if (rc) != 0 {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: error %d getting \"memory-region\" resource\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"__load_fw_to_memory\0".as_ptr()) as *const u8), rc) };
                        }
                    }
                }
            }
            break '__lbl_exit;
        }
        phys = (res).start;
        res_size = resource_size((((((&raw mut (res))) as *mut resource)) as *const resource));
        rc = request_firmware((((&raw mut (firmware))) as *mut *const firmware), (((((&raw mut (firmware_name))) as *mut u8)) as *const u8), (((&raw mut (*(pdev)).dev)) as *mut device));
        if (rc) != 0 {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: error %d requesting \"%s\"\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"__load_fw_to_memory\0".as_ptr()) as *const u8), rc, (((&raw mut (firmware_name))) as *mut u8)) };
                        }
                    }
                }
            }
            break '__lbl_exit;
        }
        fw_size = qcom_mdt_get_size(firmware);
        if ((((fw_size) < ((0 as i64)))) || (((res_size) < (((fw_size) as u64))))) {
            rc = ((22 as i32)).wrapping_neg();
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: Corrupted fw image. Alloc size: %lu, fw size: %ld\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"__load_fw_to_memory\0".as_ptr()) as *const u8), res_size, fw_size) };
                        }
                    }
                }
            }
            break '__lbl_exit;
        }
        virt = memremap(phys, res_size, (((4 as i32)) as u64));
        if (!(!(virt).is_null())) {
            rc = ((12 as i32)).wrapping_neg();
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: unable to remap firmware memory\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"__load_fw_to_memory\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
            }
            break '__lbl_exit;
        }
        rc = qcom_mdt_load((((&raw mut (*(pdev)).dev)) as *mut device), firmware, (((((&raw mut (firmware_name))) as *mut u8)) as *const u8), pas_id, virt, phys, res_size, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64));
        if (rc) != 0 {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: error %d loading \"%s\"\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"__load_fw_to_memory\0".as_ptr()) as *const u8), rc, (((&raw mut (firmware_name))) as *mut u8)) };
                        }
                    }
                }
            }
            break '__lbl_exit;
        }
        rc = qcom_scm_pas_auth_and_reset(((pas_id) as u32));
        if (rc) != 0 {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: error %d authenticating \"%s\"\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"__load_fw_to_memory\0".as_ptr()) as *const u8), rc, (((&raw mut (firmware_name))) as *mut u8)) };
                        }
                    }
                }
            }
            break '__lbl_exit;
        }
        rc = md_eva_dump(((b"evafwdata\0".as_ptr()) as *const u8), ((virt) as u64), phys, (((7340032 as i32)) as u64));
        if (rc) != 0 {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: error %d in dumping \"%s\"\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"__load_fw_to_memory\0".as_ptr()) as *const u8), rc, (((&raw mut (firmware_name))) as *mut u8)) };
                        }
                    }
                }
            }
        }
        memunmap(virt);
        release_firmware(firmware);
        {
            if (((msm_cvp_debug) & ((256 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: %s: firmware \"%s\" loaded successfully\n\0".as_ptr()) as *const u8), get_debug_level_str((256 as i32)), ((b"__load_fw_to_memory\0".as_ptr()) as *const u8), (((&raw mut (firmware_name))) as *mut u8)) };
                    }
                }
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

// source line 135
#[unsafe(no_mangle)]
pub unsafe extern "C" fn load_cvp_fw_impl(mut device: *mut iris_hfi_device) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(((((*(device)).resources).fw).cookie) != 0)) {
        (((*(device)).resources).fw).cookie = __load_fw_to_memory((*((*(device)).res)).pdev, (*((*(device)).res)).fw_name);
        if (((((*(device)).resources).fw).cookie) <= ((0 as i32))) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to download firmware\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                        }
                    }
                }
            }
            (((*(device)).resources).fw).cookie = (0 as i32);
            rc = ((12 as i32)).wrapping_neg();
        }
    }
    return rc;
}

// source line 152
#[unsafe(no_mangle)]
pub unsafe extern "C" fn unload_cvp_fw_impl(mut device: *mut iris_hfi_device) -> i32 {
    qcom_scm_pas_shutdown((((((*(device)).resources).fw).cookie) as u32));
    (((*(device)).resources).fw).cookie = (0 as i32);
    return (0 as i32);
}

