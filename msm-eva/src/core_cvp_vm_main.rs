// ===========================================================================
// LAYER 1: Module Core Logic — cvp_vm_main
// Source: qcom/opensource/eva-kernel/msm/eva/vm/cvp_vm_main.c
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
    pub static mut vm_ops: msm_cvp_vm_ops = unsafe { { let mut __init: msm_cvp_vm_ops = core::mem::zeroed();
__init.vm_start = Some(msm_cvp_vm_start);
__init.vm_init_reg_and_irq = Some(msm_cvp_vm_init_reg_and_irq);
__init } };
    #[unsafe(no_mangle)]
    pub static mut vm_manager: msm_cvp_vm_manager = unsafe { { let mut __init: msm_cvp_vm_manager = core::mem::zeroed();
__init.msgq_drv = (((&raw mut (cvp_ipc_msgq))) as *mut cvp_msgq_drv);
__init.vm_rm = (((&raw mut (cvp_vm_rm))) as *mut cvp_vm_resource);
__init.vm_ops = (((&raw mut (vm_ops))) as *mut msm_cvp_vm_ops);
__init } };
}
use __globals::vm_ops;
pub use __globals::vm_manager;

// source line 58
unsafe extern "C" fn msm_cvp_vm_start(mut core: *mut msm_cvp_core) -> i32 {
    if (((!(!(core).is_null()))) || ((!(!((*(core)).platform_data).is_null())))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: Invalid params %pK %pK\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_vm_start\0".as_ptr()) as *const u8), core, (if ((core) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_core))) { (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_platform_data) } else { (*(core)).platform_data })) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    (vm_manager).vm_id = (*((*(core)).platform_data)).vm_id;
    return (0 as i32);
}

// source line 71
unsafe extern "C" fn __check_core_registered(mut device: *mut iris_hfi_device, mut fw_addr: u64, mut reg_addr: *mut u8, mut reg_size: u32, mut irq: u64) -> i32 {
    let mut cvp_hal_data: *mut cvp_hal_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hal_data);
    if (!(!(device).is_null())) {
        {
            if (((msm_cvp_debug) & ((4 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: no device Registered\n\0".as_ptr()) as *const u8), get_debug_level_str((4 as i32))) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    cvp_hal_data = (*(device)).cvp_hal_data;
    if (!(!(cvp_hal_data).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if (((((((*(cvp_hal_data)).irq) as u64)) == (irq))) && (((((((((((((((((((fw_addr) >= ((*(cvp_hal_data)).firmware_base))) && (((fw_addr) < ((((*(cvp_hal_data)).firmware_base).wrapping_add((((10485760 as i32)) as u64)))))))) || ((((((*(cvp_hal_data)).firmware_base) >= (fw_addr))) && ((((*(cvp_hal_data)).firmware_base) < (((fw_addr).wrapping_add((((10485760 as i32)) as u64)))))))))) || (((((reg_addr) >= ((*(cvp_hal_data)).register_base))) && (((reg_addr) < (((*(cvp_hal_data)).register_base).wrapping_offset((reg_size) as isize)))))))) || ((((((*(cvp_hal_data)).register_base) >= (reg_addr))) && ((((*(cvp_hal_data)).register_base) < ((reg_addr).wrapping_offset((reg_size) as isize)))))))) || ((((((*(cvp_hal_data)).register_base) <= (reg_addr))) && (((((*(cvp_hal_data)).register_base).wrapping_offset((reg_size) as isize)) >= ((reg_addr).wrapping_offset((reg_size) as isize)))))))) || (((((reg_addr) <= ((*(cvp_hal_data)).register_base))) && ((((reg_addr).wrapping_offset((reg_size) as isize)) >= (((*(cvp_hal_data)).register_base).wrapping_offset((reg_size) as isize)))))))) || ((((((*(cvp_hal_data)).firmware_base) <= (fw_addr))) && ((((((*(cvp_hal_data)).firmware_base).wrapping_add((((10485760 as i32)) as u64)))) >= (((fw_addr).wrapping_add((((10485760 as i32)) as u64)))))))))) || (((((fw_addr) <= ((*(cvp_hal_data)).firmware_base))) && (((((fw_addr).wrapping_add((((10485760 as i32)) as u64)))) >= ((((*(cvp_hal_data)).firmware_base).wrapping_add((((10485760 as i32)) as u64))))))))))) {
        return (0 as i32);
    }
    {
        if (((msm_cvp_debug) & ((4 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: Device not registered\n\0".as_ptr()) as *const u8), get_debug_level_str((4 as i32))) };
                }
            }
        }
    }
    return ((22 as i32)).wrapping_neg();
}

// source line 113
unsafe extern "C" fn msm_cvp_vm_init_reg_and_irq(mut device: *mut iris_hfi_device, mut res: *mut msm_cvp_platform_resources) -> i32 {
    let mut hal: *mut cvp_hal_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hal_data);
    let mut rc: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_err_core_init: {
        '__lbl_error_irq_fail: {
            hal = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hal_data);
            rc = (0 as i32);
            if (((vm_manager).vm_id) == ((((2 as i32)) as u32))) {
                return (0 as i32);
            }
            rc = __check_core_registered(device, (*(res)).firmware_base, (((*(res)).register_base) as *mut u8), (*(res)).register_size, (((*(res)).irq) as u64));
            if (!((rc) != 0)) {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Core present/Already added\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                            }
                        }
                    }
                }
                rc = ((17 as i32)).wrapping_neg();
                break '__lbl_err_core_init;
            }
            hal = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((40u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((40u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut cvp_hal_data);
            if (!(!(hal).is_null())) {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to alloc\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                            }
                        }
                    }
                }
                rc = ((12 as i32)).wrapping_neg();
                break '__lbl_err_core_init;
            }
            (*(hal)).irq = (*(res)).irq;
            (*(hal)).irq_wd = (*(res)).irq_wd;
            (*(hal)).firmware_base = (*(res)).firmware_base;
            (*(hal)).register_base = ((devm_ioremap((((&raw mut (*((*(res)).pdev)).dev)) as *mut device), (*(res)).register_base, (((*(res)).register_size) as u64))) as *mut u8);
            (*(hal)).register_size = (*(res)).register_size;
            if (!(!((*(hal)).register_base).is_null())) {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: could not map reg addr %pa of size %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), (((&raw mut (*(res)).register_base)) as *mut u64), (*(res)).register_size) };
                            }
                        }
                    }
                }
                break '__lbl_error_irq_fail;
            }
            if ((*(res)).gcc_reg_base) != 0 {
                (*(hal)).gcc_reg_base = ((devm_ioremap((((&raw mut (*((*(res)).pdev)).dev)) as *mut device), (*(res)).gcc_reg_base, (((*(res)).gcc_reg_size) as u64))) as *mut u8);
                (*(hal)).gcc_reg_size = (*(res)).gcc_reg_size;
                if (!(!((*(hal)).gcc_reg_base).is_null())) {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: could not map gcc reg addr %pa of size %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), (((&raw mut (*(res)).gcc_reg_base)) as *mut u64), (*(res)).gcc_reg_size) };
                            }
                        }
                    }
                }
            }
            (*(device)).cvp_hal_data = hal;
            rc = request_threaded_irq((*(res)).irq, Some(cvp_hfi_isr), Some(iris_hfi_core_work_handler), (((4 as i32)) as u64), ((b"msm_cvp\0".as_ptr()) as *const u8), ((device) as *mut core::ffi::c_void));
            if core::hint::unlikely((rc) != 0) {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: request_irq failed rc: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_vm_init_reg_and_irq\0".as_ptr()) as *const u8), rc) };
                            }
                        }
                    }
                }
                break '__lbl_error_irq_fail;
            }
            rc = request_irq((*(res)).irq_wd, Some(iris_hfi_isr_wd), (((4 as i32)) as u64), ((b"msm_cvp\0".as_ptr()) as *const u8), ((device) as *mut core::ffi::c_void));
            if core::hint::unlikely((rc) != 0) {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: () :request_irq for WD failed\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                            }
                        }
                    }
                }
                break '__lbl_error_irq_fail;
            }
            disable_irq_nosync((*(res)).irq);
            {
                if (((msm_cvp_debug) & ((4 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016msm_cvp: %4s: firmware_base = %pa, register_base = %pa, register_size = %d\n\0".as_ptr()) as *const u8), get_debug_level_str((4 as i32)), (((&raw mut (*(res)).firmware_base)) as *mut u64), (((&raw mut (*(res)).register_base)) as *mut u64), (*(res)).register_size) };
                        }
                    }
                }
            }
            return rc;
        } // label: error_irq_fail
        kfree(((hal) as *const core::ffi::c_void));
    } // label: err_core_init
    return rc;
    0 as i32
}

