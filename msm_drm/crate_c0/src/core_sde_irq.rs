// ===========================================================================
// LAYER 1: Module Core Logic — sde_irq
// Source: qcom/opensource/display-drivers/msm/sde/sde_irq.c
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
    pub static mut g_sde_irq_status: u32 = 0 as u32;
}
pub use __globals::g_sde_irq_status;

// source line 18
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_irq_update(mut msm_kms: *mut msm_kms, mut enable: bool) {
    let mut sde_kms: *mut sde_kms = { {
}
(((((((msm_kms) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_kms) };
    if (((!(!(msm_kms).is_null()))) || ((!(!(sde_kms).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid kms arguments\n\0".as_ptr()) as *const u8), ((b"sde_irq_update\0".as_ptr()) as *const u8), (23 as i32)) };
        return;
    }
    (*(sde_kms)).irq_enabled = enable;
    if enable {
        enable_irq((((*(sde_kms)).irq_num) as u32));
    } else {
        disable_irq((((*(sde_kms)).irq_num) as u32));
    }
}

// source line 35
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_irq(mut kms: *mut msm_kms) -> u32 {
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut interrupts: u32 = 0 as u32;
    let mut hwirq: u64 = 0 as u64;
    let mut mapping: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    '__lbl_error: {
        sde_kms = { {
}
(((((((kms) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_kms) };
        ((((*((*(sde_kms)).hw_intr)).ops).get_interrupt_sources).unwrap_unchecked())((*(sde_kms)).hw_intr, (((&raw mut (interrupts))) as *mut u32));
        g_sde_irq_status = interrupts;
        if (((((interrupts) as u64)) & ((1 as u64)))) != 0 {
            { let __old = interrupts; let __nv = (__old & ((((!((1 as u64)))) as u32))); interrupts = __nv; __nv };
            sde_core_irq(sde_kms);
        }
        '__kf_loop_1: while (interrupts) != 0 {
            hwirq = ((((fls(interrupts)).wrapping_sub((1 as i32)))) as u64);
            mapping = irq_find_mapping(((*(sde_kms)).irq_controller).domain, hwirq);
            if ((mapping) == ((0 as u32))) {
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_irq\0".as_ptr()) as *const u8), (65 as i32), ((-1i128) as i32), hwirq, (60333 as i32), (3235823343 as u32));
                break '__lbl_error;
            }
            rc = generic_handle_irq(mapping);
            if ((rc) < ((0 as i32))) {
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_irq\0".as_ptr()) as *const u8), (71 as i32), ((-1i128) as i32), hwirq, mapping, rc, (60333 as i32), (3235823343 as u32));
                break '__lbl_error;
            }
            { let __old = interrupts; let __nv = (__old & ((((!((((1 as i32)) << ((hwirq) as u32))))) as u32))); interrupts = __nv; __nv };
        }
        return (((1 as i32)) as u32);
    } // label: error
    return (0 as u32);
    0 as u32
}

// source line 85
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_irq_preinstall(mut kms: *mut msm_kms) {
    let mut sde_kms: *mut sde_kms = { {
}
(((((((kms) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_kms) };
    if (((!(!((*(sde_kms)).dev).is_null()))) || ((!(!((*((*(sde_kms)).dev)).dev).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] invalid device handles\n\0".as_ptr()) as *const u8), ((b"sde_irq_preinstall\0".as_ptr()) as *const u8), (90 as i32)) };
        return;
    }
    sde_core_irq_preinstall(sde_kms);
    (*(sde_kms)).irq_num = platform_get_irq({ {
}
((((((((*((*(sde_kms)).dev)).dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) }, (0 as u32));
    if (((*(sde_kms)).irq_num) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid irq number %d\n\0".as_ptr()) as *const u8), ((b"sde_irq_preinstall\0".as_ptr()) as *const u8), (100 as i32), (*(sde_kms)).irq_num) };
        return;
    }
    if (!((*(sde_kms)).irq_enabled)) {
        irq_set_status_flags((((*(sde_kms)).irq_num) as u32), (((4096 as i32)) as u64));
    }
}

// source line 109
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_irq_postinstall(mut kms: *mut msm_kms) -> i32 {
    let mut sde_kms: *mut sde_kms = { {
}
(((((((kms) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_kms) };
    let mut rc: i32 = 0 as i32;
    if (!(!(kms).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid parameters\n\0".as_ptr()) as *const u8), ((b"sde_irq_postinstall\0".as_ptr()) as *const u8), (115 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    rc = sde_core_irq_postinstall(sde_kms);
    return rc;
}

// source line 124
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_irq_uninstall(mut kms: *mut msm_kms) {
    let mut sde_kms: *mut sde_kms = { {
}
(((((((kms) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_kms) };
    if (!(!(kms).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid parameters\n\0".as_ptr()) as *const u8), ((b"sde_irq_uninstall\0".as_ptr()) as *const u8), (129 as i32)) };
        return;
    }
    sde_core_irq_uninstall(sde_kms);
    sde_core_irq_domain_fini(sde_kms);
}

