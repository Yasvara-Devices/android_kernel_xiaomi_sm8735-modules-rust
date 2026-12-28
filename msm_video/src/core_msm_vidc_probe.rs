// ===========================================================================
// LAYER 1: Module Core Logic — msm_vidc_probe
// Source: qcom/opensource/video-driver/driver/vidc/src/msm_vidc_probe.c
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
    pub static mut g_core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    pub static mut dev_attr_sku_version: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"sku_version\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(sku_version_show);
__init.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init } };
    pub static mut msm_vidc_core_attrs: [*mut attribute; 2] = unsafe { { let mut __init: [*mut attribute; 2] = core::mem::zeroed();
__init[0] = (((&raw mut (dev_attr_sku_version).attr)) as *mut attribute);
__init[1] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut attribute);
__init } };
    pub static mut msm_vidc_core_attr_group: attribute_group = unsafe { { let mut __init: attribute_group = core::mem::zeroed();
__init.attrs = (((&raw mut (msm_vidc_core_attrs))) as *mut *mut attribute);
__init } };
    #[unsafe(no_mangle)]
    #[used(compiler)]
    pub static msm_vidc_dt_match: [of_device_id; 19] = unsafe { { let mut __init: [of_device_id; 19] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 115u8;
__init[0].compatible[6] = 109u8;
__init[0].compatible[7] = 56u8;
__init[0].compatible[8] = 52u8;
__init[0].compatible[9] = 53u8;
__init[0].compatible[10] = 48u8;
__init[0].compatible[11] = 45u8;
__init[0].compatible[12] = 118u8;
__init[0].compatible[13] = 105u8;
__init[0].compatible[14] = 100u8;
__init[0].compatible[15] = 99u8;
__init[1].compatible[0] = 113u8;
__init[1].compatible[1] = 99u8;
__init[1].compatible[2] = 111u8;
__init[1].compatible[3] = 109u8;
__init[1].compatible[4] = 44u8;
__init[1].compatible[5] = 115u8;
__init[1].compatible[6] = 109u8;
__init[1].compatible[7] = 56u8;
__init[1].compatible[8] = 53u8;
__init[1].compatible[9] = 53u8;
__init[1].compatible[10] = 48u8;
__init[1].compatible[11] = 45u8;
__init[1].compatible[12] = 118u8;
__init[1].compatible[13] = 105u8;
__init[1].compatible[14] = 100u8;
__init[1].compatible[15] = 99u8;
__init[2].compatible[0] = 113u8;
__init[2].compatible[1] = 99u8;
__init[2].compatible[2] = 111u8;
__init[2].compatible[3] = 109u8;
__init[2].compatible[4] = 44u8;
__init[2].compatible[5] = 115u8;
__init[2].compatible[6] = 109u8;
__init[2].compatible[7] = 56u8;
__init[2].compatible[8] = 53u8;
__init[2].compatible[9] = 53u8;
__init[2].compatible[10] = 48u8;
__init[2].compatible[11] = 45u8;
__init[2].compatible[12] = 118u8;
__init[2].compatible[13] = 105u8;
__init[2].compatible[14] = 100u8;
__init[2].compatible[15] = 99u8;
__init[2].compatible[16] = 45u8;
__init[2].compatible[17] = 118u8;
__init[2].compatible[18] = 50u8;
__init[3].compatible[0] = 113u8;
__init[3].compatible[1] = 99u8;
__init[3].compatible[2] = 111u8;
__init[3].compatible[3] = 109u8;
__init[3].compatible[4] = 44u8;
__init[3].compatible[5] = 115u8;
__init[3].compatible[6] = 109u8;
__init[3].compatible[7] = 56u8;
__init[3].compatible[8] = 54u8;
__init[3].compatible[9] = 53u8;
__init[3].compatible[10] = 48u8;
__init[3].compatible[11] = 45u8;
__init[3].compatible[12] = 118u8;
__init[3].compatible[13] = 105u8;
__init[3].compatible[14] = 100u8;
__init[3].compatible[15] = 99u8;
__init[4].compatible[0] = 113u8;
__init[4].compatible[1] = 99u8;
__init[4].compatible[2] = 111u8;
__init[4].compatible[3] = 109u8;
__init[4].compatible[4] = 44u8;
__init[4].compatible[5] = 115u8;
__init[4].compatible[6] = 109u8;
__init[4].compatible[7] = 56u8;
__init[4].compatible[8] = 54u8;
__init[4].compatible[9] = 53u8;
__init[4].compatible[10] = 48u8;
__init[4].compatible[11] = 45u8;
__init[4].compatible[12] = 118u8;
__init[4].compatible[13] = 105u8;
__init[4].compatible[14] = 100u8;
__init[4].compatible[15] = 99u8;
__init[4].compatible[16] = 45u8;
__init[4].compatible[17] = 118u8;
__init[4].compatible[18] = 50u8;
__init[5].compatible[0] = 113u8;
__init[5].compatible[1] = 99u8;
__init[5].compatible[2] = 111u8;
__init[5].compatible[3] = 109u8;
__init[5].compatible[4] = 44u8;
__init[5].compatible[5] = 115u8;
__init[5].compatible[6] = 109u8;
__init[5].compatible[7] = 56u8;
__init[5].compatible[8] = 55u8;
__init[5].compatible[9] = 53u8;
__init[5].compatible[10] = 48u8;
__init[5].compatible[11] = 45u8;
__init[5].compatible[12] = 118u8;
__init[5].compatible[13] = 105u8;
__init[5].compatible[14] = 100u8;
__init[5].compatible[15] = 99u8;
__init[6].compatible[0] = 113u8;
__init[6].compatible[1] = 99u8;
__init[6].compatible[2] = 111u8;
__init[6].compatible[3] = 109u8;
__init[6].compatible[4] = 44u8;
__init[6].compatible[5] = 115u8;
__init[6].compatible[6] = 109u8;
__init[6].compatible[7] = 56u8;
__init[6].compatible[8] = 55u8;
__init[6].compatible[9] = 53u8;
__init[6].compatible[10] = 48u8;
__init[6].compatible[11] = 45u8;
__init[6].compatible[12] = 118u8;
__init[6].compatible[13] = 105u8;
__init[6].compatible[14] = 100u8;
__init[6].compatible[15] = 99u8;
__init[6].compatible[16] = 45u8;
__init[6].compatible[17] = 118u8;
__init[6].compatible[18] = 50u8;
__init[7].compatible[0] = 113u8;
__init[7].compatible[1] = 99u8;
__init[7].compatible[2] = 111u8;
__init[7].compatible[3] = 109u8;
__init[7].compatible[4] = 44u8;
__init[7].compatible[5] = 115u8;
__init[7].compatible[6] = 109u8;
__init[7].compatible[7] = 56u8;
__init[7].compatible[8] = 55u8;
__init[7].compatible[9] = 53u8;
__init[7].compatible[10] = 48u8;
__init[7].compatible[11] = 45u8;
__init[7].compatible[12] = 118u8;
__init[7].compatible[13] = 105u8;
__init[7].compatible[14] = 100u8;
__init[7].compatible[15] = 99u8;
__init[7].compatible[16] = 45u8;
__init[7].compatible[17] = 118u8;
__init[7].compatible[18] = 51u8;
__init[8].compatible[0] = 113u8;
__init[8].compatible[1] = 99u8;
__init[8].compatible[2] = 111u8;
__init[8].compatible[3] = 109u8;
__init[8].compatible[4] = 44u8;
__init[8].compatible[5] = 99u8;
__init[8].compatible[6] = 108u8;
__init[8].compatible[7] = 105u8;
__init[8].compatible[8] = 102u8;
__init[8].compatible[9] = 102u8;
__init[8].compatible[10] = 115u8;
__init[8].compatible[11] = 45u8;
__init[8].compatible[12] = 118u8;
__init[8].compatible[13] = 105u8;
__init[8].compatible[14] = 100u8;
__init[8].compatible[15] = 99u8;
__init[9].compatible[0] = 113u8;
__init[9].compatible[1] = 99u8;
__init[9].compatible[2] = 111u8;
__init[9].compatible[3] = 109u8;
__init[9].compatible[4] = 44u8;
__init[9].compatible[5] = 118u8;
__init[9].compatible[6] = 111u8;
__init[9].compatible[7] = 108u8;
__init[9].compatible[8] = 99u8;
__init[9].compatible[9] = 97u8;
__init[9].compatible[10] = 110u8;
__init[9].compatible[11] = 111u8;
__init[9].compatible[12] = 45u8;
__init[9].compatible[13] = 118u8;
__init[9].compatible[14] = 105u8;
__init[9].compatible[15] = 100u8;
__init[9].compatible[16] = 99u8;
__init[10].compatible[0] = 113u8;
__init[10].compatible[1] = 99u8;
__init[10].compatible[2] = 111u8;
__init[10].compatible[3] = 109u8;
__init[10].compatible[4] = 44u8;
__init[10].compatible[5] = 116u8;
__init[10].compatible[6] = 117u8;
__init[10].compatible[7] = 110u8;
__init[10].compatible[8] = 97u8;
__init[10].compatible[9] = 45u8;
__init[10].compatible[10] = 118u8;
__init[10].compatible[11] = 105u8;
__init[10].compatible[12] = 100u8;
__init[10].compatible[13] = 99u8;
__init[11].compatible[0] = 113u8;
__init[11].compatible[1] = 99u8;
__init[11].compatible[2] = 111u8;
__init[11].compatible[3] = 109u8;
__init[11].compatible[4] = 44u8;
__init[11].compatible[5] = 107u8;
__init[11].compatible[6] = 101u8;
__init[11].compatible[7] = 114u8;
__init[11].compatible[8] = 97u8;
__init[11].compatible[9] = 45u8;
__init[11].compatible[10] = 118u8;
__init[11].compatible[11] = 105u8;
__init[11].compatible[12] = 100u8;
__init[11].compatible[13] = 99u8;
__init[12].compatible[0] = 113u8;
__init[12].compatible[1] = 99u8;
__init[12].compatible[2] = 111u8;
__init[12].compatible[3] = 109u8;
__init[12].compatible[4] = 44u8;
__init[12].compatible[5] = 107u8;
__init[12].compatible[6] = 101u8;
__init[12].compatible[7] = 114u8;
__init[12].compatible[8] = 97u8;
__init[12].compatible[9] = 45u8;
__init[12].compatible[10] = 118u8;
__init[12].compatible[11] = 105u8;
__init[12].compatible[12] = 100u8;
__init[12].compatible[13] = 99u8;
__init[12].compatible[14] = 45u8;
__init[12].compatible[15] = 118u8;
__init[12].compatible[16] = 50u8;
__init[13].compatible[0] = 113u8;
__init[13].compatible[1] = 99u8;
__init[13].compatible[2] = 111u8;
__init[13].compatible[3] = 109u8;
__init[13].compatible[4] = 44u8;
__init[13].compatible[5] = 118u8;
__init[13].compatible[6] = 105u8;
__init[13].compatible[7] = 100u8;
__init[13].compatible[8] = 99u8;
__init[13].compatible[9] = 44u8;
__init[13].compatible[10] = 99u8;
__init[13].compatible[11] = 98u8;
__init[13].compatible[12] = 45u8;
__init[13].compatible[13] = 110u8;
__init[13].compatible[14] = 115u8;
__init[13].compatible[15] = 45u8;
__init[13].compatible[16] = 112u8;
__init[13].compatible[17] = 120u8;
__init[13].compatible[18] = 108u8;
__init[14].compatible[0] = 113u8;
__init[14].compatible[1] = 99u8;
__init[14].compatible[2] = 111u8;
__init[14].compatible[3] = 109u8;
__init[14].compatible[4] = 44u8;
__init[14].compatible[5] = 118u8;
__init[14].compatible[6] = 105u8;
__init[14].compatible[7] = 100u8;
__init[14].compatible[8] = 99u8;
__init[14].compatible[9] = 44u8;
__init[14].compatible[10] = 99u8;
__init[14].compatible[11] = 98u8;
__init[14].compatible[12] = 45u8;
__init[14].compatible[13] = 110u8;
__init[14].compatible[14] = 115u8;
__init[15].compatible[0] = 113u8;
__init[15].compatible[1] = 99u8;
__init[15].compatible[2] = 111u8;
__init[15].compatible[3] = 109u8;
__init[15].compatible[4] = 44u8;
__init[15].compatible[5] = 118u8;
__init[15].compatible[6] = 105u8;
__init[15].compatible[7] = 100u8;
__init[15].compatible[8] = 99u8;
__init[15].compatible[9] = 44u8;
__init[15].compatible[10] = 99u8;
__init[15].compatible[11] = 98u8;
__init[15].compatible[12] = 45u8;
__init[15].compatible[13] = 115u8;
__init[15].compatible[14] = 101u8;
__init[15].compatible[15] = 99u8;
__init[15].compatible[16] = 45u8;
__init[15].compatible[17] = 110u8;
__init[15].compatible[18] = 111u8;
__init[15].compatible[19] = 110u8;
__init[15].compatible[20] = 45u8;
__init[15].compatible[21] = 112u8;
__init[15].compatible[22] = 120u8;
__init[15].compatible[23] = 108u8;
__init[16].compatible[0] = 113u8;
__init[16].compatible[1] = 99u8;
__init[16].compatible[2] = 111u8;
__init[16].compatible[3] = 109u8;
__init[16].compatible[4] = 44u8;
__init[16].compatible[5] = 118u8;
__init[16].compatible[6] = 105u8;
__init[16].compatible[7] = 100u8;
__init[16].compatible[8] = 99u8;
__init[16].compatible[9] = 44u8;
__init[16].compatible[10] = 99u8;
__init[16].compatible[11] = 98u8;
__init[16].compatible[12] = 45u8;
__init[16].compatible[13] = 115u8;
__init[16].compatible[14] = 101u8;
__init[16].compatible[15] = 99u8;
__init[16].compatible[16] = 45u8;
__init[16].compatible[17] = 98u8;
__init[16].compatible[18] = 105u8;
__init[16].compatible[19] = 116u8;
__init[16].compatible[20] = 115u8;
__init[16].compatible[21] = 116u8;
__init[16].compatible[22] = 114u8;
__init[16].compatible[23] = 101u8;
__init[16].compatible[24] = 97u8;
__init[16].compatible[25] = 109u8;
__init[17].compatible[0] = 113u8;
__init[17].compatible[1] = 99u8;
__init[17].compatible[2] = 111u8;
__init[17].compatible[3] = 109u8;
__init[17].compatible[4] = 44u8;
__init[17].compatible[5] = 118u8;
__init[17].compatible[6] = 105u8;
__init[17].compatible[7] = 100u8;
__init[17].compatible[8] = 99u8;
__init[17].compatible[9] = 44u8;
__init[17].compatible[10] = 99u8;
__init[17].compatible[11] = 98u8;
__init[17].compatible[12] = 45u8;
__init[17].compatible[13] = 115u8;
__init[17].compatible[14] = 101u8;
__init[17].compatible[15] = 99u8;
__init[17].compatible[16] = 45u8;
__init[17].compatible[17] = 112u8;
__init[17].compatible[18] = 120u8;
__init[17].compatible[19] = 108u8;
__init } };
    pub static msm_vidc_component_ops: component_ops = unsafe { { let mut __init: component_ops = core::mem::zeroed();
__init.bind = Some(msm_vidc_component_bind);
__init.unbind = Some(msm_vidc_component_unbind);
__init } };
    pub static msm_vidc_component_master_ops: component_master_ops = unsafe { { let mut __init: component_master_ops = core::mem::zeroed();
__init.bind = Some(msm_vidc_component_master_bind);
__init.unbind = Some(msm_vidc_component_master_unbind);
__init } };
    pub static msm_vidc_pm_ops: dev_pm_ops = unsafe { { let mut __init: dev_pm_ops = core::mem::zeroed();
__init.suspend = Some(msm_vidc_pm_suspend);
__init.resume = Some(msm_vidc_pm_resume);
__init.freeze = Some(msm_vidc_pm_suspend);
__init.thaw = Some(msm_vidc_pm_resume);
__init.poweroff = Some(msm_vidc_pm_suspend);
__init.restore = Some(msm_vidc_pm_resume);
__init } };
    #[unsafe(no_mangle)]
    pub static mut msm_vidc_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.probe = Some(msm_vidc_probe);
__init.remove = Some(msm_vidc_remove);
__init.driver.name = ((b"msm_vidc_v4l2\0".as_ptr()) as *const u8);
__init.driver.of_match_table = (((&raw const (msm_vidc_dt_match))) as *const of_device_id);
__init.driver.pm = (((&raw const (msm_vidc_pm_ops))) as *const dev_pm_ops);
__init.driver.probe_type = (((1 as i32)) as u32);
__init } };
}
pub use __globals::g_core;
use __globals::dev_attr_sku_version;
use __globals::msm_vidc_core_attrs;
use __globals::msm_vidc_core_attr_group;
use __globals::msm_vidc_dt_match;
use __globals::msm_vidc_component_ops;
use __globals::msm_vidc_component_master_ops;
use __globals::msm_vidc_pm_ops;
pub use __globals::msm_vidc_driver;

core::arch::global_asm!(".globl __mod_device_table__kmod_msm_video__of__msm_vidc_dt_match\n.set __mod_device_table__kmod_msm_video__of__msm_vidc_dt_match, msm_vidc_dt_match\n.type __mod_device_table__kmod_msm_video__of__msm_vidc_dt_match, %object\n.size __mod_device_table__kmod_msm_video__of__msm_vidc_dt_match, 3800");
core::arch::global_asm!(".globl init_module\n.set init_module, msm_vidc_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, msm_vidc_exit");

// source line 38
#[inline(always)]
unsafe extern "C" fn is_video_device(mut dev: *mut device) -> bool {
    return (!((!((((((((((((((((((((((((((of_device_is_compatible((((*(dev)).of_node) as *const device_node), ((b"qcom,sm8450-vidc\0".as_ptr()) as *const u8))) != 0) || ((of_device_is_compatible((((*(dev)).of_node) as *const device_node), ((b"qcom,sm8550-vidc\0".as_ptr()) as *const u8))) != 0))) || ((of_device_is_compatible((((*(dev)).of_node) as *const device_node), ((b"qcom,sm8550-vidc-v2\0".as_ptr()) as *const u8))) != 0))) || ((of_device_is_compatible((((*(dev)).of_node) as *const device_node), ((b"qcom,sm8650-vidc\0".as_ptr()) as *const u8))) != 0))) || ((of_device_is_compatible((((*(dev)).of_node) as *const device_node), ((b"qcom,sm8650-vidc-v2\0".as_ptr()) as *const u8))) != 0))) || ((of_device_is_compatible((((*(dev)).of_node) as *const device_node), ((b"qcom,cliffs-vidc\0".as_ptr()) as *const u8))) != 0))) || ((of_device_is_compatible((((*(dev)).of_node) as *const device_node), ((b"qcom,volcano-vidc\0".as_ptr()) as *const u8))) != 0))) || ((of_device_is_compatible((((*(dev)).of_node) as *const device_node), ((b"qcom,sm8750-vidc\0".as_ptr()) as *const u8))) != 0))) || ((of_device_is_compatible((((*(dev)).of_node) as *const device_node), ((b"qcom,sm8750-vidc-v2\0".as_ptr()) as *const u8))) != 0))) || ((of_device_is_compatible((((*(dev)).of_node) as *const device_node), ((b"qcom,sm8750-vidc-v3\0".as_ptr()) as *const u8))) != 0))) || ((of_device_is_compatible((((*(dev)).of_node) as *const device_node), ((b"qcom,tuna-vidc\0".as_ptr()) as *const u8))) != 0))) || ((of_device_is_compatible((((*(dev)).of_node) as *const device_node), ((b"qcom,kera-vidc\0".as_ptr()) as *const u8))) != 0))) || ((of_device_is_compatible((((*(dev)).of_node) as *const device_node), ((b"qcom,kera-vidc-v2\0".as_ptr()) as *const u8))) != 0))))));
}

// source line 55
#[inline(always)]
unsafe extern "C" fn is_video_context_bank_device_node(mut of_node: *mut device_node) -> bool {
    return (!((!((((((((((of_device_is_compatible(((of_node) as *const device_node), ((b"qcom,vidc,cb-sec-pxl\0".as_ptr()) as *const u8))) != 0) || ((of_device_is_compatible(((of_node) as *const device_node), ((b"qcom,vidc,cb-sec-bitstream\0".as_ptr()) as *const u8))) != 0))) || ((of_device_is_compatible(((of_node) as *const device_node), ((b"qcom,vidc,cb-sec-non-pxl\0".as_ptr()) as *const u8))) != 0))) || ((of_device_is_compatible(((of_node) as *const device_node), ((b"qcom,vidc,cb-ns\0".as_ptr()) as *const u8))) != 0))) || ((of_device_is_compatible(((of_node) as *const device_node), ((b"qcom,vidc,cb-ns-pxl\0".as_ptr()) as *const u8))) != 0))))));
}

// source line 64
#[inline(always)]
unsafe extern "C" fn is_video_context_bank_device(mut dev: *mut device) -> bool {
    return is_video_context_bank_device_node((*(dev)).of_node);
}

// source line 69
unsafe extern "C" fn msm_vidc_init_resources(mut core: *mut msm_vidc_core) -> i32 {
    let mut rc: i32 = (0 as i32);
    rc = (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).init).is_some())) { (((*((*(core)).res_ops)).init).unwrap_unchecked())(core) } else { (0 as i32) });
    if (rc) != 0 {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: Failed to init resources: %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_init_resources\0".as_ptr()) as *const u8), rc) };
            }
        }
        return rc;
    }
    return (0 as i32);
}

// source line 82
unsafe extern "C" fn sku_version_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    if (((!(!(dev).is_null()))) || ((!(!((*(dev)).driver).is_null())))) {
        return (0 as i64);
    }
    core = ((dev_get_drvdata(((dev) as *const device))) as *mut msm_vidc_core);
    if (((!(!(core).is_null()))) || ((!(!((*(core)).platform).is_null())))) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid core\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"sku_version_show\0".as_ptr()) as *const u8)) };
            }
        }
        return (0 as i64);
    }
    return ((scnprintf(buf, (4096 as u64), ((b"%d\0".as_ptr()) as *const u8), ((*((*(core)).platform)).data).sku_version)) as i64);
}

// source line 138
unsafe extern "C" fn msm_vidc_release_video_device(mut vdev: *mut video_device) {
    {
        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s:\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_release_video_device\0".as_ptr()) as *const u8)) };
        }
    }
}

// source line 143
unsafe extern "C" fn msm_vidc_unregister_video_device(mut core: *mut msm_vidc_core, mut r#type: u32) {
    let mut index: i32 = 0 as i32;
    {
        if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: domain %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_unregister_video_device\0".as_ptr()) as *const u8), r#type) };
        }
    }
    if ((r#type) == ((((2 as i32)) as u32))) {
        index = (0 as i32);
    } else {
        if ((r#type) == ((((1 as i32)) as u32))) {
            index = (1 as i32);
        } else {
            return;
        }
    }
    v4l2_m2m_unregister_media_controller(((*((((&raw mut (*(core)).vdev)) as *mut msm_video_device)).wrapping_offset((index) as isize))).m2m_dev);
    v4l2_m2m_release(((*((((&raw mut (*(core)).vdev)) as *mut msm_video_device)).wrapping_offset((index) as isize))).m2m_dev);
    video_set_drvdata((((&raw mut ((*((((&raw mut (*(core)).vdev)) as *mut msm_video_device)).wrapping_offset((index) as isize))).vdev)) as *mut video_device), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    video_unregister_device((((&raw mut ((*((((&raw mut (*(core)).vdev)) as *mut msm_video_device)).wrapping_offset((index) as isize))).vdev)) as *mut video_device));
}

// source line 168
unsafe extern "C" fn msm_vidc_register_video_device(mut core: *mut msm_vidc_core, mut r#type: u32, mut nr: i32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut index: i32 = 0 as i32;
    let mut media_index: i32 = 0 as i32;
    '__lbl_video_reg_failed: {
        '__lbl_m2m_init_failed: {
            '__lbl_m2m_mc_failed: {
                rc = (0 as i32);
                {
                    if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: domain %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_register_video_device\0".as_ptr()) as *const u8), r#type) };
                    }
                }
                if ((r#type) == ((((2 as i32)) as u32))) {
                    index = (0 as i32);
                    media_index = (16392 as i32);
                } else {
                    if ((r#type) == ((((1 as i32)) as u32))) {
                        index = (1 as i32);
                        media_index = (16391 as i32);
                    } else {
                        return ((22 as i32)).wrapping_neg();
                    }
                }
                (((*((((&raw mut (*(core)).vdev)) as *mut msm_video_device)).wrapping_offset((index) as isize))).vdev).release = Some(msm_vidc_release_video_device);
                (((*((((&raw mut (*(core)).vdev)) as *mut msm_video_device)).wrapping_offset((index) as isize))).vdev).fops = (((*(core)).v4l2_file_ops) as *const v4l2_file_operations);
                if ((r#type) == ((((2 as i32)) as u32))) {
                    (((*((((&raw mut (*(core)).vdev)) as *mut msm_video_device)).wrapping_offset((index) as isize))).vdev).ioctl_ops = (((*(core)).v4l2_ioctl_ops_dec) as *const v4l2_ioctl_ops);
                } else {
                    (((*((((&raw mut (*(core)).vdev)) as *mut msm_video_device)).wrapping_offset((index) as isize))).vdev).ioctl_ops = (((*(core)).v4l2_ioctl_ops_enc) as *const v4l2_ioctl_ops);
                }
                (((*((((&raw mut (*(core)).vdev)) as *mut msm_video_device)).wrapping_offset((index) as isize))).vdev).vfl_dir = (((2 as i32)) as u32);
                ((*((((&raw mut (*(core)).vdev)) as *mut msm_video_device)).wrapping_offset((index) as isize))).r#type = r#type;
                (((*((((&raw mut (*(core)).vdev)) as *mut msm_video_device)).wrapping_offset((index) as isize))).vdev).v4l2_dev = (((&raw mut (*(core)).v4l2_dev)) as *mut v4l2_device);
                (((*((((&raw mut (*(core)).vdev)) as *mut msm_video_device)).wrapping_offset((index) as isize))).vdev).device_caps = ((((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((41 as i32)) as isize))).value) as u32);
                rc = video_register_device((((&raw mut ((*((((&raw mut (*(core)).vdev)) as *mut msm_video_device)).wrapping_offset((index) as isize))).vdev)) as *mut video_device), (0 as u32), nr);
                if (rc) != 0 {
                    {
                        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Failed to register the video device\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8)) };
                        }
                    }
                    return rc;
                }
                video_set_drvdata((((&raw mut ((*((((&raw mut (*(core)).vdev)) as *mut msm_video_device)).wrapping_offset((index) as isize))).vdev)) as *mut video_device), ((core) as *mut core::ffi::c_void));
                if (rc) != 0 {
                    {
                        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Failed to create video device file\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8)) };
                        }
                    }
                    break '__lbl_video_reg_failed;
                }
                ((*((((&raw mut (*(core)).vdev)) as *mut msm_video_device)).wrapping_offset((index) as isize))).m2m_dev = v4l2_m2m_init((((*(core)).v4l2_m2m_ops) as *const v4l2_m2m_ops));
                if __kforge_is_err(((((*((((&raw mut (*(core)).vdev)) as *mut msm_video_device)).wrapping_offset((index) as isize))).m2m_dev) as *const core::ffi::c_void)) {
                    {
                        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Failed to initialize V4L2 M2M device\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8)) };
                        }
                    }
                    rc = ((__kforge_ptr_err(((((*((((&raw mut (*(core)).vdev)) as *mut msm_video_device)).wrapping_offset((index) as isize))).m2m_dev) as *const core::ffi::c_void))) as i32);
                    break '__lbl_m2m_init_failed;
                }
                rc = v4l2_m2m_register_media_controller(((*((((&raw mut (*(core)).vdev)) as *mut msm_video_device)).wrapping_offset((index) as isize))).m2m_dev, (((&raw mut ((*((((&raw mut (*(core)).vdev)) as *mut msm_video_device)).wrapping_offset((index) as isize))).vdev)) as *mut video_device), media_index);
                if (rc) != 0 {
                    {
                        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: m2m_dev controller register failed for session type %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_register_video_device\0".as_ptr()) as *const u8), index) };
                        }
                    }
                    break '__lbl_m2m_mc_failed;
                }
                return (0 as i32);
            } // label: m2m_mc_failed
            v4l2_m2m_release(((*((((&raw mut (*(core)).vdev)) as *mut msm_video_device)).wrapping_offset((index) as isize))).m2m_dev);
        } // label: m2m_init_failed
    } // label: video_reg_failed
    video_unregister_device((((&raw mut ((*((((&raw mut (*(core)).vdev)) as *mut msm_video_device)).wrapping_offset((index) as isize))).vdev)) as *mut video_device));
    return rc;
    0 as i32
}

// source line 237
unsafe extern "C" fn msm_vidc_initialize_media(mut core: *mut msm_vidc_core) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut nr: i32 = 0 as i32;
    '__lbl_dec_reg_failed: {
        '__lbl_enc_reg_failed: {
            '__lbl_media_reg_failed: {
                rc = (0 as i32);
                nr = (32 as i32);
                rc = v4l2_device_register((((&raw mut (*((*(core)).pdev)).dev)) as *mut device), (((&raw mut (*(core)).v4l2_dev)) as *mut v4l2_device));
                if (rc) != 0 {
                    {
                        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Failed to register v4l2 device\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8)) };
                        }
                    }
                    return ((22 as i32)).wrapping_neg();
                }
                ((*(core)).media_dev).dev = (((&raw mut (*((*(core)).pdev)).dev)) as *mut device);
                sized_strscpy((((&raw mut ((*(core)).media_dev).model)) as *mut u8), ((b"msm_vidc_media\0".as_ptr()) as *const u8), (32 as u64));
                media_device_init((((&raw mut (*(core)).media_dev)) as *mut media_device));
                ((*(core)).media_dev).ops = (((*(core)).media_device_ops) as *const media_device_ops);
                ((*(core)).v4l2_dev).mdev = (((&raw mut (*(core)).media_dev)) as *mut media_device);
                rc = msm_vidc_register_video_device(core, (((2 as i32)) as u32), nr);
                if (rc) != 0 {
                    {
                        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Failed to register video decoder\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8)) };
                        }
                    }
                    break '__lbl_dec_reg_failed;
                }
                rc = msm_vidc_register_video_device(core, (((1 as i32)) as u32), ((nr).wrapping_add((1 as i32))));
                if (rc) != 0 {
                    {
                        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Failed to register video encoder\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8)) };
                        }
                    }
                    break '__lbl_enc_reg_failed;
                }
                rc = __media_device_register((((&raw mut (*(core)).media_dev)) as *mut media_device), (((&raw mut (__this_module))) as *mut module));
                if (rc) != 0 {
                    {
                        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: media_device_register failed with %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_initialize_media\0".as_ptr()) as *const u8), rc) };
                        }
                    }
                    break '__lbl_media_reg_failed;
                }
                return rc;
            } // label: media_reg_failed
            msm_vidc_unregister_video_device(core, (((1 as i32)) as u32));
        } // label: enc_reg_failed
        msm_vidc_unregister_video_device(core, (((2 as i32)) as u32));
    } // label: dec_reg_failed
    media_device_cleanup((((&raw mut (*(core)).media_dev)) as *mut media_device));
    v4l2_device_unregister((((&raw mut (*(core)).v4l2_dev)) as *mut v4l2_device));
    return rc;
    0 as i32
}

// source line 292
unsafe extern "C" fn msm_vidc_deinitialize_media(mut core: *mut msm_vidc_core) -> i32 {
    let mut rc: i32 = (0 as i32);
    media_device_unregister((((&raw mut (*(core)).media_dev)) as *mut media_device));
    msm_vidc_unregister_video_device(core, (((1 as i32)) as u32));
    msm_vidc_unregister_video_device(core, (((2 as i32)) as u32));
    media_device_cleanup((((&raw mut (*(core)).media_dev)) as *mut media_device));
    v4l2_device_unregister((((&raw mut (*(core)).v4l2_dev)) as *mut v4l2_device));
    return rc;
}

// source line 310
unsafe extern "C" fn msm_vidc_check_mmrm_support(mut core: *mut msm_vidc_core) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_exit: {
        rc = (0 as i32);
        if (!(is_mmrm_supported(core))) {
            break '__lbl_exit;
        }
        if (!(mmrm_client_check_scaling_supported((0 as u32), (0 as u32)))) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: MMRM not supported\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_check_mmrm_support\0".as_ptr()) as *const u8)) };
                }
            }
            ((*((*(core)).platform)).data).supports_mmrm = ((0 as i32)) != 0;
        }
    } // label: exit
    {
        if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_check_mmrm_support\0".as_ptr()) as *const u8), ((is_mmrm_supported(core)) as i32)) };
        }
    }
    return rc;
    0 as i32
}

// source line 335
unsafe extern "C" fn msm_vidc_deinitialize_core(mut core: *mut msm_vidc_core) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!(core).is_null())) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_deinitialize_core\0".as_ptr()) as *const u8)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s()\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_deinitialize_core\0".as_ptr()) as *const u8)) };
        }
    }
    mutex_destroy((((&raw mut (*(core)).lock)) as *mut mutex));
    msm_vidc_update_core_state(core, (0 as u32), ((b"msm_vidc_deinitialize_core\0".as_ptr()) as *const u8));
    if !((*(core)).batch_workq).is_null() {
        destroy_workqueue((*(core)).batch_workq);
    }
    if !((*(core)).pm_workq).is_null() {
        destroy_workqueue((*(core)).pm_workq);
    }
    (*(core)).batch_workq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    (*(core)).pm_workq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    return rc;
}

// source line 360
unsafe extern "C" fn msm_vidc_initialize_core(mut core: *mut msm_vidc_core) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut _res: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__3: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__4: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__5: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_exit: {
        rc = (0 as i32);
        {
            if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s()\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_initialize_core\0".as_ptr()) as *const u8)) };
            }
        }
        msm_vidc_update_core_state(core, (0 as u32), ((b"msm_vidc_initialize_core\0".as_ptr()) as *const u8));
        (*(core)).pm_workq = { { let mut _res: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = alloc_workqueue_noprof(((b"%s\0".as_ptr()) as *const u8), (((393226 as i32)) as u32), (1 as i32), ((b"pm_workq\0".as_ptr()) as *mut u8));
    {
    }
} else {
    _res = alloc_workqueue_noprof(((b"%s\0".as_ptr()) as *const u8), (((393226 as i32)) as u32), (1 as i32), ((b"pm_workq\0".as_ptr()) as *mut u8));
}
_res } };
        if (!(!((*(core)).pm_workq).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: create pm workq failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_initialize_core\0".as_ptr()) as *const u8)) };
                }
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        (*(core)).batch_workq = { { let mut _res__1: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = alloc_workqueue_noprof(((b"%s\0".as_ptr()) as *const u8), (((393226 as i32)) as u32), (1 as i32), ((b"batch_workq\0".as_ptr()) as *mut u8));
    {
    }
} else {
    _res__1 = alloc_workqueue_noprof(((b"%s\0".as_ptr()) as *const u8), (((393226 as i32)) as u32), (1 as i32), ((b"batch_workq\0".as_ptr()) as *mut u8));
}
_res__1 } };
        if (!(!((*(core)).batch_workq).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: create batch workq failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_initialize_core\0".as_ptr()) as *const u8)) };
                }
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        (*(core)).packet_size = (((4096 as i32)) as u32);
        (*(core)).packet = ((devm_kzalloc((((&raw mut (*((*(core)).pdev)).dev)) as *mut device), (((*(core)).packet_size) as u64), (3264 as u32))) as *mut u8);
        if (!(!((*(core)).packet).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: failed to alloc core packet\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_initialize_core\0".as_ptr()) as *const u8)) };
                }
            }
            rc = ((12 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        (*(core)).response_packet = ((devm_kzalloc((((&raw mut (*((*(core)).pdev)).dev)) as *mut device), (((*(core)).packet_size) as u64), (3264 as u32))) as *mut u8);
        if (!(!((*(core)).packet).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: failed to alloc core response packet\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_initialize_core\0".as_ptr()) as *const u8)) };
                }
            }
            rc = ((12 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        {
            __mutex_init((((&raw mut (*(core)).lock)) as *mut mutex), ((b"&core->lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
        }
        INIT_LIST_HEAD((((&raw mut (*(core)).instances)) as *mut list_head));
        INIT_LIST_HEAD((((&raw mut (*(core)).dangling_instances)) as *mut list_head));
        {
            {
                {
                    __init_work((((&raw mut (*((((&raw mut (*(core)).pm_work)) as *mut delayed_work))).work)) as *mut work_struct), (0 as i32));
                    (*((((&raw mut (*((((&raw mut (*(core)).pm_work)) as *mut delayed_work))).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                    INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*((((&raw mut (*(core)).pm_work)) as *mut delayed_work))).work)) as *mut work_struct))).entry)) as *mut list_head));
                    (*((((&raw mut (*((((&raw mut (*(core)).pm_work)) as *mut delayed_work))).work)) as *mut work_struct))).func = Some(venus_hfi_pm_work_handler);
                }
            }
            timer_init_key((((&raw mut (*((((&raw mut (*(core)).pm_work)) as *mut delayed_work))).timer)) as *mut timer_list), Some(delayed_work_timer_fn), (((2097152 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
        }
        {
            {
                {
                    __init_work((((&raw mut (*((((&raw mut (*(core)).fw_unload_work)) as *mut delayed_work))).work)) as *mut work_struct), (0 as i32));
                    (*((((&raw mut (*((((&raw mut (*(core)).fw_unload_work)) as *mut delayed_work))).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                    INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*((((&raw mut (*(core)).fw_unload_work)) as *mut delayed_work))).work)) as *mut work_struct))).entry)) as *mut list_head));
                    (*((((&raw mut (*((((&raw mut (*(core)).fw_unload_work)) as *mut delayed_work))).work)) as *mut work_struct))).func = Some(msm_vidc_fw_unload_handler);
                }
            }
            timer_init_key((((&raw mut (*((((&raw mut (*(core)).fw_unload_work)) as *mut delayed_work))).timer)) as *mut timer_list), Some(delayed_work_timer_fn), (((2097152 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
        }
        {
            {
                __init_work((((&raw mut (*(core)).ssr_work)) as *mut work_struct), (0 as i32));
                (*((((&raw mut (*(core)).ssr_work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(core)).ssr_work)) as *mut work_struct))).entry)) as *mut list_head));
                (*((((&raw mut (*(core)).ssr_work)) as *mut work_struct))).func = Some(msm_vidc_ssr_handler);
            }
        }
        return (0 as i32);
    } // label: exit
    if !((*(core)).batch_workq).is_null() {
        destroy_workqueue((*(core)).batch_workq);
    }
    if !((*(core)).pm_workq).is_null() {
        destroy_workqueue((*(core)).pm_workq);
    }
    (*(core)).batch_workq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    (*(core)).pm_workq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    return rc;
    0 as i32
}

// source line 417
unsafe extern "C" fn msm_vidc_devm_deinit_core(mut res: *mut core::ffi::c_void) {
    let mut core: *mut msm_vidc_core = ((res) as *mut msm_vidc_core);
    {
        if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s()\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_devm_deinit_core\0".as_ptr()) as *const u8)) };
        }
    }
    msm_vidc_deinitialize_core(core);
}

// source line 425
unsafe extern "C" fn msm_vidc_devm_init_core(mut dev: *mut device, mut core: *mut msm_vidc_core) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (((!(!(dev).is_null()))) || ((!(!(core).is_null())))) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_devm_init_core\0".as_ptr()) as *const u8)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    rc = msm_vidc_initialize_core(core);
    if (rc) != 0 {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: init failed with %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_devm_init_core\0".as_ptr()) as *const u8), rc) };
            }
        }
        return rc;
    }
    rc = __devm_add_action_or_reset(dev, Some(msm_vidc_devm_deinit_core), ((core) as *mut core::ffi::c_void), ((b"msm_vidc_devm_deinit_core\0".as_ptr()) as *const u8));
    if (rc) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 447
unsafe extern "C" fn msm_vidc_devm_debugfs_put(mut res: *mut core::ffi::c_void) {
    let mut parent: *mut dentry = ((res) as *mut dentry);
    {
        if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s()\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_devm_debugfs_put\0".as_ptr()) as *const u8)) };
        }
    }
    debugfs_remove(parent);
}

// source line 455
unsafe extern "C" fn msm_vidc_devm_debugfs_get(mut dev: *mut device) -> *mut dentry {
    let mut parent: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    let mut rc: i32 = (0 as i32);
    if (!(!(dev).is_null())) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_devm_debugfs_get\0".as_ptr()) as *const u8)) };
            }
        }
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    }
    parent = msm_vidc_debugfs_init_drv();
    if (!(!(parent).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    }
    rc = __devm_add_action_or_reset(dev, Some(msm_vidc_devm_debugfs_put), ((parent) as *mut core::ffi::c_void), ((b"msm_vidc_devm_debugfs_put\0".as_ptr()) as *const u8));
    if (rc) != 0 {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    }
    return parent;
}

// source line 476
unsafe extern "C" fn msm_vidc_setup_context_bank(mut core: *mut msm_vidc_core, mut dev: *mut device) -> i32 {
    let mut cb: *mut context_bank_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut context_bank_info);
    let mut rc: i32 = (0 as i32);
    cb = msm_vidc_get_context_bank_for_device(core, dev);
    if (!(!(cb).is_null())) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: Failed to get context bank device for %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_setup_context_bank\0".as_ptr()) as *const u8), dev_name(((dev) as *const device))) };
            }
        }
        return ((5 as i32)).wrapping_neg();
    }
    (*(cb)).dev = dev;
    (*(cb)).domain = iommu_get_domain_for_dev((*(cb)).dev);
    if (!(!((*(cb)).domain).is_null())) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: Failed to get iommu domain for %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_setup_context_bank\0".as_ptr()) as *const u8), dev_name(((dev) as *const device))) };
            }
        }
        return ((5 as i32)).wrapping_neg();
    }
    if ((*(cb)).dma_mask) != 0 {
        rc = dma_set_mask_and_coherent((*(cb)).dev, (*(cb)).dma_mask);
        if (rc) != 0 {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: dma_set_mask_and_coherent failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_setup_context_bank\0".as_ptr()) as *const u8)) };
                }
            }
            return rc;
        }
    }
    if (!(!((*(dev)).dma_parms).is_null())) {
        (*(dev)).dma_parms = ((devm_kzalloc(dev, (16u64), (3264 as u32))) as *mut device_dma_parameters);
    }
    dma_set_max_seg_size(dev, (((4294967295 as u64)) as u32));
    dma_set_seg_boundary(dev, (18446744073709551615 as u64));
    if ((!((*(cb)).domain).is_null()) && ((((*((*(cb)).domain)).cookie_type) == ((0 as u32))))) {
        iommu_set_fault_handler((*(cb)).domain, Some(msm_vidc_smmu_fault_handler), ((core) as *mut core::ffi::c_void));
    }
    {
        if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: name %s addr start %x size %x secure %d dma_coherant %d region %d dev_name %s domain %pK dma_mask %llu\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_setup_context_bank\0".as_ptr()) as *const u8), (*(cb)).name, ((*(cb)).addr_range).start, ((*(cb)).addr_range).size, (((*(cb)).secure) as i32), (((*(cb)).dma_coherant) as i32), (*(cb)).region, dev_name((((*(cb)).dev) as *const device)), (*(cb)).domain, (*(cb)).dma_mask) };
        }
    }
    return rc;
}

// source line 540
unsafe extern "C" fn msm_vidc_component_compare_of(mut dev: *mut device, mut data: *mut core::ffi::c_void) -> i32 {
    return (((((*(dev)).of_node) == (((data) as *mut device_node)))) as i32);
}

// source line 545
unsafe extern "C" fn msm_vidc_component_release_of(mut dev: *mut device, mut data: *mut core::ffi::c_void) {
    {
        if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s(): %s\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_component_release_of\0".as_ptr()) as *const u8), of_node_full_name(((data) as *const device_node))) };
        }
    }
    of_node_put(((data) as *mut device_node));
}

// source line 551
unsafe extern "C" fn msm_vidc_component_bind(mut dev: *mut device, mut parent: *mut device, mut data: *mut core::ffi::c_void) -> i32 {
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut rc: i32 = (0 as i32);
    if (((((!(!(dev).is_null()))) || ((!(!(parent).is_null()))))) || ((!(!(data).is_null())))) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_component_bind\0".as_ptr()) as *const u8)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    core = ((data) as *mut msm_vidc_core);
    if (((!(!((*(dev)).parent).is_null()))) || ((((*(dev)).parent) != (parent)))) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: failed to find a parent for %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_component_bind\0".as_ptr()) as *const u8), dev_name(((dev) as *const device))) };
            }
        }
        return ((19 as i32)).wrapping_neg();
    }
    rc = msm_vidc_setup_context_bank(core, dev);
    if (rc) != 0 {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: Failed to probe context bank - %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_component_bind\0".as_ptr()) as *const u8), dev_name(((dev) as *const device))) };
            }
        }
        return rc;
    }
    {
        if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: Successfully probed context bank - %s\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_component_bind\0".as_ptr()) as *const u8), dev_name(((dev) as *const device))) };
        }
    }
    return rc;
}

// source line 582
unsafe extern "C" fn msm_vidc_component_unbind(mut dev: *mut device, mut parent: *mut device, mut data: *mut core::ffi::c_void) {
    {
        if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s(): %s\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_component_unbind\0".as_ptr()) as *const u8), dev_name(((dev) as *const device))) };
        }
    }
}

// source line 588
unsafe extern "C" fn msm_vidc_component_master_bind(mut dev: *mut device) -> i32 {
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut rc: i32 = 0 as i32;
    '__lbl_queues_deinit: {
        core = ((dev_get_drvdata(((dev) as *const device))) as *mut msm_vidc_core);
        rc = (0 as i32);
        {
            if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s(): %s\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_component_master_bind\0".as_ptr()) as *const u8), dev_name(((dev) as *const device))) };
            }
        }
        rc = component_bind_all(dev, ((core) as *mut core::ffi::c_void));
        if (rc) != 0 {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: sub-device bind failed. rc %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_component_master_bind\0".as_ptr()) as *const u8), rc) };
                }
            }
            return rc;
        }
        if (((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((43 as i32)) as isize))).value) != 0 {
            if msm_vidc_synx_fence_enable {
                rc = (if ((((!(core).is_null()) && (!((*(core)).fence_ops).is_null()))) && (((*((*(core)).fence_ops)).fence_register).is_some())) { (((*((*(core)).fence_ops)).fence_register).unwrap_unchecked())(core) } else { (0 as i32) });
                if (rc) != 0 {
                    {
                        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: failed to register synx fence\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_component_master_bind\0".as_ptr()) as *const u8)) };
                        }
                    }
                    ((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((43 as i32)) as isize))).value = (0 as i64);
                    return rc;
                }
            } else {
                (*(core)).fence_ops = get_dma_fence_ops();
                if (!(!((*(core)).fence_ops).is_null())) {
                    {
                        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid dma fence ops\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_component_master_bind\0".as_ptr()) as *const u8)) };
                        }
                    }
                    return ((22 as i32)).wrapping_neg();
                }
                ((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((43 as i32)) as isize))).value = (0 as i64);
            }
        }
        rc = msm_vidc_initialize_media(core);
        if (rc) != 0 {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: media initialization failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_component_master_bind\0".as_ptr()) as *const u8)) };
                }
            }
            return rc;
        }
        rc = venus_hfi_queue_init(core);
        if (rc) != 0 {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: interface queues init failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_component_master_bind\0".as_ptr()) as *const u8)) };
                }
            }
            break '__lbl_queues_deinit;
        }
        rc = msm_vidc_core_init(core);
        if (rc) != 0 {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: sys init failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_component_master_bind\0".as_ptr()) as *const u8)) };
                }
            }
            break '__lbl_queues_deinit;
        }
        {
            if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s(): succssful\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_component_master_bind\0".as_ptr()) as *const u8)) };
            }
        }
        return (0 as i32);
    } // label: queues_deinit
    venus_hfi_queue_deinit(core);
    return (0 as i32);
    0 as i32
}

// source line 653
unsafe extern "C" fn msm_vidc_component_master_unbind(mut dev: *mut device) {
    let mut core: *mut msm_vidc_core = ((dev_get_drvdata(((dev) as *const device))) as *mut msm_vidc_core);
    {
        if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s(): %s\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_component_master_unbind\0".as_ptr()) as *const u8), dev_name(((dev) as *const device))) };
        }
    }
    msm_vidc_core_deinit(core, ((1 as i32)) != 0);
    venus_hfi_queue_deinit(core);
    msm_vidc_deinitialize_media(core);
    if (((((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((43 as i32)) as isize))).value) != 0) && ((((msm_vidc_synx_fence_enable) as i32)) != 0)) {
        (if ((((!(core).is_null()) && (!((*(core)).fence_ops).is_null()))) && (((*((*(core)).fence_ops)).fence_deregister).is_some())) { (((*((*(core)).fence_ops)).fence_deregister).unwrap_unchecked())(core) } else { (0 as i32) });
    }
    component_unbind_all(dev, ((core) as *mut core::ffi::c_void));
    {
        if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s(): succssful\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_component_master_unbind\0".as_ptr()) as *const u8)) };
        }
    }
}

// source line 680
unsafe extern "C" fn msm_vidc_remove_video_device(mut pdev: *mut platform_device) -> i32 {
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    if (!(!(pdev).is_null())) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid input %pK\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_remove_video_device\0".as_ptr()) as *const u8), pdev) };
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
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid core\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_remove_video_device\0".as_ptr()) as *const u8)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s()\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_remove_video_device\0".as_ptr()) as *const u8)) };
        }
    }
    component_master_del((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (msm_vidc_component_master_ops))) as *const component_master_ops));
    {
        if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: depopulating sub devices\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8)) };
        }
    }
    of_platform_depopulate((((&raw mut (*(pdev)).dev)) as *mut device));
    sysfs_remove_group((((&raw mut ((*(pdev)).dev).kobj)) as *mut kobject), (((((&raw mut (msm_vidc_core_attr_group))) as *mut attribute_group)) as *const attribute_group));
    dev_set_drvdata((((&raw mut (*(pdev)).dev)) as *mut device), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    g_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    {
        if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s(): succssful\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_remove_video_device\0".as_ptr()) as *const u8)) };
        }
    }
    return (0 as i32);
}

// source line 717
unsafe extern "C" fn msm_vidc_remove_context_bank(mut pdev: *mut platform_device) -> i32 {
    {
        if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s(): %s\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_remove_context_bank\0".as_ptr()) as *const u8), dev_name((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device))) };
        }
    }
    component_del((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (msm_vidc_component_ops))) as *const component_ops));
    return (0 as i32);
}

// source line 726
unsafe extern "C" fn msm_vidc_remove(mut pdev: *mut platform_device) {
    if is_video_device((((&raw mut (*(pdev)).dev)) as *mut device)) {
        msm_vidc_remove_video_device(pdev);
        return;
    } else {
        if is_video_context_bank_device((((&raw mut (*(pdev)).dev)) as *mut device)) {
            msm_vidc_remove_context_bank(pdev);
            return;
        }
    }
    { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_video_msm_vidc_probe_5();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
}

// source line 745
unsafe extern "C" fn msm_vidc_probe_video_device(mut pdev: *mut platform_device) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut r#match: *mut component_match = (core::ptr::null_mut::<core::ffi::c_void>() as *mut component_match);
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut child: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut cb_count: i32 = 0 as i32;
    '__lbl_init_core_failed: {
        '__lbl_init_plat_failed: {
            '__lbl_init_res_failed: {
                '__lbl_init_inst_caps_fail: {
                    '__lbl_init_group_failed: {
                        '__lbl_sub_dev_failed: {
                            '__lbl_master_add_failed: {
                                rc = (0 as i32);
                                r#match = (core::ptr::null_mut::<core::ffi::c_void>() as *mut component_match);
                                core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
                                child = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
                                cb_count = (0 as i32);
                                {
                                    if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: %s\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_probe_video_device\0".as_ptr()) as *const u8), dev_name((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device))) };
                                    }
                                }
                                core = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), (6472u64), (3264 as u32))) as *mut msm_vidc_core);
                                if (!(!(core).is_null())) {
                                    {
                                        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                                            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: failed to alloc memory for core\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_probe_video_device\0".as_ptr()) as *const u8)) };
                                        }
                                    }
                                    return ((12 as i32)).wrapping_neg();
                                }
                                g_core = core;
                                (*(core)).pdev = pdev;
                                dev_set_drvdata((((&raw mut (*(pdev)).dev)) as *mut device), ((core) as *mut core::ffi::c_void));
                                (*(core)).debugfs_parent = msm_vidc_devm_debugfs_get((((&raw mut (*(pdev)).dev)) as *mut device));
                                if (!(!((*(core)).debugfs_parent).is_null())) {
                                    if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Failed to create debugfs for msm_vidc\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8)) };
                                    }
                                }
                                rc = msm_vidc_devm_init_core((((&raw mut (*(pdev)).dev)) as *mut device), core);
                                if (rc) != 0 {
                                    {
                                        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                                            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: init core failed with %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_probe_video_device\0".as_ptr()) as *const u8), rc) };
                                        }
                                    }
                                    break '__lbl_init_core_failed;
                                }
                                rc = msm_vidc_init_platform(core);
                                if (rc) != 0 {
                                    {
                                        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                                            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: init platform failed with %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_probe_video_device\0".as_ptr()) as *const u8), rc) };
                                        }
                                    }
                                    rc = ((22 as i32)).wrapping_neg();
                                    break '__lbl_init_plat_failed;
                                }
                                rc = msm_vidc_init_resources(core);
                                if (rc) != 0 {
                                    {
                                        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                                            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: init resource failed with %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_probe_video_device\0".as_ptr()) as *const u8), rc) };
                                        }
                                    }
                                    break '__lbl_init_res_failed;
                                }
                                rc = msm_vidc_init_core_caps(core);
                                if (rc) != 0 {
                                    {
                                        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                                            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: init core caps failed with %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_probe_video_device\0".as_ptr()) as *const u8), rc) };
                                        }
                                    }
                                    break '__lbl_init_res_failed;
                                }
                                rc = msm_vidc_init_instance_caps(core);
                                if (rc) != 0 {
                                    {
                                        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                                            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: init inst cap failed with %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_probe_video_device\0".as_ptr()) as *const u8), rc) };
                                        }
                                    }
                                    break '__lbl_init_inst_caps_fail;
                                }
                                rc = sysfs_create_group((((&raw mut ((*(pdev)).dev).kobj)) as *mut kobject), (((((&raw mut (msm_vidc_core_attr_group))) as *mut attribute_group)) as *const attribute_group));
                                if (rc) != 0 {
                                    {
                                        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                                            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Failed to create attributes\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8)) };
                                        }
                                    }
                                    break '__lbl_init_group_failed;
                                }
                                rc = msm_vidc_check_mmrm_support(core);
                                if (rc) != 0 {
                                    {
                                        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                                            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Failed to check MMRM scaling support\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8)) };
                                        }
                                    }
                                    rc = (0 as i32);
                                }
                                (*(core)).debugfs_root = msm_vidc_debugfs_init_core(core);
                                if (!(!((*(core)).debugfs_root).is_null())) {
                                    if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Failed to init debugfs core\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8)) };
                                    }
                                }
                                {
                                    child = of_get_next_available_child(((((*(pdev)).dev).of_node) as *const device_node), (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node));
                                    let mut __kf_first_1: bool = true;
                                    '__kf_loop_1: loop {
                                        if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut device_node = of_get_next_available_child(((((*(pdev)).dev).of_node) as *const device_node), child); child = __v; __v }; }
                                        if !(((child) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node)))) { break '__kf_loop_1; }
                                        if (!(is_video_context_bank_device_node(child))) {
                                            continue '__kf_loop_1;
                                        }
                                        of_node_get(child);
                                        component_match_add_release((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw mut (r#match))) as *mut *mut component_match), Some(msm_vidc_component_release_of), Some(msm_vidc_component_compare_of), ((child) as *mut core::ffi::c_void));
                                        if __kforge_is_err(((r#match) as *const core::ffi::c_void)) {
                                            of_node_put(child);
                                            rc = (((if (__kforge_ptr_err(((r#match) as *const core::ffi::c_void))) != 0 { __kforge_ptr_err(((r#match) as *const core::ffi::c_void)) } else { ((((12 as i32)).wrapping_neg()) as i64) })) as i32);
                                            {
                                                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                                                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: component match add release failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_probe_video_device\0".as_ptr()) as *const u8)) };
                                                }
                                            }
                                            break '__lbl_sub_dev_failed;
                                        }
                                        { let __old = cb_count; let __nv = (__old).wrapping_add(1); cb_count = __nv; __old };
                                    }
                                }
                                {
                                    if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: populating sub devices. count %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), cb_count) };
                                    }
                                }
                                rc = of_platform_populate(((*(pdev)).dev).of_node, (((&raw const (msm_vidc_dt_match))) as *const of_device_id), (core::ptr::null_mut::<core::ffi::c_void>() as *const of_dev_auxdata), (((&raw mut (*(pdev)).dev)) as *mut device));
                                if (rc) != 0 {
                                    {
                                        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                                            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Failed to trigger probe for sub-devices\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8)) };
                                        }
                                    }
                                    break '__lbl_sub_dev_failed;
                                }
                                rc = component_master_add_with_match((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (msm_vidc_component_master_ops))) as *const component_master_ops), r#match);
                                if (rc) != 0 {
                                    {
                                        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                                            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: component master add with match failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_probe_video_device\0".as_ptr()) as *const u8)) };
                                        }
                                    }
                                    break '__lbl_master_add_failed;
                                }
                                {
                                    if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s(): succssful\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_probe_video_device\0".as_ptr()) as *const u8)) };
                                    }
                                }
                                return rc;
                            } // label: master_add_failed
                            of_platform_depopulate((((&raw mut (*(pdev)).dev)) as *mut device));
                        } // label: sub_dev_failed
                        sysfs_remove_group((((&raw mut ((*(pdev)).dev).kobj)) as *mut kobject), (((((&raw mut (msm_vidc_core_attr_group))) as *mut attribute_group)) as *const attribute_group));
                    } // label: init_group_failed
                } // label: init_inst_caps_fail
            } // label: init_res_failed
        } // label: init_plat_failed
    } // label: init_core_failed
    dev_set_drvdata((((&raw mut (*(pdev)).dev)) as *mut device), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    g_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    return rc;
    0 as i32
}

// source line 882
unsafe extern "C" fn msm_vidc_probe_context_bank(mut pdev: *mut platform_device) -> i32 {
    {
        if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s(): %s\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_probe_context_bank\0".as_ptr()) as *const u8), dev_name((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device))) };
        }
    }
    return component_add((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (msm_vidc_component_ops))) as *const component_ops));
}

// source line 889
unsafe extern "C" fn msm_vidc_probe(mut pdev: *mut platform_device) -> i32 {
    {
        if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s()\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_probe\0".as_ptr()) as *const u8)) };
        }
    }
    if (!(!(pdev).is_null())) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_probe\0".as_ptr()) as *const u8)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if is_video_device((((&raw mut (*(pdev)).dev)) as *mut device)) {
        return msm_vidc_probe_video_device(pdev);
    } else {
        if is_video_context_bank_device((((&raw mut (*(pdev)).dev)) as *mut device)) {
            return msm_vidc_probe_context_bank(pdev);
        }
    }
    { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_video_msm_vidc_probe_6();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    return ((22 as i32)).wrapping_neg();
}

// source line 913
unsafe extern "C" fn msm_vidc_pm_suspend(mut dev: *mut device) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut allow: u32 = 0 as u32;
    '__lbl_unlock: {
        rc = (0 as i32);
        allow = (0 as u32);
        if (((((!(!(dev).is_null()))) || ((!(!((*(dev)).driver).is_null()))))) || ((!(is_video_device(dev))))) {
            return (0 as i32);
        }
        core = ((dev_get_drvdata(((dev) as *const device))) as *mut msm_vidc_core);
        if (!(!(core).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid core\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_pm_suspend\0".as_ptr()) as *const u8)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        core_lock(core, ((b"msm_vidc_pm_suspend\0".as_ptr()) as *const u8));
        allow = msm_vidc_allow_pm_suspend(core);
        if ((allow) == ((((4 as i32)) as u32))) {
            {
                if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: pm already suspended\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_pm_suspend\0".as_ptr()) as *const u8)) };
                }
            }
            msm_vidc_change_core_sub_state(core, (0 as u32), (((4 as i32)) as u32), ((b"msm_vidc_pm_suspend\0".as_ptr()) as *const u8));
            rc = (0 as i32);
            break '__lbl_unlock;
        } else {
            if ((allow) != ((((1 as i32)) as u32))) {
                {
                    if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: pm suspend not allowed\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_pm_suspend\0".as_ptr()) as *const u8)) };
                    }
                }
                rc = (0 as i32);
                break '__lbl_unlock;
            }
        }
        {
            if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_pm_suspend\0".as_ptr()) as *const u8)) };
            }
        }
        rc = msm_vidc_suspend(core);
        if ((rc) == (((524 as i32)).wrapping_neg())) {
            rc = (0 as i32);
        } else {
            if (rc) != 0 {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Failed to suspend: %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), rc) };
                }
            } else {
                msm_vidc_change_core_sub_state(core, (0 as u32), (((4 as i32)) as u32), ((b"msm_vidc_pm_suspend\0".as_ptr()) as *const u8));
            }
        }
    } // label: unlock
    core_unlock(core, ((b"msm_vidc_pm_suspend\0".as_ptr()) as *const u8));
    return rc;
    0 as i32
}

// source line 962
unsafe extern "C" fn msm_vidc_pm_resume(mut dev: *mut device) -> i32 {
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    if (((((!(!(dev).is_null()))) || ((!(!((*(dev)).driver).is_null()))))) || ((!(is_video_device(dev))))) {
        return (0 as i32);
    }
    core = ((dev_get_drvdata(((dev) as *const device))) as *mut msm_vidc_core);
    if (!(!(core).is_null())) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid core\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_pm_resume\0".as_ptr()) as *const u8)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_pm_resume\0".as_ptr()) as *const u8)) };
        }
    }
    core_lock(core, ((b"msm_vidc_pm_resume\0".as_ptr()) as *const u8));
    msm_vidc_change_core_sub_state(core, (((4 as i32)) as u32), (0 as u32), ((b"msm_vidc_pm_resume\0".as_ptr()) as *const u8));
    core_unlock(core, ((b"msm_vidc_pm_resume\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 1006
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn msm_vidc_init() -> i32 {
    let mut rc: i32 = (0 as i32);
    {
        if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_init\0".as_ptr()) as *const u8)) };
        }
    }
    rc = __platform_driver_register((((&raw mut (msm_vidc_driver))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"msm_video\0".as_ptr()) as *const u8));
    if (rc) != 0 {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Failed to register platform driver\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8)) };
            }
        }
        return rc;
    }
    {
        if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s(): succssful\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_init\0".as_ptr()) as *const u8)) };
        }
    }
    return (0 as i32);
}

// source line 1022
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn msm_vidc_exit() {
    {
        if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s()\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_exit\0".as_ptr()) as *const u8)) };
        }
    }
    platform_driver_unregister((((&raw mut (msm_vidc_driver))) as *mut platform_driver));
    {
        if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s(): succssful\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_exit\0".as_ptr()) as *const u8)) };
        }
    }
}

