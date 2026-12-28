// ===========================================================================
// LAYER 1: Module Core Logic — msm_drv
// Source: qcom/opensource/display-drivers/msm/msm_drv.c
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
    pub static mut msm_release_lock: mutex = unsafe { { let mut __init: mutex = core::mem::zeroed();
__init.owner.counter = (0 as i64);
__init.wait_lock.raw_lock.val.counter = (0 as i32);
__init.first_waiter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mutex_waiter);
__init } };
    pub static mode_config_funcs: drm_mode_config_funcs = unsafe { { let mut __init: drm_mode_config_funcs = core::mem::zeroed();
__init.fb_create = Some(msm_framebuffer_create);
__init.atomic_check = Some(msm_atomic_check);
__init.atomic_commit = Some(msm_atomic_commit);
__init.atomic_state_alloc = Some(msm_atomic_state_alloc);
__init.atomic_state_clear = Some(msm_atomic_state_clear);
__init.atomic_state_free = Some(msm_atomic_state_free);
__init } };
    pub static mode_config_helper_funcs: drm_mode_config_helper_funcs = unsafe { { let mut __init: drm_mode_config_helper_funcs = core::mem::zeroed();
__init.atomic_commit_tail = Some(msm_atomic_commit_tail);
__init } };
    pub static mut reglog: bool = ((0 as i32)) != 0;
    pub static __param_str_reglog: [u8; 7] = [114u8, 101u8, 103u8, 108u8, 111u8, 103u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_reglog: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_reglog))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_ops_bool))) as *const kernel_param_ops);
__init.perm = (((384 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arg = (((((&raw mut (reglog))) as *mut bool)) as *mut core::ffi::c_void);
__init } };
    pub static mut vram: *mut u8 = ((b"16m\0".as_ptr()) as *mut u8);
    pub static __param_str_vram: [u8; 5] = [118u8, 114u8, 97u8, 109u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_vram: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_vram))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_ops_charp))) as *const kernel_param_ops);
__init.perm = (0 as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arg = (((((&raw mut (vram))) as *mut *mut u8)) as *mut core::ffi::c_void);
__init } };
    #[unsafe(no_mangle)]
    pub static mut dumpstate: bool = ((0 as i32)) != 0;
    pub static __param_str_dumpstate: [u8; 10] = [100u8, 117u8, 109u8, 112u8, 115u8, 116u8, 97u8, 116u8, 101u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_dumpstate: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_dumpstate))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_ops_bool))) as *const kernel_param_ops);
__init.perm = (((384 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arg = (((((&raw mut (dumpstate))) as *mut bool)) as *mut core::ffi::c_void);
__init } };
    pub static mut modeset: bool = ((1 as i32)) != 0;
    pub static __param_str_modeset: [u8; 8] = [109u8, 111u8, 100u8, 101u8, 115u8, 101u8, 116u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_modeset: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_modeset))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_ops_bool))) as *const kernel_param_ops);
__init.perm = (((384 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arg = (((((&raw mut (modeset))) as *mut bool)) as *mut core::ffi::c_void);
__init } };
    pub static msm_ioctls: [drm_ioctl_desc; 71] = unsafe { { let mut __init: [drm_ioctl_desc; 71] = core::mem::zeroed();
__init[2].cmd = (((3222299714 as u64)) as u32);
__init[2].func = Some(msm_ioctl_gem_new);
__init[2].flags = (((33 as i32)) as u32);
__init[2].name = ((b"MSM_GEM_NEW\0".as_ptr()) as *const u8);
__init[4].cmd = (((1075340356 as u64)) as u32);
__init[4].func = Some(msm_ioctl_gem_cpu_prep);
__init[4].flags = (((33 as i32)) as u32);
__init[4].name = ((b"MSM_GEM_CPU_PREP\0".as_ptr()) as *const u8);
__init[5].cmd = (((1074029637 as u64)) as u32);
__init[5].func = Some(msm_ioctl_gem_cpu_fini);
__init[5].flags = (((33 as i32)) as u32);
__init[5].name = ((b"MSM_GEM_CPU_FINI\0".as_ptr()) as *const u8);
__init[8].cmd = (((3222037576 as u64)) as u32);
__init[8].func = Some(msm_ioctl_gem_madvise);
__init[8].flags = (((33 as i32)) as u32);
__init[8].name = ((b"MSM_GEM_MADVISE\0".as_ptr()) as *const u8);
__init[64].cmd = (((1075340416 as u64)) as u32);
__init[64].func = Some(sde_wb_config);
__init[64].flags = (((1 as i32)) as u32);
__init[64].name = ((b"SDE_WB_CONFIG\0".as_ptr()) as *const u8);
__init[65].cmd = (((1075864705 as u64)) as u32);
__init[65].func = Some(msm_ioctl_register_event);
__init[65].flags = (0 as u32);
__init[65].name = ((b"MSM_REGISTER_EVENT\0".as_ptr()) as *const u8);
__init[66].cmd = (((1075864706 as u64)) as u32);
__init[66].func = Some(msm_ioctl_deregister_event);
__init[66].flags = (0 as u32);
__init[66].name = ((b"MSM_DEREGISTER_EVENT\0".as_ptr()) as *const u8);
__init[67].cmd = (((1074029699 as u64)) as u32);
__init[67].func = Some(msm_ioctl_rmfb2);
__init[67].flags = (0 as u32);
__init[67].name = ((b"MSM_RMFB2\0".as_ptr()) as *const u8);
__init[68].cmd = (((1074291844 as u64)) as u32);
__init[68].func = Some(msm_ioctl_power_ctrl);
__init[68].flags = (((32 as i32)) as u32);
__init[68].name = ((b"MSM_POWER_CTRL\0".as_ptr()) as *const u8);
__init[69].cmd = (((1074816133 as u64)) as u32);
__init[69].func = Some(msm_ioctl_display_hint_ops);
__init[69].flags = (0 as u32);
__init[69].name = ((b"MSM_DISPLAY_HINT\0".as_ptr()) as *const u8);
__init[70].cmd = (((1075340422 as u64)) as u32);
__init[70].func = Some(msm_ioctl_display_early_ept);
__init[70].flags = (0 as u32);
__init[70].name = ((b"MSM_EARLY_EPT\0".as_ptr()) as *const u8);
__init } };
    pub static fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.fop_flags = (((32 as i32)) as u32);
__init.open = Some(drm_open);
__init.release = Some(msm_release);
__init.unlocked_ioctl = Some(drm_ioctl);
__init.compat_ioctl = (Option::<unsafe extern "C" fn(*mut file, u32, u64) -> i64>::None);
__init.poll = Some(drm_poll);
__init.read = Some(drm_read);
__init.mmap = Some(msm_gem_mmap);
__init } };
    pub static mut msm_driver: drm_driver = unsafe { { let mut __init: drm_driver = core::mem::zeroed();
__init.driver_features = (((27 as i32)) as u32);
__init.open = Some(msm_open);
__init.postclose = Some(msm_postclose);
__init.release = Some(msm_drm_release);
__init.dumb_create = Some(msm_gem_dumb_create);
__init.dumb_map_offset = Some(msm_gem_dumb_map_offset);
__init.gem_prime_import = Some(msm_gem_prime_import);
__init.gem_prime_import_sg_table = Some(msm_gem_prime_import_sg_table);
__init.ioctls = (((&raw const (msm_ioctls))) as *const drm_ioctl_desc);
__init.num_ioctls = (((71 as u64)) as i32);
__init.fops = (((&raw const (fops))) as *const file_operations);
__init.name = ((b"msm_drm\0".as_ptr()) as *mut u8);
__init.desc = ((b"MSM Snapdragon DRM\0".as_ptr()) as *mut u8);
__init.major = (1 as i32);
__init.minor = (4 as i32);
__init.patchlevel = (0 as i32);
__init } };
    pub static msm_pm_ops: dev_pm_ops = unsafe { { let mut __init: dev_pm_ops = core::mem::zeroed();
__init.suspend = Some(msm_pm_suspend);
__init.resume = Some(msm_pm_resume);
__init.freeze = Some(msm_pm_suspend);
__init.thaw = Some(msm_pm_resume);
__init.poweroff = Some(msm_pm_suspend);
__init.restore = Some(msm_pm_resume);
__init.runtime_suspend = Some(msm_runtime_suspend);
__init.runtime_resume = Some(msm_runtime_resume);
__init.runtime_idle = (Option::<unsafe extern "C" fn(*mut device) -> i32>::None);
__init } };
    pub static msm_drm_ops: component_master_ops = unsafe { { let mut __init: component_master_ops = core::mem::zeroed();
__init.bind = Some(msm_drm_bind);
__init.unbind = Some(msm_drm_unbind);
__init } };
    #[unsafe(no_mangle)]
    #[used(compiler)]
    pub static dt_match: [of_device_id; 4] = unsafe { { let mut __init: [of_device_id; 4] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 109u8;
__init[0].compatible[6] = 100u8;
__init[0].compatible[7] = 112u8;
__init[0].compatible[8] = 52u8;
__init[0].data = (((((4 as i32)) as *mut core::ffi::c_void)) as *const core::ffi::c_void);
__init[1].compatible[0] = 113u8;
__init[1].compatible[1] = 99u8;
__init[1].compatible[2] = 111u8;
__init[1].compatible[3] = 109u8;
__init[1].compatible[4] = 44u8;
__init[1].compatible[5] = 109u8;
__init[1].compatible[6] = 100u8;
__init[1].compatible[7] = 115u8;
__init[1].compatible[8] = 115u8;
__init[1].data = (((((5 as i32)) as *mut core::ffi::c_void)) as *const core::ffi::c_void);
__init[2].compatible[0] = 113u8;
__init[2].compatible[1] = 99u8;
__init[2].compatible[2] = 111u8;
__init[2].compatible[3] = 109u8;
__init[2].compatible[4] = 44u8;
__init[2].compatible[5] = 115u8;
__init[2].compatible[6] = 100u8;
__init[2].compatible[7] = 101u8;
__init[2].compatible[8] = 45u8;
__init[2].compatible[9] = 107u8;
__init[2].compatible[10] = 109u8;
__init[2].compatible[11] = 115u8;
__init[2].data = (((((3 as i32)) as *mut core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static mut msm_platform_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.probe = Some(msm_pdev_probe);
__init.remove = Some(msm_pdev_remove);
__init.shutdown = Some(msm_pdev_shutdown);
__init.driver.name = ((b"msm_drm\0".as_ptr()) as *const u8);
__init.driver.of_match_table = (((&raw const (dt_match))) as *const of_device_id);
__init.driver.pm = (((&raw const (msm_pm_ops))) as *const dev_pm_ops);
__init.driver.suppress_bind_attrs = ((1 as i32)) != 0;
__init } };
}
use __globals::msm_release_lock;
use __globals::mode_config_funcs;
use __globals::mode_config_helper_funcs;
use __globals::reglog;
use __globals::__param_str_reglog;
use __globals::__param_reglog;
use __globals::vram;
use __globals::__param_str_vram;
use __globals::__param_vram;
pub use __globals::dumpstate;
use __globals::__param_str_dumpstate;
use __globals::__param_dumpstate;
use __globals::modeset;
use __globals::__param_str_modeset;
use __globals::__param_modeset;
use __globals::msm_ioctls;
use __globals::fops;
use __globals::msm_driver;
use __globals::msm_pm_ops;
use __globals::msm_drm_ops;
use __globals::dt_match;
use __globals::msm_platform_driver;

core::arch::global_asm!(".globl __mod_device_table__kmod_msm_drm__of__dt_match\n.set __mod_device_table__kmod_msm_drm__of__dt_match, dt_match\n.type __mod_device_table__kmod_msm_drm__of__dt_match, %object\n.size __mod_device_table__kmod_msm_drm__of__dt_match, 800");
core::arch::global_asm!(".globl init_module\n.set init_module, msm_drm_register");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, msm_drm_unregister");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_ioctl_rmfb2: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_ioctl_rmfb2 ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_register_fence_error_event: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_register_fence_error_event ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_unregister_fence_error_event: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_unregister_fence_error_event ; .previous");

// source line 122
unsafe extern "C" fn msm_drm_display_thread_priority_worker(mut work: *mut kthread_work) {
    let mut ret: i32 = (0 as i32);
    let mut param: sched_param = { let mut __init: sched_param = core::mem::zeroed();
__init.sched_priority = (0 as i32);
__init };
    let mut task: *mut task_struct = (*(get_current())).group_leader;
    (param).sched_priority = (16 as i32);
    ret = sched_setscheduler(task, (1 as i32), (((((&raw mut (param))) as *mut sched_param)) as *const sched_param));
    if (ret) != 0 {
        { {
}
_printk(((b"\x014pid:%d name:%s priority update failed: %d\n\0".as_ptr()) as *const u8), (*(get_current())).tgid, (((&raw mut (*(task)).comm)) as *mut u8), ret) };
    }
}

// source line 156
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_atomic_check(mut dev: *mut drm_device, mut state: *mut drm_atomic_commit) -> i32 {
    let mut r#priv: *mut msm_drm_private = (((*(dev)).dev_private) as *mut msm_drm_private);
    if ((((((!(r#priv).is_null()) && (!((*(r#priv)).kms).is_null()))) && (!((*((*(r#priv)).kms)).funcs).is_null()))) && (((*((*((*(r#priv)).kms)).funcs)).atomic_check).is_some())) {
        return (((*((*((*(r#priv)).kms)).funcs)).atomic_check).unwrap_unchecked())((*(r#priv)).kms, state);
    }
    return drm_atomic_helper_check(dev, state);
}

// source line 215
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_clk_bulk_get(mut dev: *mut device, mut bulk: *mut *mut clk_bulk_data) -> i32 {
    let mut prop: *mut property = (core::ptr::null_mut::<core::ffi::c_void>() as *mut property);
    let mut name: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut local: *mut clk_bulk_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk_bulk_data);
    let mut i: i32 = (0 as i32);
    let mut ret: i32 = 0 as i32;
    let mut count: i32 = 0 as i32;
    count = of_property_count_strings((((*(dev)).of_node) as *const device_node), ((b"clock-names\0".as_ptr()) as *const u8));
    if ((count) < ((1 as i32))) {
        return (0 as i32);
    }
    local = ((devm_kcalloc(dev, (8u64), ((count) as u64), (3264 as u32))) as *mut clk_bulk_data);
    if (!(!(local).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    {
        { { let __v: *mut property = of_find_property((((*(dev)).of_node) as *const device_node), ((b"clock-names\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32)); prop = __v; __v }; { let __v: *const u8 = of_prop_next_string(((prop) as *const property), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8)); name = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *const u8 = of_prop_next_string(((prop) as *const property), name); name = __v; __v }; }
            if !(!(name).is_null()) { break '__kf_loop_1; }
            ((*(local).wrapping_offset((i) as isize))).id = ((devm_kstrdup(dev, name, (3264 as u32))) as *const u8);
            if (!(!(((*(local).wrapping_offset((i) as isize))).id).is_null())) {
                devm_kfree(dev, ((local) as *const core::ffi::c_void));
                return ((12 as i32)).wrapping_neg();
            }
            { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
        }
    }
    ret = devm_clk_bulk_get(dev, count, local);
    if (ret) != 0 {
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (count))) { break '__kf_loop_2; }
                devm_kfree(dev, ((((((*(local).wrapping_offset((i) as isize))).id) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
            }
        }
        devm_kfree(dev, ((local) as *const core::ffi::c_void));
        return ret;
    }
    (*(bulk)) = local;
    return count;
}

// source line 255
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_clk_bulk_get_clock(mut bulk: *mut clk_bulk_data, mut count: i32, mut name: *const u8) -> *mut clk {
    let mut i: i32 = 0 as i32;
    let mut n: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    snprintf((((&raw mut (n))) as *mut u8), (32u64), ((b"%s_clk\0".as_ptr()) as *const u8), name);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((!(bulk).is_null()) && (((i) < (count))))) { break '__kf_loop_1; }
            if (((!((strcmp(((*(bulk).wrapping_offset((i) as isize))).id, name)) != 0))) || ((!((strcmp(((*(bulk).wrapping_offset((i) as isize))).id, (((((&raw mut (n))) as *mut u8)) as *const u8))) != 0)))) {
                return ((*(bulk).wrapping_offset((i) as isize))).clk;
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
}

// source line 272
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_clk_get(mut pdev: *mut platform_device, mut name: *const u8) -> *mut clk {
    let mut clk: *mut clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
    let mut name2: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    clk = devm_clk_get((((&raw mut (*(pdev)).dev)) as *mut device), name);
    if (((!(__kforge_is_err(((clk) as *const core::ffi::c_void))))) || (((__kforge_ptr_err(((clk) as *const core::ffi::c_void))) == (((((517 as i32)).wrapping_neg()) as i64))))) {
        return clk;
    }
    snprintf((((&raw mut (name2))) as *mut u8), (32u64), ((b"%s_clk\0".as_ptr()) as *const u8), name);
    clk = devm_clk_get((((&raw mut (*(pdev)).dev)) as *mut device), (((((&raw mut (name2))) as *mut u8)) as *const u8));
    if (!(__kforge_is_err(((clk) as *const core::ffi::c_void)))) {
        { {
}
_dev_warn((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"Using legacy clk name binding.  Use \"%s\" instead of \"%s\"\n\0".as_ptr()) as *const u8), name, (((&raw mut (name2))) as *mut u8));
 };
    }
    return clk;
}

// source line 291
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_ioremap(mut pdev: *mut platform_device, mut name: *const u8, mut dbgname: *const u8) -> *mut core::ffi::c_void {
    let mut res: *mut resource = (core::ptr::null_mut::<core::ffi::c_void>() as *mut resource);
    let mut size: u64 = 0 as u64;
    let mut ptr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if !(name).is_null() {
        res = platform_get_resource_byname(pdev, (((512 as i32)) as u32), name);
    } else {
        res = platform_get_resource(pdev, (((512 as i32)) as u32), (0 as u32));
    }
    if (!(!(res).is_null())) {
        {  };
        return __kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64);
    }
    size = resource_size(((res) as *const resource));
    ptr = devm_ioremap((((&raw mut (*(pdev)).dev)) as *mut device), (*(res)).start, size);
    if (!(!(ptr).is_null())) {
        { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"[%s:%d] failed to ioremap: %s\n\0".as_ptr()) as *const u8), ((b"msm_ioremap\0".as_ptr()) as *const u8), (313 as i32), name);
 };
        return __kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64);
    }
    if reglog {
        {  };
    }
    return ptr;
}

// source line 324
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_iomap_size(mut pdev: *mut platform_device, mut name: *const u8) -> u64 {
    let mut res: *mut resource = (core::ptr::null_mut::<core::ffi::c_void>() as *mut resource);
    if !(name).is_null() {
        res = platform_get_resource_byname(pdev, (((512 as i32)) as u32), name);
    } else {
        res = platform_get_resource(pdev, (((512 as i32)) as u32), (0 as u32));
    }
    if (!(!(res).is_null())) {
        {  };
        return (0 as u64);
    }
    return resource_size(((res) as *const resource));
}

// source line 342
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_get_phys_addr(mut pdev: *mut platform_device, mut name: *const u8) -> u64 {
    let mut res: *mut resource = (core::ptr::null_mut::<core::ffi::c_void>() as *mut resource);
    if (!(!(name).is_null())) {
        { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"[%s:%d] invalid block name\n\0".as_ptr()) as *const u8), ((b"msm_get_phys_addr\0".as_ptr()) as *const u8), (347 as i32));
 };
        return (0 as u64);
    }
    res = platform_get_resource_byname(pdev, (((512 as i32)) as u32), name);
    if (!(!(res).is_null())) {
        { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"[%s:%d] failed to get memory resource: %s\n\0".as_ptr()) as *const u8), ((b"msm_get_phys_addr\0".as_ptr()) as *const u8), (353 as i32), name);
 };
        return (0 as u64);
    }
    return (*(res)).start;
}

// source line 360
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_iounmap(mut pdev: *mut platform_device, mut addr: *mut core::ffi::c_void) {
    devm_iounmap((((&raw mut (*(pdev)).dev)) as *mut device), addr);
}

// source line 365
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_writel(mut data: u32, mut addr: *mut core::ffi::c_void) {
    if reglog {
        (0 as i32);
    }
    writel(data, ((addr) as *mut core::ffi::c_void));
}

// source line 372
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_readl(mut addr: *const core::ffi::c_void) -> u32 {
    let mut val: u32 = readl(((addr) as *const core::ffi::c_void));
    if reglog {
        { {
}
_printk(((b"\x013IO:R %pK %08x\n\0".as_ptr()) as *const u8), addr, val) };
    }
    return val;
}

// source line 381
unsafe extern "C" fn msm_irq(mut irq: i32, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut dev: *mut drm_device = ((arg) as *mut drm_device);
    let mut r#priv: *mut msm_drm_private = (((*(dev)).dev_private) as *mut msm_drm_private);
    let mut kms: *mut msm_kms = (*(r#priv)).kms;
    {
        if core::hint::unlikely((!(!(kms).is_null()))) {
            __kabi_asm_msm_drm_c1_msm_drv_4();
            {
                {
                }
                core::hint::unreachable_unchecked();
            }
        }
    }
    return (((*((*(kms)).funcs)).irq).unwrap_unchecked())(kms);
}

// source line 392
unsafe extern "C" fn msm_irq_preinstall(mut dev: *mut drm_device) {
    let mut r#priv: *mut msm_drm_private = (((*(dev)).dev_private) as *mut msm_drm_private);
    let mut kms: *mut msm_kms = (*(r#priv)).kms;
    {
        if core::hint::unlikely((!(!(kms).is_null()))) {
            __kabi_asm_msm_drm_c1_msm_drv_5();
            {
                {
                }
                core::hint::unreachable_unchecked();
            }
        }
    }
    (((*((*(kms)).funcs)).irq_preinstall).unwrap_unchecked())(kms);
}

// source line 402
unsafe extern "C" fn msm_irq_postinstall(mut dev: *mut drm_device) -> i32 {
    let mut r#priv: *mut msm_drm_private = (((*(dev)).dev_private) as *mut msm_drm_private);
    let mut kms: *mut msm_kms = (*(r#priv)).kms;
    {
        if core::hint::unlikely((!(!(kms).is_null()))) {
            __kabi_asm_msm_drm_c1_msm_drv_6();
            {
                {
                }
                core::hint::unreachable_unchecked();
            }
        }
    }
    if ((*((*(kms)).funcs)).irq_postinstall).is_some() {
        return (((*((*(kms)).funcs)).irq_postinstall).unwrap_unchecked())(kms);
    }
    return (0 as i32);
}

// source line 416
unsafe extern "C" fn msm_irq_install(mut dev: *mut drm_device, mut irq: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    if ((irq) == ((2147483648 as u32))) {
        return ((107 as i32)).wrapping_neg();
    }
    msm_irq_preinstall(dev);
    ret = request_irq(irq, Some(msm_irq), (0 as u64), (((*((*(dev)).driver)).name) as *const u8), ((dev) as *mut core::ffi::c_void));
    if (ret) != 0 {
        return ret;
    }
    ret = msm_irq_postinstall(dev);
    if (ret) != 0 {
        free_irq(irq, ((dev) as *mut core::ffi::c_void));
        return ret;
    }
    return (0 as i32);
}

// source line 438
unsafe extern "C" fn msm_irq_uninstall(mut dev: *mut drm_device) {
    let mut r#priv: *mut msm_drm_private = (((*(dev)).dev_private) as *mut msm_drm_private);
    let mut kms: *mut msm_kms = (*(r#priv)).kms;
    (((*((*(kms)).funcs)).irq_uninstall).unwrap_unchecked())(kms);
    free_irq((((*(kms)).irq) as u32), ((dev) as *mut core::ffi::c_void));
}

// source line 462
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_get_src_bpc(mut chroma_format: i32, mut bpc: i32) -> i32 {
    let mut src_bpp: i32 = 0 as i32;
    match ((chroma_format) as i128) {
        0 => '__kf_sw_1: {
            src_bpp = ((bpc).wrapping_mul((3 as i32)));
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            src_bpp = ((bpc).wrapping_mul((2 as i32)));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            src_bpp = { let mut x_: i32 = bpc;
let mut n_: i32 = (3 as i32);
let mut d_: i32 = (2 as i32);
let mut q: i32 = { let __a: i32 = x_; let __b: i32 = d_; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
let mut r: i32 = { let __a: i32 = x_; let __b: i32 = d_; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b };
((((q).wrapping_mul(n_))).wrapping_add({ let __a: i32 = ((r).wrapping_mul(n_)); let __b: i32 = d_; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b })) };
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            src_bpp = ((bpc).wrapping_mul((3 as i32)));
            break '__kf_sw_1;
        },
    }
    return src_bpp;
}

// source line 484
unsafe extern "C" fn msm_drm_uninit(mut dev: *mut device) -> i32 {
    let mut pdev: *mut platform_device = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
    let mut ddev: *mut drm_device = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut drm_device);
    let mut r#priv: *mut msm_drm_private = (((*(ddev)).dev_private) as *mut msm_drm_private);
    let mut kms: *mut msm_kms = (*(r#priv)).kms;
    let mut client_entry: *mut msm_vm_client_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vm_client_entry);
    let mut tmp: *mut msm_vm_client_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vm_client_entry);
    let mut i: i32 = 0 as i32;
    { let mut _wq: *mut workqueue_struct = (*(r#priv)).wq;
__flush_workqueue(_wq);
 };
    pm_runtime_get_sync(dev);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(r#priv)).num_crtcs))) { break '__kf_loop_1; }
            if !(((*((((&raw mut (*(r#priv)).disp_thread)) as *mut msm_drm_thread)).wrapping_offset((i) as isize))).thread).is_null() {
                kthread_flush_worker((((&raw mut ((*((((&raw mut (*(r#priv)).disp_thread)) as *mut msm_drm_thread)).wrapping_offset((i) as isize))).worker)) as *mut kthread_worker));
                kthread_stop(((*((((&raw mut (*(r#priv)).disp_thread)) as *mut msm_drm_thread)).wrapping_offset((i) as isize))).thread);
                ((*((((&raw mut (*(r#priv)).disp_thread)) as *mut msm_drm_thread)).wrapping_offset((i) as isize))).thread = (core::ptr::null_mut::<core::ffi::c_void>() as *mut task_struct);
            }
            if !(((*((((&raw mut (*(r#priv)).event_thread)) as *mut msm_drm_thread)).wrapping_offset((i) as isize))).thread).is_null() {
                kthread_flush_worker((((&raw mut ((*((((&raw mut (*(r#priv)).event_thread)) as *mut msm_drm_thread)).wrapping_offset((i) as isize))).worker)) as *mut kthread_worker));
                kthread_stop(((*((((&raw mut (*(r#priv)).event_thread)) as *mut msm_drm_thread)).wrapping_offset((i) as isize))).thread);
                ((*((((&raw mut (*(r#priv)).event_thread)) as *mut msm_drm_thread)).wrapping_offset((i) as isize))).thread = (core::ptr::null_mut::<core::ffi::c_void>() as *mut task_struct);
            }
        }
    }
    drm_kms_helper_poll_fini(ddev);
    if ((!(kms).is_null()) && (!((*(kms)).funcs).is_null())) {
        (((*((*(kms)).funcs)).debugfs_destroy).unwrap_unchecked())(kms);
    }
    sde_dbg_destroy();
    debugfs_remove((*(r#priv)).debug_root);
    drm_mode_config_cleanup(ddev);
    if (*(r#priv)).registered {
        drm_dev_unregister(ddev);
        (*(r#priv)).registered = ((0 as i32)) != 0;
    }
    drm_atomic_helper_shutdown(ddev);
    msm_irq_uninstall(ddev);
    if ((!(kms).is_null()) && (!((*(kms)).funcs).is_null())) {
        (((*((*(kms)).funcs)).destroy).unwrap_unchecked())(kms);
        (*(r#priv)).kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_kms);
    }
    if (((*(r#priv)).vram).paddr) != 0 {
        let mut attrs: u64 = (16 as u64);
        drm_mm_takedown((((&raw mut ((*(r#priv)).vram).mm)) as *mut drm_mm));
        dma_free_attrs(dev, ((*(r#priv)).vram).size, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), ((*(r#priv)).vram).paddr, attrs);
    }
    component_unbind_all(dev, ((ddev) as *mut core::ffi::c_void));
    pm_runtime_put_sync(dev);
    sde_power_resource_deinit(pdev, (((&raw mut (*(r#priv)).phandle)) as *mut sde_power_handle));
    mutex_lock((((&raw mut (*(r#priv)).vm_client_lock)) as *mut mutex));
    {
        { { let __v: *mut msm_vm_client_entry = { {
}
((((((((*((((&raw mut (*(r#priv)).vm_client_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vm_client_entry) }; client_entry = __v; __v }; { let __v: *mut msm_vm_client_entry = { {
}
(((((((((*(client_entry)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vm_client_entry) }; tmp = __v; __v } };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { { let __v: *mut msm_vm_client_entry = tmp; client_entry = __v; __v }; { let __v: *mut msm_vm_client_entry = { {
}
(((((((((*(tmp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vm_client_entry) }; tmp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(client_entry)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(r#priv)).vm_client_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
            list_del((((&raw mut (*(client_entry)).list)) as *mut list_head));
            kfree(((client_entry) as *const core::ffi::c_void));
        }
    }
    mutex_unlock((((&raw mut (*(r#priv)).vm_client_lock)) as *mut mutex));
    msm_mdss_destroy(ddev);
    destroy_workqueue((*(r#priv)).wq);
    drm_dev_put(ddev);
    return (0 as i32);
}

// source line 576
unsafe extern "C" fn get_mdp_ver(mut pdev: *mut platform_device) -> i32 {
    static match_types: [of_device_id; 3] = unsafe { { let mut __init: [of_device_id; 3] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 109u8;
__init[0].compatible[6] = 100u8;
__init[0].compatible[7] = 115u8;
__init[0].compatible[8] = 115u8;
__init[0].compatible[9] = 95u8;
__init[0].compatible[10] = 109u8;
__init[0].compatible[11] = 100u8;
__init[0].compatible[12] = 112u8;
__init[0].data = (((((5 as i32)) as *mut core::ffi::c_void)) as *const core::ffi::c_void);
__init[1].compatible[0] = 113u8;
__init[1].compatible[1] = 99u8;
__init[1].compatible[2] = 111u8;
__init[1].compatible[3] = 109u8;
__init[1].compatible[4] = 44u8;
__init[1].compatible[5] = 115u8;
__init[1].compatible[6] = 100u8;
__init[1].compatible[7] = 101u8;
__init[1].compatible[8] = 45u8;
__init[1].compatible[9] = 107u8;
__init[1].compatible[10] = 109u8;
__init[1].compatible[11] = 115u8;
__init[1].data = (((((3 as i32)) as *mut core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    let mut dev: *mut device = (((&raw mut (*(pdev)).dev)) as *mut device);
    let mut r#match: *const of_device_id = of_match_node((((&raw const (match_types))) as *const of_device_id), (((*(dev)).of_node) as *const device_node));
    if !(r#match).is_null() {
        return (((((*(r#match)).data) as u64)) as i32);
    }
    return (4 as i32);
}

// source line 599
unsafe extern "C" fn msm_init_vram(mut dev: *mut drm_device) -> i32 {
    let mut r#priv: *mut msm_drm_private = (((*(dev)).dev_private) as *mut msm_drm_private);
    let mut node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut size: u64 = (0 as u64);
    let mut ret: i32 = (0 as i32);
    node = of_parse_phandle((((*((*(dev)).dev)).of_node) as *const device_node), ((b"memory-region\0".as_ptr()) as *const u8), (0 as i32));
    if !(node).is_null() {
        let mut r: resource = core::mem::zeroed::<resource>();
        ret = of_address_to_resource(node, (0 as i32), (((&raw mut (r))) as *mut resource));
        of_node_put(node);
        if (ret) != 0 {
            return ret;
        }
        size = (((r).end).wrapping_sub((r).start));
        { {
}
_printk(((b"\x016[drm] using VRAM carveout: %lx@%pa\n\0".as_ptr()) as *const u8), size, (((&raw mut (r).start)) as *mut u64)) };
    } else {
    }
    if (size) != 0 {
        let mut attrs: u64 = (0 as u64);
        let mut p: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        ((*(r#priv)).vram).size = size;
        drm_mm_init((((&raw mut ((*(r#priv)).vram).mm)) as *mut drm_mm), (0 as u64), ((((size) >> (((12 as i32)) as u32))).wrapping_sub((((1 as i32)) as u64))));
        {
            spinlock_check((((&raw mut ((*(r#priv)).vram).lock)) as *mut spinlock));
            (*((((&raw mut ((*(r#priv)).vram).lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
        }
        { let __old = attrs; let __nv = (__old | ((16 as u64))); attrs = __nv; __nv };
        { let __old = attrs; let __nv = (__old | ((4 as u64))); attrs = __nv; __nv };
        p = dma_alloc_attrs((*(dev)).dev, size, (((&raw mut ((*(r#priv)).vram).paddr)) as *mut u64), (3264 as u32), attrs);
        if (!(!(p).is_null())) {
            { {
}
_dev_err((((*(dev)).dev) as *const device), ((b"[%s:%d] failed to allocate VRAM\n\0".as_ptr()) as *const u8), ((b"msm_init_vram\0".as_ptr()) as *const u8), (665 as i32));
 };
            ((*(r#priv)).vram).paddr = (0 as u64);
            return ((12 as i32)).wrapping_neg();
        }
        { {
}
_dev_info((((*(dev)).dev) as *const device), ((b"VRAM: %08x->%08x\n\0".as_ptr()) as *const u8), ((((*(r#priv)).vram).paddr) as u32), ((((((*(r#priv)).vram).paddr).wrapping_add(size))) as u32));
 };
    }
    return ret;
}

// source line 679
unsafe extern "C" fn msm_component_bind_all(mut dev: *mut device, mut drm_dev: *mut drm_device) -> i32 {
    let mut ret: i32 = component_bind_all(dev, ((drm_dev) as *mut core::ffi::c_void));
    if (ret) != 0 {
        __drm_err(((b"component_bind_all failed: %d\n\0".as_ptr()) as *const u8), ret);
    }
    return ret;
}

// source line 698
unsafe extern "C" fn msm_drm_display_thread_create(mut r#priv: *mut msm_drm_private, mut ddev: *mut drm_device, mut dev: *mut device) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(r#priv)).num_crtcs))) { break '__kf_loop_1; }
            ((*((((&raw mut (*(r#priv)).disp_thread)) as *mut msm_drm_thread)).wrapping_offset((i) as isize))).crtc_id = ((*((*((((&raw mut (*(r#priv)).crtcs)) as *mut *mut drm_crtc)).wrapping_offset((i) as isize)))).base).id;
            {
                static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
                __kthread_init_worker((((&raw mut ((*((((&raw mut (*(r#priv)).disp_thread)) as *mut msm_drm_thread)).wrapping_offset((i) as isize))).worker)) as *mut kthread_worker), ((b"(&priv->disp_thread[i].worker)->lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
            }
            ((*((((&raw mut (*(r#priv)).disp_thread)) as *mut msm_drm_thread)).wrapping_offset((i) as isize))).dev = ddev;
            ((*((((&raw mut (*(r#priv)).disp_thread)) as *mut msm_drm_thread)).wrapping_offset((i) as isize))).thread = { let mut __k: *mut task_struct = kthread_create_on_node(Some(kthread_worker_fn), (((((&raw mut ((*((((&raw mut (*(r#priv)).disp_thread)) as *mut msm_drm_thread)).wrapping_offset((i) as isize))).worker)) as *mut kthread_worker)) as *mut core::ffi::c_void), ((1 as i32)).wrapping_neg(), ((b"crtc_commit:%d\0".as_ptr()) as *mut u8), ((*((((&raw mut (*(r#priv)).disp_thread)) as *mut msm_drm_thread)).wrapping_offset((i) as isize))).crtc_id);
if (!(__kforge_is_err(((__k) as *const core::ffi::c_void)))) {
    wake_up_process(__k);
}
__k };
            {
                memset((((((&raw mut (*(r#priv)).thread_priority_work)) as *mut kthread_work)) as *mut core::ffi::c_void), (0 as i32), (40u64));
                INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(r#priv)).thread_priority_work)) as *mut kthread_work))).node)) as *mut list_head));
                (*((((&raw mut (*(r#priv)).thread_priority_work)) as *mut kthread_work))).func = Some(msm_drm_display_thread_priority_worker);
            }
            kthread_queue_work((((&raw mut ((*((((&raw mut (*(r#priv)).disp_thread)) as *mut msm_drm_thread)).wrapping_offset((i) as isize))).worker)) as *mut kthread_worker), (((&raw mut (*(r#priv)).thread_priority_work)) as *mut kthread_work));
            kthread_flush_work((((&raw mut (*(r#priv)).thread_priority_work)) as *mut kthread_work));
            if __kforge_is_err(((((*((((&raw mut (*(r#priv)).disp_thread)) as *mut msm_drm_thread)).wrapping_offset((i) as isize))).thread) as *const core::ffi::c_void)) {
                { {
}
_dev_err(((dev) as *const device), ((b"[%s:%d] failed to create crtc_commit kthread\n\0".as_ptr()) as *const u8), ((b"msm_drm_display_thread_create\0".as_ptr()) as *const u8), (718 as i32));
 };
                ((*((((&raw mut (*(r#priv)).disp_thread)) as *mut msm_drm_thread)).wrapping_offset((i) as isize))).thread = (core::ptr::null_mut::<core::ffi::c_void>() as *mut task_struct);
            }
            ((*((((&raw mut (*(r#priv)).event_thread)) as *mut msm_drm_thread)).wrapping_offset((i) as isize))).crtc_id = ((*((*((((&raw mut (*(r#priv)).crtcs)) as *mut *mut drm_crtc)).wrapping_offset((i) as isize)))).base).id;
            {
                static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
                __kthread_init_worker((((&raw mut ((*((((&raw mut (*(r#priv)).event_thread)) as *mut msm_drm_thread)).wrapping_offset((i) as isize))).worker)) as *mut kthread_worker), ((b"(&priv->event_thread[i].worker)->lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
            }
            ((*((((&raw mut (*(r#priv)).event_thread)) as *mut msm_drm_thread)).wrapping_offset((i) as isize))).dev = ddev;
            ((*((((&raw mut (*(r#priv)).event_thread)) as *mut msm_drm_thread)).wrapping_offset((i) as isize))).thread = { let mut __k: *mut task_struct = kthread_create_on_node(Some(kthread_worker_fn), (((((&raw mut ((*((((&raw mut (*(r#priv)).event_thread)) as *mut msm_drm_thread)).wrapping_offset((i) as isize))).worker)) as *mut kthread_worker)) as *mut core::ffi::c_void), ((1 as i32)).wrapping_neg(), ((b"crtc_event:%d\0".as_ptr()) as *mut u8), ((*((((&raw mut (*(r#priv)).event_thread)) as *mut msm_drm_thread)).wrapping_offset((i) as isize))).crtc_id);
if (!(__kforge_is_err(((__k) as *const core::ffi::c_void)))) {
    wake_up_process(__k);
}
__k };
            {
                memset((((((&raw mut (*(r#priv)).thread_priority_work)) as *mut kthread_work)) as *mut core::ffi::c_void), (0 as i32), (40u64));
                INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(r#priv)).thread_priority_work)) as *mut kthread_work))).node)) as *mut list_head));
                (*((((&raw mut (*(r#priv)).thread_priority_work)) as *mut kthread_work))).func = Some(msm_drm_display_thread_priority_worker);
            }
            kthread_queue_work((((&raw mut ((*((((&raw mut (*(r#priv)).event_thread)) as *mut msm_drm_thread)).wrapping_offset((i) as isize))).worker)) as *mut kthread_worker), (((&raw mut (*(r#priv)).thread_priority_work)) as *mut kthread_work));
            kthread_flush_work((((&raw mut (*(r#priv)).thread_priority_work)) as *mut kthread_work));
            if __kforge_is_err(((((*((((&raw mut (*(r#priv)).event_thread)) as *mut msm_drm_thread)).wrapping_offset((i) as isize))).thread) as *const core::ffi::c_void)) {
                { {
}
_dev_err(((dev) as *const device), ((b"[%s:%d] failed to create crtc_event kthread\n\0".as_ptr()) as *const u8), ((b"msm_drm_display_thread_create\0".as_ptr()) as *const u8), (743 as i32));
 };
                ((*((((&raw mut (*(r#priv)).event_thread)) as *mut msm_drm_thread)).wrapping_offset((i) as isize))).thread = (core::ptr::null_mut::<core::ffi::c_void>() as *mut task_struct);
            }
            if (((!(!(((*((((&raw mut (*(r#priv)).disp_thread)) as *mut msm_drm_thread)).wrapping_offset((i) as isize))).thread).is_null()))) || ((!(!(((*((((&raw mut (*(r#priv)).event_thread)) as *mut msm_drm_thread)).wrapping_offset((i) as isize))).thread).is_null())))) {
                {
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
                        if !(((i) >= ((0 as i32)))) { break '__kf_loop_2; }
                        if !(((*((((&raw mut (*(r#priv)).disp_thread)) as *mut msm_drm_thread)).wrapping_offset((i) as isize))).thread).is_null() {
                            kthread_stop(((*((((&raw mut (*(r#priv)).disp_thread)) as *mut msm_drm_thread)).wrapping_offset((i) as isize))).thread);
                            ((*((((&raw mut (*(r#priv)).disp_thread)) as *mut msm_drm_thread)).wrapping_offset((i) as isize))).thread = (core::ptr::null_mut::<core::ffi::c_void>() as *mut task_struct);
                        }
                        if !(((*((((&raw mut (*(r#priv)).event_thread)) as *mut msm_drm_thread)).wrapping_offset((i) as isize))).thread).is_null() {
                            kthread_stop(((*((((&raw mut (*(r#priv)).event_thread)) as *mut msm_drm_thread)).wrapping_offset((i) as isize))).thread);
                            ((*((((&raw mut (*(r#priv)).event_thread)) as *mut msm_drm_thread)).wrapping_offset((i) as isize))).thread = (core::ptr::null_mut::<core::ffi::c_void>() as *mut task_struct);
                        }
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
        }
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __kthread_init_worker((((&raw mut (*(r#priv)).pp_event_worker)) as *mut kthread_worker), ((b"(&priv->pp_event_worker)->lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    (*(r#priv)).pp_event_thread = { let mut __k: *mut task_struct = kthread_create_on_node(Some(kthread_worker_fn), (((((&raw mut (*(r#priv)).pp_event_worker)) as *mut kthread_worker)) as *mut core::ffi::c_void), ((1 as i32)).wrapping_neg(), ((b"pp_event\0".as_ptr()) as *mut u8));
if (!(__kforge_is_err(((__k) as *const core::ffi::c_void)))) {
    wake_up_process(__k);
}
__k };
    {
        memset((((((&raw mut (*(r#priv)).thread_priority_work)) as *mut kthread_work)) as *mut core::ffi::c_void), (0 as i32), (40u64));
        INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(r#priv)).thread_priority_work)) as *mut kthread_work))).node)) as *mut list_head));
        (*((((&raw mut (*(r#priv)).thread_priority_work)) as *mut kthread_work))).func = Some(msm_drm_display_thread_priority_worker);
    }
    kthread_queue_work((((&raw mut (*(r#priv)).pp_event_worker)) as *mut kthread_worker), (((&raw mut (*(r#priv)).thread_priority_work)) as *mut kthread_work));
    kthread_flush_work((((&raw mut (*(r#priv)).thread_priority_work)) as *mut kthread_work));
    if __kforge_is_err((((*(r#priv)).pp_event_thread) as *const core::ffi::c_void)) {
        { {
}
_dev_err(((dev) as *const device), ((b"[%s:%d] failed to create pp_event kthread\n\0".as_ptr()) as *const u8), ((b"msm_drm_display_thread_create\0".as_ptr()) as *const u8), (780 as i32));
 };
        ret = ((__kforge_ptr_err((((*(r#priv)).pp_event_thread) as *const core::ffi::c_void))) as i32);
        (*(r#priv)).pp_event_thread = (core::ptr::null_mut::<core::ffi::c_void>() as *mut task_struct);
        return ret;
    }
    return (0 as i32);
}

// source line 789
unsafe extern "C" fn _msm_drm_component_init_helper(mut r#priv: *mut msm_drm_private, mut ddev: *mut drm_device, mut dev: *mut device, mut pdev: *mut platform_device) -> *mut msm_kms {
    let mut ret: i32 = 0 as i32;
    let mut kms: *mut msm_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_kms);
    match ((get_mdp_ver(pdev)) as i128) {
        4 => '__kf_sw_1: {
            kms = mdp4_kms_init(ddev);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            kms = mdp5_kms_init(ddev);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            kms = sde_kms_init(ddev);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            kms = ((__kforge_err_ptr((((((19 as i32)).wrapping_neg()) as i64)) as i64)) as *mut msm_kms);
            break '__kf_sw_1;
        },
    }
    if IS_ERR_OR_NULL(((kms) as *const core::ffi::c_void)) {
        { {
}
_dev_err(((dev) as *const device), ((b"[%s:%d] failed to load kms\n\0".as_ptr()) as *const u8), ((b"_msm_drm_component_init_helper\0".as_ptr()) as *const u8), (819 as i32));
 };
        return kms;
    }
    (*(r#priv)).kms = kms;
    ((*(ddev)).mode_config).funcs = (((&raw const (mode_config_funcs))) as *const drm_mode_config_funcs);
    ret = (((*((*(kms)).funcs)).hw_init).unwrap_unchecked())(kms);
    if (ret) != 0 {
        { {
}
_dev_err(((dev) as *const device), ((b"[%s:%d] kms hw init failed: %d\n\0".as_ptr()) as *const u8), ((b"_msm_drm_component_init_helper\0".as_ptr()) as *const u8), (835 as i32), ret);
 };
        return ((__kforge_err_ptr((((ret) as i64)) as i64)) as *mut msm_kms);
    }
    return kms;
}

// source line 842
unsafe extern "C" fn msm_drm_device_init(mut pdev: *mut platform_device, mut drv: *mut drm_driver) -> i32 {
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut ddev: *mut drm_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_device);
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_priv_alloc_fail: {
        '__lbl_power_init_fail: {
            '__lbl_dbg_init_fail: {
                '__lbl_pm_runtime_error: {
                    dev = (((&raw mut (*(pdev)).dev)) as *mut device);
                    ddev = drm_dev_alloc(((drv) as *const drm_driver), dev);
                    if __kforge_is_err(((ddev) as *const core::ffi::c_void)) {
                        { {
}
_dev_err(((dev) as *const device), ((b"[%s:%d] failed to allocate drm_device\n\0".as_ptr()) as *const u8), ((b"msm_drm_device_init\0".as_ptr()) as *const u8), (852 as i32));
 };
                        return ((__kforge_ptr_err(((ddev) as *const core::ffi::c_void))) as i32);
                    }
                    drm_mode_config_init(ddev);
                    platform_set_drvdata(pdev, ((ddev) as *mut core::ffi::c_void));
                    r#priv = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((5760u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((5760u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut msm_drm_private);
                    if (!(!(r#priv).is_null())) {
                        ret = ((12 as i32)).wrapping_neg();
                        break '__lbl_priv_alloc_fail;
                    }
                    (*(ddev)).dev_private = ((r#priv) as *mut core::ffi::c_void);
                    (*(r#priv)).dev = ddev;
                    ret = sde_power_resource_init(pdev, (((&raw mut (*(r#priv)).phandle)) as *mut sde_power_handle));
                    if (ret) != 0 {
                        { {
}
_printk(((b"\x013sde power resource init failed\n\0".as_ptr()) as *const u8)) };
                        break '__lbl_power_init_fail;
                    }
                    ret = sde_dbg_init((((&raw mut (*(pdev)).dev)) as *mut device));
                    if (ret) != 0 {
                        { {
}
_dev_err(((dev) as *const device), ((b"[%s:%d] failed to init sde dbg: %d\n\0".as_ptr()) as *const u8), ((b"msm_drm_device_init\0".as_ptr()) as *const u8), (876 as i32), ret);
 };
                        break '__lbl_dbg_init_fail;
                    }
                    pm_runtime_enable(dev);
                    ret = pm_runtime_resume_and_get(dev);
                    if ((ret) < ((0 as i32))) {
                        { {
}
_dev_err(((dev) as *const device), ((b"[%s:%d] failed to enable power resource %d\n\0".as_ptr()) as *const u8), ((b"msm_drm_device_init\0".as_ptr()) as *const u8), (884 as i32), ret);
 };
                        break '__lbl_pm_runtime_error;
                    }
                    {
                        i = (0 as i32);
                        let mut __kf_first_1: bool = true;
                        '__kf_loop_1: loop {
                            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
                            sde_power_data_bus_set_quota((((&raw mut (*(r#priv)).phandle)) as *mut sde_power_handle), ((i) as u32), (3000000000 as u64), (3000000000 as u64));
                        }
                    }
                    if of_property_read_bool((((*(dev)).of_node) as *const device_node), ((b"wake_up_capable\0".as_ptr()) as *const u8)) {
                        device_set_wakeup_capable(dev, ((1 as i32)) != 0);
                        ret = device_set_wakeup_enable(dev, ((1 as i32)) != 0);
                        if ((ret) < ((0 as i32))) {
                            { {
}
_dev_err(((dev) as *const device), ((b"[%s:%d] failed to enable wakeup on device  %d\n\0".as_ptr()) as *const u8), ((b"msm_drm_device_init\0".as_ptr()) as *const u8), (897 as i32), ret);
 };
                            device_set_wakeup_capable(dev, ((0 as i32)) != 0);
                            ret = (0 as i32);
                        }
                    }
                    return ret;
                } // label: pm_runtime_error
                sde_dbg_destroy();
            } // label: dbg_init_fail
            sde_power_resource_deinit(pdev, (((&raw mut (*(r#priv)).phandle)) as *mut sde_power_handle));
        } // label: power_init_fail
    } // label: priv_alloc_fail
    drm_dev_put(ddev);
    return ret;
    0 as i32
}

// source line 915
unsafe extern "C" fn msm_drm_component_init(mut dev: *mut device) -> i32 {
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut ddev: *mut drm_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_device);
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut kms: *mut msm_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_kms);
    let mut ret: i32 = 0 as i32;
    let mut crtc: *mut drm_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    let mut _res: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__1: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__2: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__3: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__4: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__5: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_mdss_init_fail: {
        '__lbl_bind_fail: {
            '__lbl_fail: {
                pdev = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
                ddev = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut drm_device);
                r#priv = (((*(ddev)).dev_private) as *mut msm_drm_private);
                kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_kms);
                ret = msm_mdss_init(ddev);
                if (ret) != 0 {
                    break '__lbl_mdss_init_fail;
                }
                (*(r#priv)).wq = { { let mut _res: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = alloc_workqueue_noprof(((b"msm_drm\0".as_ptr()) as *const u8), (((131074 as i32)) as u32), (1 as i32));
    {
    }
} else {
    _res = alloc_workqueue_noprof(((b"msm_drm\0".as_ptr()) as *const u8), (((131074 as i32)) as u32), (1 as i32));
}
_res } };
                {
                    __init_waitqueue_head((((&raw mut (*(r#priv)).pending_crtcs_event)) as *mut wait_queue_head), ((b"&priv->pending_crtcs_event\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
                }
                INIT_LIST_HEAD((((&raw mut (*(r#priv)).client_event_list)) as *mut list_head));
                INIT_LIST_HEAD((((&raw mut (*(r#priv)).inactive_list)) as *mut list_head));
                INIT_LIST_HEAD((((&raw mut (*(r#priv)).vm_client_list)) as *mut list_head));
                INIT_LIST_HEAD((((&raw mut (*(r#priv)).fence_error_client_list)) as *mut list_head));
                {
                    {
                        __init_rwsem((((&raw mut (*((((&raw mut (*(r#priv)).component_notifier_list)) as *mut blocking_notifier_head))).rwsem)) as *mut rw_semaphore), ((b"&(&priv->component_notifier_list)->rwsem\0".as_ptr()) as *const u8), (((&raw mut (__key__1))) as *mut lock_class_key));
                    }
                    (*((((&raw mut (*(r#priv)).component_notifier_list)) as *mut blocking_notifier_head))).head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut notifier_block);
                }
                {
                    __mutex_init((((&raw mut (*(r#priv)).mm_lock)) as *mut mutex), ((b"&priv->mm_lock\0".as_ptr()) as *const u8), (((&raw mut (__key__2))) as *mut lock_class_key));
                }
                {
                    __mutex_init((((&raw mut (*(r#priv)).struct_mutex)) as *mut mutex), ((b"&priv->struct_mutex\0".as_ptr()) as *const u8), (((&raw mut (__key__3))) as *mut lock_class_key));
                }
                {
                    __mutex_init((((&raw mut (*(r#priv)).vm_client_lock)) as *mut mutex), ((b"&priv->vm_client_lock\0".as_ptr()) as *const u8), (((&raw mut (__key__4))) as *mut lock_class_key));
                }
                {
                    __mutex_init((((&raw mut (*(r#priv)).fence_error_client_lock)) as *mut mutex), ((b"&priv->fence_error_client_lock\0".as_ptr()) as *const u8), (((&raw mut (__key__5))) as *mut lock_class_key));
                }
                ret = msm_component_bind_all(dev, ddev);
                if ((ret) == (((517 as i32)).wrapping_neg())) {
                    destroy_workqueue((*(r#priv)).wq);
                    return ret;
                } else {
                    if (ret) != 0 {
                        break '__lbl_bind_fail;
                    }
                }
                ret = msm_init_vram(ddev);
                if (ret) != 0 {
                    break '__lbl_fail;
                }
                ((*(ddev)).mode_config).funcs = (((&raw const (mode_config_funcs))) as *const drm_mode_config_funcs);
                ((*(ddev)).mode_config).helper_private = (((&raw const (mode_config_helper_funcs))) as *const drm_mode_config_helper_funcs);
                kms = _msm_drm_component_init_helper(r#priv, ddev, dev, pdev);
                if IS_ERR_OR_NULL(((kms) as *const core::ffi::c_void)) {
                    { {
}
_dev_err(((dev) as *const device), ((b"[%s:%d] msm_drm_component_init_helper failed\n\0".as_ptr()) as *const u8), ((b"msm_drm_component_init\0".as_ptr()) as *const u8), (960 as i32));
 };
                    break '__lbl_fail;
                }
                msm_drm_notify_components(ddev, (0 as u32));
                sde_rotator_register();
                sde_rotator_smmu_driver_register();
                ret = msm_drm_display_thread_create(r#priv, ddev, dev);
                if (ret) != 0 {
                    { {
}
_dev_err(((dev) as *const device), ((b"[%s:%d] msm_drm_display_thread_create failed\n\0".as_ptr()) as *const u8), ((b"msm_drm_component_init\0".as_ptr()) as *const u8), (971 as i32));
 };
                    break '__lbl_fail;
                }
                ret = drm_vblank_init(ddev, (*(r#priv)).num_crtcs);
                if ((ret) < ((0 as i32))) {
                    { {
}
_dev_err(((dev) as *const device), ((b"[%s:%d] failed to initialize vblank\n\0".as_ptr()) as *const u8), ((b"msm_drm_component_init\0".as_ptr()) as *const u8), (977 as i32));
 };
                    break '__lbl_fail;
                }
                {
                    crtc = { {
}
((((((((*((((&raw mut ((*(ddev)).mode_config).crtc_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_crtc) };
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut drm_crtc = { {
}
(((((((((*(crtc)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_crtc) }; crtc = __v; __v }; }
                        if !((!((list_is_head((((((&raw mut (*(crtc)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*(ddev)).mode_config).crtc_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                        drm_crtc_vblank_reset(crtc);
                    }
                }
                if !(kms).is_null() {
                    ret = pm_runtime_resume_and_get(dev);
                    if ((ret) < ((0 as i32))) {
                        { {
}
_dev_err(((dev) as *const device), ((b"[%s:%d] failed to enable power resource %d\n\0".as_ptr()) as *const u8), ((b"msm_drm_component_init\0".as_ptr()) as *const u8), (987 as i32), ret);
 };
                        break '__lbl_fail;
                    }
                    ret = msm_irq_install(ddev, ((platform_get_irq(pdev, (0 as u32))) as u32));
                    msm_sde_qtimer_install(dev);
                    pm_runtime_put_sync(dev);
                    if ((ret) < ((0 as i32))) {
                        { {
}
_dev_err(((dev) as *const device), ((b"[%s:%d] failed to install IRQ handler\n\0".as_ptr()) as *const u8), ((b"msm_drm_component_init\0".as_ptr()) as *const u8), (999 as i32));
 };
                        break '__lbl_fail;
                    }
                }
                drm_mode_config_reset(ddev);
                if ((((!(kms).is_null()) && (!((*(kms)).funcs).is_null()))) && (((*((*(kms)).funcs)).cont_splash_config).is_some())) {
                    ret = (((*((*(kms)).funcs)).cont_splash_config).unwrap_unchecked())(kms, (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_atomic_commit));
                    if (ret) != 0 {
                        { {
}
_dev_err(((dev) as *const device), ((b"[%s:%d] kms cont_splash config failed.\n\0".as_ptr()) as *const u8), ((b"msm_drm_component_init\0".as_ptr()) as *const u8), (1009 as i32));
 };
                        break '__lbl_fail;
                    }
                }
                ret = drm_dev_register(ddev, (0 as u64));
                if (ret) != 0 {
                    break '__lbl_fail;
                }
                (*(r#priv)).registered = ((1 as i32)) != 0;
                if (!(!((*(r#priv)).fbdev).is_null())) {
                    ret = drm_client_init(ddev, (((&raw mut (*(kms)).client)) as *mut drm_client_dev), ((b"kms_client\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *const drm_client_funcs));
                    if (ret) != 0 {
                        __drm_err(((b"failed to init kms_client: %d\n\0".as_ptr()) as *const u8), ret);
                        ((*(kms)).client).dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_device);
                        break '__lbl_fail;
                    }
                    drm_client_register((((&raw mut (*(kms)).client)) as *mut drm_client_dev));
                }
                ret = sde_dbg_debugfs_register(dev);
                if (ret) != 0 {
                    { {
}
_dev_err(((dev) as *const device), ((b"[%s:%d] failed to reg sde dbg debugfs: %d\n\0".as_ptr()) as *const u8), ((b"msm_drm_component_init\0".as_ptr()) as *const u8), (1038 as i32), ret);
 };
                    break '__lbl_fail;
                }
                if ((((!(kms).is_null()) && (!((*(kms)).funcs).is_null()))) && (((*((*(kms)).funcs)).postinit).is_some())) {
                    ret = (((*((*(kms)).funcs)).postinit).unwrap_unchecked())(kms);
                    if (ret) != 0 {
                        { {
}
_printk(((b"\x013kms post init failed: %d\n\0".as_ptr()) as *const u8), ret) };
                        break '__lbl_fail;
                    }
                }
                drm_kms_helper_poll_init(ddev);
                return (0 as i32);
            } // label: fail
            msm_drm_uninit(dev);
            return ret;
        } // label: bind_fail
        msm_mdss_destroy(ddev);
    } // label: mdss_init_fail
    sde_dbg_destroy();
    sde_power_resource_deinit(pdev, (((&raw mut (*(r#priv)).phandle)) as *mut sde_power_handle));
    drm_dev_put(ddev);
    return ret;
    0 as i32
}

// source line 1068
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_atomic_flush_display_threads(mut r#priv: *mut msm_drm_private) {
    let mut i: i32 = 0 as i32;
    if (!(!(r#priv).is_null())) {
        { {
}
_printk(((b"\x013[sde error]invalid private data\n\0".as_ptr()) as *const u8)) };
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(r#priv)).num_crtcs))) { break '__kf_loop_1; }
            if !(((*((((&raw mut (*(r#priv)).disp_thread)) as *mut msm_drm_thread)).wrapping_offset((i) as isize))).thread).is_null() {
                kthread_flush_worker((((&raw mut ((*((((&raw mut (*(r#priv)).disp_thread)) as *mut msm_drm_thread)).wrapping_offset((i) as isize))).worker)) as *mut kthread_worker));
            }
            if !(((*((((&raw mut (*(r#priv)).event_thread)) as *mut msm_drm_thread)).wrapping_offset((i) as isize))).thread).is_null() {
                kthread_flush_worker((((&raw mut ((*((((&raw mut (*(r#priv)).event_thread)) as *mut msm_drm_thread)).wrapping_offset((i) as isize))).worker)) as *mut kthread_worker));
            }
        }
    }
    kthread_flush_worker((((&raw mut (*(r#priv)).pp_event_worker)) as *mut kthread_worker));
}

// source line 1091
unsafe extern "C" fn context_init(mut dev: *mut drm_device, mut file: *mut drm_file) -> i32 {
    let mut ctx: *mut msm_file_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_file_private);
    ctx = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((56u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((56u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut msm_file_private);
    if (!(!(ctx).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(ctx)).power_lock)) as *mut mutex), ((b"&ctx->power_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    (*(file)).driver_priv = ((ctx) as *mut core::ffi::c_void);
    if ((!(dev).is_null()) && (!((*(dev)).dev_private).is_null())) {
        let mut r#priv: *mut msm_drm_private = (((*(dev)).dev_private) as *mut msm_drm_private);
        let mut kms: *mut msm_kms = (*(r#priv)).kms;
        if ((((!(kms).is_null()) && (!((*(kms)).funcs).is_null()))) && (((*((*(kms)).funcs)).postopen).is_some())) {
            (((*((*(kms)).funcs)).postopen).unwrap_unchecked())(kms, file);
        }
    }
    return (0 as i32);
}

// source line 1115
unsafe extern "C" fn msm_open(mut dev: *mut drm_device, mut file: *mut drm_file) -> i32 {
    return context_init(dev, file);
}

// source line 1120
unsafe extern "C" fn context_close(mut ctx: *mut msm_file_private) {
    kfree(((ctx) as *const core::ffi::c_void));
}

// source line 1125
unsafe extern "C" fn msm_drm_release(mut dev: *mut drm_device) {
    let mut r#priv: *mut msm_drm_private = (((*(dev)).dev_private) as *mut msm_drm_private);
    let mut pdev: *mut platform_device = { {
}
((((((((*(dev)).dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
    (*(dev)).dev_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    kfree(((r#priv) as *const core::ffi::c_void));
    platform_set_drvdata(pdev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 1135
unsafe extern "C" fn msm_preclose(mut dev: *mut drm_device, mut file: *mut drm_file) {
    let mut r#priv: *mut msm_drm_private = (((*(dev)).dev_private) as *mut msm_drm_private);
    let mut kms: *mut msm_kms = (*(r#priv)).kms;
    if ((((!(kms).is_null()) && (!((*(kms)).funcs).is_null()))) && (((*((*(kms)).funcs)).preclose).is_some())) {
        (((*((*(kms)).funcs)).preclose).unwrap_unchecked())(kms, file);
    }
}

// source line 1144
unsafe extern "C" fn msm_postclose(mut dev: *mut drm_device, mut file: *mut drm_file) {
    let mut r#priv: *mut msm_drm_private = (((*(dev)).dev_private) as *mut msm_drm_private);
    let mut ctx: *mut msm_file_private = (((*(file)).driver_priv) as *mut msm_file_private);
    let mut kms: *mut msm_kms = (*(r#priv)).kms;
    if (!(!(kms).is_null())) {
        return;
    }
    if ((!((*(kms)).funcs).is_null()) && (((*((*(kms)).funcs)).postclose).is_some())) {
        (((*((*(kms)).funcs)).postclose).unwrap_unchecked())(kms, file);
    }
    mutex_lock((((&raw mut (*(r#priv)).struct_mutex)) as *mut mutex));
    if ((ctx) == ((*(r#priv)).lastctx)) {
        (*(r#priv)).lastctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_file_private);
    }
    mutex_unlock((((&raw mut (*(r#priv)).struct_mutex)) as *mut mutex));
    mutex_lock((((&raw mut (*(ctx)).power_lock)) as *mut mutex));
    if ((*(ctx)).enable_refcnt) != 0 {
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"msm_postclose\0".as_ptr()) as *const u8), (1163 as i32), ((-1i128) as i32), (((*(ctx)).enable_refcnt) as i32), (3235823343 as u32));
        pm_runtime_put_sync((*(dev)).dev);
    }
    mutex_unlock((((&raw mut (*(ctx)).power_lock)) as *mut mutex));
    context_close(ctx);
}

// source line 1171
unsafe extern "C" fn msm_lastclose(mut dev: *mut drm_device) {
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut kms: *mut msm_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_kms);
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut cur_ktime: i64 = 0 as i64;
    let mut exp_ktime: i64 = 0 as i64;
    let mut wait_time_jiffies: i64 = 0 as i64;
    let mut __ret: i64 = 0 as i64;
    let mut __cond: bool = false;
    let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__1: i64 = 0 as i64;
    let mut __int: i64 = 0 as i64;
    let mut __cond__2: bool = false;
    let mut __cond__3: bool = false;
    let mut vblank: *mut drm_vblank_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_vblank_crtc);
    let mut disable_timer: *mut timer_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut timer_list);
    let mut _wq: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    let mut cur_ktime__4: i64 = 0 as i64;
    let mut exp_ktime__5: i64 = 0 as i64;
    let mut wait_time_jiffies__6: i64 = 0 as i64;
    let mut __ret__7: i64 = 0 as i64;
    let mut __cond__8: bool = false;
    let mut __wq_entry__9: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__10: i64 = 0 as i64;
    let mut __int__11: i64 = 0 as i64;
    let mut __cond__12: bool = false;
    let mut __cond__13: bool = false;
    let mut cur_ktime__14: i64 = 0 as i64;
    let mut exp_ktime__15: i64 = 0 as i64;
    let mut wait_time_jiffies__16: i64 = 0 as i64;
    let mut __ret__17: i64 = 0 as i64;
    let mut __cond__18: bool = false;
    let mut __wq_entry__19: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__20: i64 = 0 as i64;
    let mut __int__21: i64 = 0 as i64;
    let mut __cond__22: bool = false;
    let mut __cond__23: bool = false;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                r#priv = (((*(dev)).dev_private) as *mut msm_drm_private);
                if (((!(!(r#priv).is_null()))) || ((!(!((*(r#priv)).kms).is_null())))) {
                    return;
                }
                kms = (*(r#priv)).kms;
                if ((((!((*(kms)).funcs).is_null()) && (((*((*(kms)).funcs)).check_for_splash).is_some()))) && (((((((*((*(kms)).funcs)).check_for_splash).unwrap_unchecked())(kms)) as i32)) != 0)) {
                    {
                        wait_time_jiffies = ((msecs_to_jiffies((((500 as i32)) as u32))) as i64);
                        exp_ktime = ktime_add_ms(ktime_get(), (((500 as i32)) as u64));
                        '__kf_loop_1: loop {
                            '__kf_dw_1: {
                                rc = (({ let mut __ret: i64 = wait_time_jiffies;
{
    {
    }
}
if (!(({ let mut __cond: bool = (!(((*(r#priv)).pending_crtcs) != 0));
if (((((__cond) as i32)) != 0) && ((!((__ret) != 0)))) {
    __ret = (((1 as i32)) as i64);
}
(((((((__cond) as i32)) != 0) || ((!((__ret) != 0))))) as i32) }) != 0)) {
    __ret = { let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
let mut __ret__1: i64 = 0 as i64;
let mut __int: i64 = 0 as i64;
let mut __cond__2: bool = false;
let mut __cond__3: bool = false;
let mut __kforge_lbl_2: i32 = 0;
'__kforge_sm_2: loop { match __kforge_lbl_2 {
0 => {
{
}
__ret__1 = wait_time_jiffies;
init_wait_entry((((&raw mut (__wq_entry))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_202: loop {
        __int = prepare_to_wait_event((((&raw mut (*(r#priv)).pending_crtcs_event)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (2 as i32));
        if ({ let mut __cond__2: bool = (!(((*(r#priv)).pending_crtcs) != 0));
if (((((__cond__2) as i32)) != 0) && ((!((__ret__1) != 0)))) {
    __ret__1 = (((1 as i32)) as i64);
}
(((((((__cond__2) as i32)) != 0) || ((!((__ret__1) != 0))))) as i32) }) != 0 {
            break '__kf_loop_202;
        }
        if ((((false) || (((0 as i32)) != 0))) && ((__int) != 0)) {
            __ret__1 = __int;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        __ret__1 = schedule_timeout(__ret__1);
        if ({ let mut __cond__3: bool = (!(((*(r#priv)).pending_crtcs) != 0));
if (((((__cond__3) as i32)) != 0) && ((!((__ret__1) != 0)))) {
    __ret__1 = (((1 as i32)) as i64);
}
(((((((__cond__3) as i32)) != 0) || ((!((__ret__1) != 0))))) as i32) }) != 0 {
            break '__kf_loop_202;
        }
    }
}
finish_wait((((&raw mut (*(r#priv)).pending_crtcs_event)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
__kforge_lbl_2 = 1; continue '__kforge_sm_2;
}
1 => {
break '__kforge_sm_2;
}
_ => break '__kforge_sm_2,
} }
__ret__1 };
}
__ret }) as i32);
                                cur_ktime = ktime_get();
                            }
                            if !((((((!((!(((*(r#priv)).pending_crtcs) != 0))))) && (((rc) == ((0 as i32)))))) && (((ktime_compare(((exp_ktime).wrapping_sub(cur_ktime)), ktime_set((0 as i64), (0 as u64)))) > ((0 as i32)))))) { break '__kf_loop_1; }
                        }
                    }
                    if (!((rc) != 0)) {
                        { {
}
_printk(((b"\x016[drm] wait for crtc mask 0x%x failed, commit anyway...\n\0".as_ptr()) as *const u8), (*(r#priv)).pending_crtcs) };
                    }
                    rc = (((*((*(kms)).funcs)).trigger_null_flush).unwrap_unchecked())(kms);
                    if (rc) != 0 {
                        return;
                    }
                }
                {
                    i = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as u32)) < ((*(dev)).num_crtcs))) { break '__kf_loop_2; }
                        vblank = (((((*(dev)).vblank).wrapping_offset((i) as isize))) as *mut drm_vblank_crtc);
                        disable_timer = (((&raw mut (*(vblank)).disable_timer)) as *mut timer_list);
                        if (timer_delete_sync(disable_timer)) != 0 {
                            (((*(disable_timer)).function).unwrap_unchecked())(disable_timer);
                        }
                    }
                }
                { let mut _wq: *mut workqueue_struct = (*(r#priv)).wq;
__flush_workqueue(_wq);
 };
                {
                    wait_time_jiffies__6 = ((msecs_to_jiffies((((500 as i32)) as u32))) as i64);
                    exp_ktime__5 = ktime_add_ms(ktime_get(), (((500 as i32)) as u64));
                    '__kf_loop_3: loop {
                        '__kf_dw_3: {
                            rc = (({ let mut __ret__7: i64 = wait_time_jiffies__6;
{
    {
    }
}
if (!(({ let mut __cond__8: bool = (!(((*(r#priv)).pending_crtcs) != 0));
if (((((__cond__8) as i32)) != 0) && ((!((__ret__7) != 0)))) {
    __ret__7 = (((1 as i32)) as i64);
}
(((((((__cond__8) as i32)) != 0) || ((!((__ret__7) != 0))))) as i32) }) != 0)) {
    __ret__7 = { let mut __wq_entry__9: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
let mut __ret__10: i64 = 0 as i64;
let mut __int__11: i64 = 0 as i64;
let mut __cond__12: bool = false;
let mut __cond__13: bool = false;
let mut __kforge_lbl_2: i32 = 0;
'__kforge_sm_2: loop { match __kforge_lbl_2 {
0 => {
{
}
__ret__10 = wait_time_jiffies__6;
init_wait_entry((((&raw mut (__wq_entry__9))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_204: loop {
        __int__11 = prepare_to_wait_event((((&raw mut (*(r#priv)).pending_crtcs_event)) as *mut wait_queue_head), (((&raw mut (__wq_entry__9))) as *mut wait_queue_entry), (2 as i32));
        if ({ let mut __cond__12: bool = (!(((*(r#priv)).pending_crtcs) != 0));
if (((((__cond__12) as i32)) != 0) && ((!((__ret__10) != 0)))) {
    __ret__10 = (((1 as i32)) as i64);
}
(((((((__cond__12) as i32)) != 0) || ((!((__ret__10) != 0))))) as i32) }) != 0 {
            break '__kf_loop_204;
        }
        if ((((false) || (((0 as i32)) != 0))) && ((__int__11) != 0)) {
            __ret__10 = __int__11;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        __ret__10 = schedule_timeout(__ret__10);
        if ({ let mut __cond__13: bool = (!(((*(r#priv)).pending_crtcs) != 0));
if (((((__cond__13) as i32)) != 0) && ((!((__ret__10) != 0)))) {
    __ret__10 = (((1 as i32)) as i64);
}
(((((((__cond__13) as i32)) != 0) || ((!((__ret__10) != 0))))) as i32) }) != 0 {
            break '__kf_loop_204;
        }
    }
}
finish_wait((((&raw mut (*(r#priv)).pending_crtcs_event)) as *mut wait_queue_head), (((&raw mut (__wq_entry__9))) as *mut wait_queue_entry));
__kforge_lbl_2 = 1; continue '__kforge_sm_2;
}
1 => {
break '__kforge_sm_2;
}
_ => break '__kforge_sm_2,
} }
__ret__10 };
}
__ret__7 }) as i32);
                            cur_ktime__4 = ktime_get();
                        }
                        if !((((((!((!(((*(r#priv)).pending_crtcs) != 0))))) && (((rc) == ((0 as i32)))))) && (((ktime_compare(((exp_ktime__5).wrapping_sub(cur_ktime__4)), ktime_set((0 as i64), (0 as u64)))) > ((0 as i32)))))) { break '__kf_loop_3; }
                    }
                }
                if (!((rc) != 0)) {
                    { {
}
_printk(((b"\x016[drm] wait for crtc mask 0x%x failed, commit anyway...\n\0".as_ptr()) as *const u8), (*(r#priv)).pending_crtcs) };
                }
                msm_atomic_flush_display_threads(r#priv);
                if ((!(kms).is_null()) && (!(((*(kms)).client).dev).is_null())) {
                    rc = drm_client_modeset_commit_locked((((&raw mut (*(kms)).client)) as *mut drm_client_dev));
                    if (rc) != 0 {
                        __drm_err(((b"client modeset commit failed: %d\n\0".as_ptr()) as *const u8), rc);
                    }
                }
                {
                    wait_time_jiffies__16 = ((msecs_to_jiffies((((500 as i32)) as u32))) as i64);
                    exp_ktime__15 = ktime_add_ms(ktime_get(), (((500 as i32)) as u64));
                    '__kf_loop_4: loop {
                        '__kf_dw_4: {
                            rc = (({ let mut __ret__17: i64 = wait_time_jiffies__16;
{
    {
    }
}
if (!(({ let mut __cond__18: bool = (!(((*(r#priv)).pending_crtcs) != 0));
if (((((__cond__18) as i32)) != 0) && ((!((__ret__17) != 0)))) {
    __ret__17 = (((1 as i32)) as i64);
}
(((((((__cond__18) as i32)) != 0) || ((!((__ret__17) != 0))))) as i32) }) != 0)) {
    __ret__17 = { let mut __wq_entry__19: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
let mut __ret__20: i64 = 0 as i64;
let mut __int__21: i64 = 0 as i64;
let mut __cond__22: bool = false;
let mut __cond__23: bool = false;
let mut __kforge_lbl_2: i32 = 0;
'__kforge_sm_2: loop { match __kforge_lbl_2 {
0 => {
{
}
__ret__20 = wait_time_jiffies__16;
init_wait_entry((((&raw mut (__wq_entry__19))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_205: loop {
        __int__21 = prepare_to_wait_event((((&raw mut (*(r#priv)).pending_crtcs_event)) as *mut wait_queue_head), (((&raw mut (__wq_entry__19))) as *mut wait_queue_entry), (2 as i32));
        if ({ let mut __cond__22: bool = (!(((*(r#priv)).pending_crtcs) != 0));
if (((((__cond__22) as i32)) != 0) && ((!((__ret__20) != 0)))) {
    __ret__20 = (((1 as i32)) as i64);
}
(((((((__cond__22) as i32)) != 0) || ((!((__ret__20) != 0))))) as i32) }) != 0 {
            break '__kf_loop_205;
        }
        if ((((false) || (((0 as i32)) != 0))) && ((__int__21) != 0)) {
            __ret__20 = __int__21;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        __ret__20 = schedule_timeout(__ret__20);
        if ({ let mut __cond__23: bool = (!(((*(r#priv)).pending_crtcs) != 0));
if (((((__cond__23) as i32)) != 0) && ((!((__ret__20) != 0)))) {
    __ret__20 = (((1 as i32)) as i64);
}
(((((((__cond__23) as i32)) != 0) || ((!((__ret__20) != 0))))) as i32) }) != 0 {
            break '__kf_loop_205;
        }
    }
}
finish_wait((((&raw mut (*(r#priv)).pending_crtcs_event)) as *mut wait_queue_head), (((&raw mut (__wq_entry__19))) as *mut wait_queue_entry));
__kforge_lbl_2 = 1; continue '__kforge_sm_2;
}
1 => {
break '__kforge_sm_2;
}
_ => break '__kforge_sm_2,
} }
__ret__20 };
}
__ret__17 }) as i32);
                            cur_ktime__14 = ktime_get();
                        }
                        if !((((((!((!(((*(r#priv)).pending_crtcs) != 0))))) && (((rc) == ((0 as i32)))))) && (((ktime_compare(((exp_ktime__15).wrapping_sub(cur_ktime__14)), ktime_set((0 as i64), (0 as u64)))) > ((0 as i32)))))) { break '__kf_loop_4; }
                    }
                }
                if (!((rc) != 0)) {
                    { {
}
_printk(((b"\x016[drm] wait for crtc mask 0x%x failed, commit anyway...\n\0".as_ptr()) as *const u8), (*(r#priv)).pending_crtcs) };
                }
                if ((!((*(kms)).funcs).is_null()) && (((*((*(kms)).funcs)).lastclose).is_some())) {
                    (((*((*(kms)).funcs)).lastclose).unwrap_unchecked())(kms);
                }
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
}

// source line 1243
unsafe extern "C" fn msm_ioctl_gem_new(mut dev: *mut drm_device, mut data: *mut core::ffi::c_void, mut file: *mut drm_file) -> i32 {
    let mut args: *mut drm_msm_gem_new = ((data) as *mut drm_msm_gem_new);
    if ((((*(args)).flags) & ((((!((983047 as i32)))) as u32)))) != 0 {
        __drm_err(((b"invalid flags: %08x\n\0".as_ptr()) as *const u8), (*(args)).flags);
        return ((22 as i32)).wrapping_neg();
    }
    return msm_gem_new_handle(dev, file, (((*(args)).size) as u32), (*(args)).flags, (((&raw mut (*(args)).handle)) as *mut u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8));
}

// source line 1257
#[inline(always)]
unsafe extern "C" fn to_ktime(mut timeout: drm_msm_timespec) -> i64 {
    return ktime_set((timeout).tv_sec, (((timeout).tv_nsec) as u64));
}

// source line 1262
unsafe extern "C" fn msm_ioctl_gem_cpu_prep(mut dev: *mut drm_device, mut data: *mut core::ffi::c_void, mut file: *mut drm_file) -> i32 {
    let mut args: *mut drm_msm_gem_cpu_prep = ((data) as *mut drm_msm_gem_cpu_prep);
    let mut obj: *mut drm_gem_object = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_gem_object);
    let mut timeout: i64 = to_ktime((*(args)).timeout);
    let mut ret: i32 = 0 as i32;
    if ((((*(args)).op) & ((((!((15 as i32)))) as u32)))) != 0 {
        __drm_err(((b"invalid op: %08x\n\0".as_ptr()) as *const u8), (*(args)).op);
        return ((22 as i32)).wrapping_neg();
    }
    obj = drm_gem_object_lookup(file, (*(args)).handle);
    if (!(!(obj).is_null())) {
        return ((2 as i32)).wrapping_neg();
    }
    ret = msm_gem_cpu_prep(obj, (*(args)).op, (((&raw mut (timeout))) as *mut i64));
    drm_gem_object_put(obj);
    return ret;
}

// source line 1286
unsafe extern "C" fn msm_ioctl_gem_cpu_fini(mut dev: *mut drm_device, mut data: *mut core::ffi::c_void, mut file: *mut drm_file) -> i32 {
    let mut args: *mut drm_msm_gem_cpu_fini = ((data) as *mut drm_msm_gem_cpu_fini);
    let mut obj: *mut drm_gem_object = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_gem_object);
    let mut ret: i32 = 0 as i32;
    obj = drm_gem_object_lookup(file, (*(args)).handle);
    if (!(!(obj).is_null())) {
        return ((2 as i32)).wrapping_neg();
    }
    ret = msm_gem_cpu_fini(obj);
    drm_gem_object_put(obj);
    return ret;
}

// source line 1304
unsafe extern "C" fn msm_ioctl_gem_madvise(mut dev: *mut drm_device, mut data: *mut core::ffi::c_void, mut file: *mut drm_file) -> i32 {
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut args: *mut drm_msm_gem_madvise = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_gem_madvise);
    let mut obj: *mut drm_gem_object = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_gem_object);
    let mut ret: i32 = 0 as i32;
    '__lbl_unlock: {
        r#priv = (((*(dev)).dev_private) as *mut msm_drm_private);
        args = ((data) as *mut drm_msm_gem_madvise);
        match (((*(args)).madv) as i128) {
            1 | 0 => '__kf_sw_1: {
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                return ((22 as i32)).wrapping_neg();
            },
        }
        ret = mutex_lock_interruptible((((&raw mut (*(r#priv)).struct_mutex)) as *mut mutex));
        if (ret) != 0 {
            return ret;
        }
        obj = drm_gem_object_lookup(file, (*(args)).handle);
        if (!(!(obj).is_null())) {
            ret = ((2 as i32)).wrapping_neg();
            break '__lbl_unlock;
        }
        ret = msm_gem_madvise(obj, (*(args)).madv);
        if ((ret) >= ((0 as i32))) {
            (*(args)).retained = ((ret) as u32);
            ret = (0 as i32);
        }
        drm_gem_object_put(obj);
    } // label: unlock
    mutex_unlock((((&raw mut (*(r#priv)).struct_mutex)) as *mut mutex));
    return ret;
    0 as i32
}

// source line 1343
unsafe extern "C" fn msm_drm_object_supports_event(mut dev: *mut drm_device, mut req: *mut drm_msm_event_req) -> i32 {
    let mut ret: i32 = ((22 as i32)).wrapping_neg();
    let mut arg_obj: *mut drm_mode_object = drm_mode_object_find(dev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_file), (*(req)).object_id, (*(req)).object_type);
    if (!(!(arg_obj).is_null())) {
        return ((2 as i32)).wrapping_neg();
    }
    match (((*(arg_obj)).r#type) as i128) {
        3435973836 | 3233857728 => '__kf_sw_1: {
            ret = (0 as i32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            ret = ((95 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    drm_mode_object_put(arg_obj);
    return ret;
}

// source line 1369
unsafe extern "C" fn msm_register_event(mut dev: *mut drm_device, mut req: *mut drm_msm_event_req, mut file: *mut drm_file, mut en: bool) -> i32 {
    let mut ret: i32 = ((22 as i32)).wrapping_neg();
    let mut r#priv: *mut msm_drm_private = (((*(dev)).dev_private) as *mut msm_drm_private);
    let mut kms: *mut msm_kms = (*(r#priv)).kms;
    let mut arg_obj: *mut drm_mode_object = drm_mode_object_find(dev, file, (*(req)).object_id, (*(req)).object_type);
    if (!(!(arg_obj).is_null())) {
        return ((2 as i32)).wrapping_neg();
    }
    ret = (((*((*(kms)).funcs)).register_events).unwrap_unchecked())(kms, arg_obj, (*(req)).event, en);
    drm_mode_object_put(arg_obj);
    return ret;
}

// source line 1389
unsafe extern "C" fn msm_event_client_count(mut dev: *mut drm_device, mut req_event: *mut drm_msm_event_req, mut locked: bool) -> i32 {
    let mut r#priv: *mut msm_drm_private = (((*(dev)).dev_private) as *mut msm_drm_private);
    let mut flag: u64 = (0 as u64);
    let mut node: *mut msm_drm_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_event);
    let mut count: i32 = (0 as i32);
    if (!(locked)) {
        {
            (1 as i32);
            flag = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(dev)).event_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    {
        node = { {
}
((((((((*((((&raw mut (*(r#priv)).client_event_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_drm_event) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut msm_drm_event = { {
}
((((((((((*(node)).base).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_drm_event) }; node = __v; __v }; }
            if !((!((list_is_head((((((&raw mut ((*(node)).base).link)) as *mut list_head)) as *const list_head), (((((&raw mut (*(r#priv)).client_event_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((((((*(node)).event).base).r#type) == ((*(req_event)).event))) && ((((((*(node)).event).info).object_id) == ((*(req_event)).object_id)))) {
                { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
            }
        }
    }
    if (!(locked)) {
        spin_unlock_irqrestore((((&raw mut (*(dev)).event_lock)) as *mut spinlock), flag);
    }
    return count;
}

// source line 1410
unsafe extern "C" fn msm_ioctl_register_event(mut dev: *mut drm_device, mut data: *mut core::ffi::c_void, mut file: *mut drm_file) -> i32 {
    let mut r#priv: *mut msm_drm_private = (((*(dev)).dev_private) as *mut msm_drm_private);
    let mut req_event: *mut drm_msm_event_req = ((data) as *mut drm_msm_event_req);
    let mut client: *mut msm_drm_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_event);
    let mut node: *mut msm_drm_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_event);
    let mut flag: u64 = (0 as u64);
    let mut dup_request: bool = ((0 as i32)) != 0;
    let mut ret: i32 = (0 as i32);
    let mut count: i32 = (0 as i32);
    ret = msm_drm_object_supports_event(dev, req_event);
    if (ret) != 0 {
        __drm_err(((b"unsupported event %x object %x object id %d\n\0".as_ptr()) as *const u8), (*(req_event)).event, (*(req_event)).object_type, (*(req_event)).object_id);
        return ret;
    }
    {
        {
            (1 as i32);
            flag = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(dev)).event_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    {
        node = { {
}
((((((((*((((&raw mut (*(r#priv)).client_event_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_drm_event) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut msm_drm_event = { {
}
((((((((((*(node)).base).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_drm_event) }; node = __v; __v }; }
            if !((!((list_is_head((((((&raw mut ((*(node)).base).link)) as *mut list_head)) as *const list_head), (((((&raw mut (*(r#priv)).client_event_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((((*(node)).base).file_priv) != (file)) {
                continue '__kf_loop_1;
            }
            if (((((((*(node)).event).base).r#type) == ((*(req_event)).event))) && ((((((*(node)).event).info).object_id) == ((*(req_event)).object_id)))) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"duplicate request for event %x obj id %d\n\0".as_ptr()) as *const u8), (((*(node)).event).base).r#type, (((*(node)).event).info).object_id);
                dup_request = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    spin_unlock_irqrestore((((&raw mut (*(dev)).event_lock)) as *mut spinlock), flag);
    if dup_request {
        return ((114 as i32)).wrapping_neg();
    }
    client = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((112u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((112u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut msm_drm_event);
    if (!(!(client).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    ((*(client)).base).file_priv = file;
    ((*(client)).base).event = (((&raw mut ((*(client)).event).base)) as *mut drm_event);
    (((*(client)).event).base).r#type = (*(req_event)).event;
    memcpy((((((&raw mut ((*(client)).event).info)) as *mut drm_msm_event_req)) as *mut core::ffi::c_void), ((req_event) as *const core::ffi::c_void), (32u64));
    count = msm_event_client_count(dev, req_event, ((0 as i32)) != 0);
    if (count) != 0 {
        {
            {
                (1 as i32);
                flag = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(dev)).event_lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        list_add_tail((((&raw mut ((*(client)).base).link)) as *mut list_head), (((&raw mut (*(r#priv)).client_event_list)) as *mut list_head));
        spin_unlock_irqrestore((((&raw mut (*(dev)).event_lock)) as *mut spinlock), flag);
        return (0 as i32);
    }
    ret = msm_register_event(dev, req_event, file, ((1 as i32)) != 0);
    if (ret) != 0 {
        __drm_err(((b"failed to enable event %x object %x object id %d\n\0".as_ptr()) as *const u8), (*(req_event)).event, (*(req_event)).object_type, (*(req_event)).object_id);
        kfree(((client) as *const core::ffi::c_void));
    } else {
        {
            {
                (1 as i32);
                flag = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(dev)).event_lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        list_add_tail((((&raw mut ((*(client)).base).link)) as *mut list_head), (((&raw mut (*(r#priv)).client_event_list)) as *mut list_head));
        spin_unlock_irqrestore((((&raw mut (*(dev)).event_lock)) as *mut spinlock), flag);
    }
    return ret;
}

// source line 1484
unsafe extern "C" fn msm_ioctl_deregister_event(mut dev: *mut drm_device, mut data: *mut core::ffi::c_void, mut file: *mut drm_file) -> i32 {
    let mut r#priv: *mut msm_drm_private = (((*(dev)).dev_private) as *mut msm_drm_private);
    let mut req_event: *mut drm_msm_event_req = ((data) as *mut drm_msm_event_req);
    let mut client: *mut msm_drm_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_event);
    let mut node: *mut msm_drm_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_event);
    let mut temp: *mut msm_drm_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_event);
    let mut flag: u64 = (0 as u64);
    let mut count: i32 = (0 as i32);
    let mut found: bool = ((0 as i32)) != 0;
    let mut ret: i32 = (0 as i32);
    ret = msm_drm_object_supports_event(dev, req_event);
    if (ret) != 0 {
        __drm_err(((b"unsupported event %x object %x object id %d\n\0".as_ptr()) as *const u8), (*(req_event)).event, (*(req_event)).object_type, (*(req_event)).object_id);
        return ret;
    }
    {
        {
            (1 as i32);
            flag = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(dev)).event_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    {
        { { let __v: *mut msm_drm_event = { {
}
((((((((*((((&raw mut (*(r#priv)).client_event_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_drm_event) }; node = __v; __v }; { let __v: *mut msm_drm_event = { {
}
((((((((((*(node)).base).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_drm_event) }; temp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut msm_drm_event = temp; node = __v; __v }; { let __v: *mut msm_drm_event = { {
}
((((((((((*(temp)).base).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_drm_event) }; temp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut ((*(node)).base).link)) as *mut list_head)) as *const list_head), (((((&raw mut (*(r#priv)).client_event_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((((((((*(node)).event).base).r#type) == ((*(req_event)).event))) && ((((((*(node)).event).info).object_id) == ((*(req_event)).object_id))))) && (((((*(node)).base).file_priv) == (file)))) {
                client = node;
                list_del((((&raw mut ((*(client)).base).link)) as *mut list_head));
                found = ((1 as i32)) != 0;
                kfree(((client) as *const core::ffi::c_void));
                break '__kf_loop_1;
            }
        }
    }
    spin_unlock_irqrestore((((&raw mut (*(dev)).event_lock)) as *mut spinlock), flag);
    if (!(found)) {
        return ((2 as i32)).wrapping_neg();
    }
    count = msm_event_client_count(dev, req_event, ((0 as i32)) != 0);
    if (!((count) != 0)) {
        ret = msm_register_event(dev, req_event, file, ((0 as i32)) != 0);
    }
    return ret;
}

// source line 1528
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_mode_object_event_notify(mut obj: *mut drm_mode_object, mut dev: *mut drm_device, mut event: *mut drm_event, mut payload: *mut u8) {
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut flags: u64 = 0 as u64;
    let mut notify: *mut msm_drm_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_event);
    let mut node: *mut msm_drm_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_event);
    let mut len: i32 = (0 as i32);
    let mut ret: i32 = 0 as i32;
    if (((((((!(!(obj).is_null()))) || ((!(!(event).is_null()))))) || ((!(((*(event)).length) != 0))))) || ((!(!(payload).is_null())))) {
        __drm_err(((b"err param obj %pK event %pK len %d payload %pK\n\0".as_ptr()) as *const u8), obj, event, (if !(event).is_null() { (*(event)).length } else { ((((1 as i32)).wrapping_neg()) as u32) }), payload);
        return;
    }
    r#priv = (((if !(dev).is_null() { (*(dev)).dev_private } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void) })) as *mut msm_drm_private);
    if (((!(!(dev).is_null()))) || ((!(!(r#priv).is_null())))) {
        __drm_err(((b"invalid dev %pK priv %pK\n\0".as_ptr()) as *const u8), dev, r#priv);
        return;
    }
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(dev)).event_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    {
        node = { {
}
((((((((*((((&raw mut (*(r#priv)).client_event_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_drm_event) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut msm_drm_event = { {
}
((((((((((*(node)).base).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_drm_event) }; node = __v; __v }; }
            if !((!((list_is_head((((((&raw mut ((*(node)).base).link)) as *mut list_head)) as *const list_head), (((((&raw mut (*(r#priv)).client_event_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((((((*(node)).event).base).r#type) != ((*(event)).r#type))) || ((((*(obj)).id) != ((((*(node)).event).info).object_id)))) {
                continue '__kf_loop_1;
            }
            len = (((((((*(event)).length) as u64)).wrapping_add((112u64)))) as i32);
            if (((*(((*(node)).base).file_priv)).event_space) < (len)) {
                __drm_err(((b"Insufficient space %d for event %x len %d\n\0".as_ptr()) as *const u8), (*(((*(node)).base).file_priv)).event_space, (*(event)).r#type, len);
                continue '__kf_loop_1;
            }
            notify = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((len) as u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((len) as u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut msm_drm_event);
            if (!(!(notify).is_null())) {
                continue '__kf_loop_1;
            }
            ((*(notify)).base).file_priv = ((*(node)).base).file_priv;
            ((*(notify)).base).event = (((&raw mut ((*(notify)).event).base)) as *mut drm_event);
            (((*(notify)).event).base).r#type = (((*(node)).event).base).r#type;
            (((*(notify)).event).base).length = (((((((*(event)).length) as u64)).wrapping_add((40u64)))) as u32);
            memcpy((((((&raw mut ((*(notify)).event).info)) as *mut drm_msm_event_req)) as *mut core::ffi::c_void), (((((&raw mut ((*(node)).event).info)) as *mut drm_msm_event_req)) as *const core::ffi::c_void), (32u64));
            memcpy((((((&raw mut ((*(notify)).event).data)) as *mut u8)) as *mut core::ffi::c_void), ((payload) as *const core::ffi::c_void), (((*(event)).length) as u64));
            ret = drm_event_reserve_init_locked(dev, ((*(node)).base).file_priv, (((&raw mut (*(notify)).base)) as *mut drm_pending_event), (((&raw mut ((*(notify)).event).base)) as *mut drm_event));
            if (ret) != 0 {
                kfree(((notify) as *const core::ffi::c_void));
                continue '__kf_loop_1;
            }
            drm_send_event_locked(dev, (((&raw mut (*(notify)).base)) as *mut drm_pending_event));
        }
    }
    spin_unlock_irqrestore((((&raw mut (*(dev)).event_lock)) as *mut spinlock), flags);
}

// source line 1582
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_drm_register_component(mut dev: *mut drm_device, mut nb: *mut notifier_block) -> i32 {
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    if (((!(!(dev).is_null()))) || ((!(!((*(dev)).dev_private).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    r#priv = (((*(dev)).dev_private) as *mut msm_drm_private);
    return blocking_notifier_chain_register((((&raw mut (*(r#priv)).component_notifier_list)) as *mut blocking_notifier_head), nb);
}

// source line 1594
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_drm_unregister_component(mut dev: *mut drm_device, mut nb: *mut notifier_block) -> i32 {
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    if (((!(!(dev).is_null()))) || ((!(!((*(dev)).dev_private).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    r#priv = (((*(dev)).dev_private) as *mut msm_drm_private);
    return blocking_notifier_chain_unregister((((&raw mut (*(r#priv)).component_notifier_list)) as *mut blocking_notifier_head), nb);
}

// source line 1606
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_drm_notify_components(mut dev: *mut drm_device, mut event: u32) -> i32 {
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    if (((!(!(dev).is_null()))) || ((!(!((*(dev)).dev_private).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    r#priv = (((*(dev)).dev_private) as *mut msm_drm_private);
    return blocking_notifier_call_chain((((&raw mut (*(r#priv)).component_notifier_list)) as *mut blocking_notifier_head), ((event) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 1618
unsafe extern "C" fn msm_release(mut inode: *mut inode, mut filp: *mut file) -> i32 {
    let mut file_priv: *mut drm_file = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_file);
    let mut minor: *mut drm_minor = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_minor);
    let mut dev: *mut drm_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_device);
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut node: *mut msm_drm_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_event);
    let mut temp: *mut msm_drm_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_event);
    let mut tmp_node: *mut msm_drm_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_event);
    let mut count: u32 = 0 as u32;
    let mut flags: u64 = 0 as u64;
    let mut tmp_head: list_head = core::mem::zeroed::<list_head>();
    let mut ret: i32 = 0 as i32;
    let mut cur_ktime: i64 = 0 as i64;
    let mut exp_ktime: i64 = 0 as i64;
    let mut wait_time_jiffies: i64 = 0 as i64;
    let mut __ret: i64 = 0 as i64;
    let mut __cond: bool = false;
    let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__1: i64 = 0 as i64;
    let mut __int: i64 = 0 as i64;
    let mut __cond__2: bool = false;
    let mut __cond__3: bool = false;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                tmp_head = { let mut __init: list_head = core::mem::zeroed();
__init.next = (((&raw mut (tmp_head))) as *mut list_head);
__init.prev = (((&raw mut (tmp_head))) as *mut list_head);
__init };
                ret = (0 as i32);
                mutex_lock((((&raw mut (msm_release_lock))) as *mut mutex));
                file_priv = (((*(filp)).private_data) as *mut drm_file);
                if (!(!(file_priv).is_null())) {
                    ret = ((22 as i32)).wrapping_neg();
                    __kforge_lbl = 1; continue '__kforge_sm;
                }
                minor = (*(file_priv)).minor;
                dev = (*(minor)).dev;
                r#priv = (((*(dev)).dev_private) as *mut msm_drm_private);
                {
                    {
                        (1 as i32);
                        flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(dev)).event_lock)) as *mut spinlock)));
                    }
                    {
                    }
                    {
                    }
                }
                {
                    { { let __v: *mut msm_drm_event = { {
}
((((((((*((((&raw mut (*(r#priv)).client_event_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_drm_event) }; node = __v; __v }; { let __v: *mut msm_drm_event = { {
}
((((((((((*(node)).base).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_drm_event) }; temp = __v; __v } };
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut msm_drm_event = temp; node = __v; __v }; { let __v: *mut msm_drm_event = { {
}
((((((((((*(temp)).base).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_drm_event) }; temp = __v; __v } }; }
                        if !((!((list_is_head((((((&raw mut ((*(node)).base).link)) as *mut list_head)) as *const list_head), (((((&raw mut (*(r#priv)).client_event_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                        if ((((*(node)).base).file_priv) != (file_priv)) {
                            continue '__kf_loop_1;
                        }
                        list_del((((&raw mut ((*(node)).base).link)) as *mut list_head));
                        list_add_tail((((&raw mut ((*(node)).base).link)) as *mut list_head), (((&raw mut (tmp_head))) as *mut list_head));
                    }
                }
                spin_unlock_irqrestore((((&raw mut (*(dev)).event_lock)) as *mut spinlock), flags);
                {
                    { { let __v: *mut msm_drm_event = { {
}
((((((((*((((&raw mut (tmp_head))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_drm_event) }; node = __v; __v }; { let __v: *mut msm_drm_event = { {
}
((((((((((*(node)).base).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_drm_event) }; temp = __v; __v } };
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { { let __v: *mut msm_drm_event = temp; node = __v; __v }; { let __v: *mut msm_drm_event = { {
}
((((((((((*(temp)).base).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_drm_event) }; temp = __v; __v } }; }
                        if !((!((list_is_head((((((&raw mut ((*(node)).base).link)) as *mut list_head)) as *const list_head), (((((&raw mut (tmp_head))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                        list_del((((&raw mut ((*(node)).base).link)) as *mut list_head));
                        count = ((msm_event_client_count(dev, (((&raw mut ((*(node)).event).info)) as *mut drm_msm_event_req), ((0 as i32)) != 0)) as u32);
                        {
                            tmp_node = { {
}
((((((((*((((&raw mut (tmp_head))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_drm_event) };
                            let mut __kf_first_3: bool = true;
                            '__kf_loop_3: loop {
                                if __kf_first_3 { __kf_first_3 = false; } else { { let __v: *mut msm_drm_event = { {
}
((((((((((*(tmp_node)).base).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_drm_event) }; tmp_node = __v; __v }; }
                                if !((!((list_is_head((((((&raw mut ((*(tmp_node)).base).link)) as *mut list_head)) as *const list_head), (((((&raw mut (tmp_head))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_3; }
                                if (((((((*(tmp_node)).event).base).r#type) == ((((*(node)).event).info).event))) && ((((((*(tmp_node)).event).info).object_id) == ((((*(node)).event).info).object_id)))) {
                                    { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
                                }
                            }
                        }
                        if (!((count) != 0)) {
                            msm_register_event(dev, (((&raw mut ((*(node)).event).info)) as *mut drm_msm_event_req), file_priv, ((0 as i32)) != 0);
                        }
                        kfree(((node) as *const core::ffi::c_void));
                    }
                }
                if drm_is_current_master(file_priv) {
                    {
                        wait_time_jiffies = ((msecs_to_jiffies((((500 as i32)) as u32))) as i64);
                        exp_ktime = ktime_add_ms(ktime_get(), (((500 as i32)) as u64));
                        '__kf_loop_4: loop {
                            '__kf_dw_4: {
                                ret = (({ let mut __ret: i64 = wait_time_jiffies;
{
    {
    }
}
if (!(({ let mut __cond: bool = (!(((*(r#priv)).pending_crtcs) != 0));
if (((((__cond) as i32)) != 0) && ((!((__ret) != 0)))) {
    __ret = (((1 as i32)) as i64);
}
(((((((__cond) as i32)) != 0) || ((!((__ret) != 0))))) as i32) }) != 0)) {
    __ret = { let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
let mut __ret__1: i64 = 0 as i64;
let mut __int: i64 = 0 as i64;
let mut __cond__2: bool = false;
let mut __cond__3: bool = false;
let mut __kforge_lbl_2: i32 = 0;
'__kforge_sm_2: loop { match __kforge_lbl_2 {
0 => {
{
}
__ret__1 = wait_time_jiffies;
init_wait_entry((((&raw mut (__wq_entry))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_205: loop {
        __int = prepare_to_wait_event((((&raw mut (*(r#priv)).pending_crtcs_event)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (2 as i32));
        if ({ let mut __cond__2: bool = (!(((*(r#priv)).pending_crtcs) != 0));
if (((((__cond__2) as i32)) != 0) && ((!((__ret__1) != 0)))) {
    __ret__1 = (((1 as i32)) as i64);
}
(((((((__cond__2) as i32)) != 0) || ((!((__ret__1) != 0))))) as i32) }) != 0 {
            break '__kf_loop_205;
        }
        if ((((false) || (((0 as i32)) != 0))) && ((__int) != 0)) {
            __ret__1 = __int;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        __ret__1 = schedule_timeout(__ret__1);
        if ({ let mut __cond__3: bool = (!(((*(r#priv)).pending_crtcs) != 0));
if (((((__cond__3) as i32)) != 0) && ((!((__ret__1) != 0)))) {
    __ret__1 = (((1 as i32)) as i64);
}
(((((((__cond__3) as i32)) != 0) || ((!((__ret__1) != 0))))) as i32) }) != 0 {
            break '__kf_loop_205;
        }
    }
}
finish_wait((((&raw mut (*(r#priv)).pending_crtcs_event)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
__kforge_lbl_2 = 1; continue '__kforge_sm_2;
}
1 => {
break '__kforge_sm_2;
}
_ => break '__kforge_sm_2,
} }
__ret__1 };
}
__ret }) as i32);
                                cur_ktime = ktime_get();
                            }
                            if !((((((!((!(((*(r#priv)).pending_crtcs) != 0))))) && (((ret) == ((0 as i32)))))) && (((ktime_compare(((exp_ktime).wrapping_sub(cur_ktime)), ktime_set((0 as i64), (0 as u64)))) > ((0 as i32)))))) { break '__kf_loop_4; }
                        }
                    }
                    if (!((ret) != 0)) {
                        { {
}
_printk(((b"\x016[drm] wait for crtc mask 0x%x failed, commit anyway...\n\0".as_ptr()) as *const u8), (*(r#priv)).pending_crtcs) };
                    }
                    msm_preclose(dev, file_priv);
                }
                ret = drm_release(inode, filp);
                (*(filp)).private_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: end
            1 => {
                mutex_unlock((((&raw mut (msm_release_lock))) as *mut mutex));
                return ret;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 1705
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_ioctl_rmfb2(mut dev: *mut drm_device, mut data: *mut core::ffi::c_void, mut file_priv: *mut drm_file) -> i32 {
    let mut fb: *mut drm_framebuffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_framebuffer);
    let mut fbl: *mut drm_framebuffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_framebuffer);
    let mut id: *mut u32 = ((data) as *mut u32);
    let mut found: i32 = (0 as i32);
    if (!(drm_core_check_feature(((dev) as *const drm_device), (((2 as i32)) as u32)))) {
        return ((22 as i32)).wrapping_neg();
    }
    fb = drm_framebuffer_lookup(dev, file_priv, (*(id)));
    if (!(!(fb).is_null())) {
        return ((2 as i32)).wrapping_neg();
    }
    drm_framebuffer_put(fb);
    mutex_lock((((&raw mut (*(file_priv)).fbs_lock)) as *mut mutex));
    {
        fbl = { {
}
((((((((*((((&raw mut (*(file_priv)).fbs)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_framebuffer) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut drm_framebuffer = { {
}
(((((((((*(fbl)).filp_head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_framebuffer) }; fbl = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(fbl)).filp_head)) as *mut list_head)) as *const list_head), (((((&raw mut (*(file_priv)).fbs)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((fb) == (fbl)) {
                found = (1 as i32);
            }
        }
    }
    if (!((found) != 0)) {
        mutex_unlock((((&raw mut (*(file_priv)).fbs_lock)) as *mut mutex));
        return ((2 as i32)).wrapping_neg();
    }
    list_del_init((((&raw mut (*(fb)).filp_head)) as *mut list_head));
    mutex_unlock((((&raw mut (*(file_priv)).fbs_lock)) as *mut mutex));
    drm_framebuffer_put(fb);
    return (0 as i32);
}

// source line 1748
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_ioctl_power_ctrl(mut dev: *mut drm_device, mut data: *mut core::ffi::c_void, mut file_priv: *mut drm_file) -> i32 {
    let mut ctx: *mut msm_file_private = (((*(file_priv)).driver_priv) as *mut msm_file_private);
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut power_ctrl: *mut drm_msm_power_ctrl = ((data) as *mut drm_msm_power_ctrl);
    let mut vote_req: bool = ((0 as i32)) != 0;
    let mut old_cnt: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    if core::hint::unlikely((!(!(power_ctrl).is_null()))) {
        __drm_err(((b"invalid ioctl data\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    r#priv = (((*(dev)).dev_private) as *mut msm_drm_private);
    mutex_lock((((&raw mut (*(ctx)).power_lock)) as *mut mutex));
    old_cnt = (((*(ctx)).enable_refcnt) as i32);
    if ((*(power_ctrl)).enable) != 0 {
        if (!(((*(ctx)).enable_refcnt) != 0)) {
            vote_req = ((1 as i32)) != 0;
        }
        { let __lp = ((&raw mut (*(ctx)).enable_refcnt)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    } else {
        if ((*(ctx)).enable_refcnt) != 0 {
            { let __lp = ((&raw mut (*(ctx)).enable_refcnt)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            if (!(((*(ctx)).enable_refcnt) != 0)) {
                vote_req = ((1 as i32)) != 0;
            }
        } else {
            { {
}
_printk(((b"\x013ignoring, unbalanced disable\n\0".as_ptr()) as *const u8)) };
        }
    }
    if vote_req {
        if ((*(power_ctrl)).enable) != 0 {
            rc = pm_runtime_resume_and_get((*(dev)).dev);
        } else {
            pm_runtime_put_sync((*(dev)).dev);
        }
        if ((rc) < ((0 as i32))) {
            (*(ctx)).enable_refcnt = ((old_cnt) as u16);
        } else {
            rc = (0 as i32);
        }
    }
    (0 as i32);
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"msm_ioctl_power_ctrl\0".as_ptr()) as *const u8), (1796 as i32), ((-1i128) as i32), (*(get_current())).pid, (*(power_ctrl)).enable, (((*(ctx)).enable_refcnt) as i32), ((vote_req) as i32), (3235823343 as u32));
    mutex_unlock((((&raw mut (*(ctx)).power_lock)) as *mut mutex));
    return rc;
}

// source line 1808
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_ioctl_display_hint_ops(mut dev: *mut drm_device, mut data: *mut core::ffi::c_void, mut file_priv: *mut drm_file) -> i32 {
    let mut display_hint: *mut drm_msm_display_hint = ((data) as *mut drm_msm_display_hint);
    let mut early_wakeup: drm_msm_early_wakeup = core::mem::zeroed::<drm_msm_early_wakeup>();
    let mut early_wakeup_usr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut kms: *mut msm_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_kms);
    r#priv = (((*(dev)).dev_private) as *mut msm_drm_private);
    kms = (*(r#priv)).kms;
    if core::hint::unlikely((!(!(display_hint).is_null()))) {
        __drm_err(((b"invalid ioctl data\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"msm_ioctl_display_hint_ops\0".as_ptr()) as *const u8), (1825 as i32), ((-1i128) as i32), (*(display_hint)).hint_flags, (3235823343 as u32));
    if (((*(display_hint)).hint_flags) == ((((1 as i32)) as u32))) {
        if (!(((*(display_hint)).data) != 0)) {
            __drm_err(((b"early_wakeup: wrong parameter\n\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        early_wakeup_usr = (((*(display_hint)).data) as *mut core::ffi::c_void);
        if (copy_from_user((((((&raw mut (early_wakeup))) as *mut drm_msm_early_wakeup)) as *mut core::ffi::c_void), ((early_wakeup_usr) as *const core::ffi::c_void), (8u64))) != 0 {
            __drm_err(((b"early_wakeup: copy from user failed\n\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"msm_ioctl_display_hint_ops\0".as_ptr()) as *const u8), (1843 as i32), ((-1i128) as i32), (early_wakeup).wakeup_hint, (3235823343 as u32));
        if ((((((!(kms).is_null()) && (!((*(kms)).funcs).is_null()))) && (((*((*(kms)).funcs)).display_early_wakeup).is_some()))) && (((early_wakeup).wakeup_hint) != 0)) {
            (((*((*(kms)).funcs)).display_early_wakeup).unwrap_unchecked())(dev, (((early_wakeup).connector_id) as i32));
        }
    }
    return (0 as i32);
}

// source line 1860
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_ioctl_display_early_ept(mut dev: *mut drm_device, mut data: *mut core::ffi::c_void, mut file_priv: *mut drm_file) -> i32 {
    let mut early_ept: *mut drm_msm_display_early_ept = ((data) as *mut drm_msm_display_early_ept);
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut kms: *mut msm_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_kms);
    r#priv = (((*(dev)).dev_private) as *mut msm_drm_private);
    kms = (*(r#priv)).kms;
    if core::hint::unlikely((!(!(early_ept).is_null()))) {
        __drm_err(((b"invalid early ept ioctl data\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"msm_ioctl_display_early_ept\0".as_ptr()) as *const u8), (1877 as i32), ((-1i128) as i32), (*(early_ept)).connector_id, (*(early_ept)).frame_interval, (((*(early_ept)).ept_ns) >> (((32 as i32)) as u32)), (*(early_ept)).ept_ns, (3235823343 as u32));
    if ((((!(kms).is_null()) && (!((*(kms)).funcs).is_null()))) && (((*((*(kms)).funcs)).display_early_ept_hint).is_some())) {
        (((*((*(kms)).funcs)).display_early_ept_hint).unwrap_unchecked())(dev, (((*(early_ept)).connector_id) as i32), (*(early_ept)).frame_interval, (*(early_ept)).ept_ns);
    }
    return (0 as i32);
}

// source line 1968
unsafe extern "C" fn msm_pm_suspend(mut dev: *mut device) -> i32 {
    let mut ddev: *mut drm_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_device);
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut kms: *mut msm_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_kms);
    if (!(!(dev).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    ddev = ((dev_get_drvdata(((dev) as *const device))) as *mut drm_device);
    if (((!(!(ddev).is_null()))) || ((!(!((*(ddev)).dev_private).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    r#priv = (((*(ddev)).dev_private) as *mut msm_drm_private);
    kms = (*(r#priv)).kms;
    if ((((!(kms).is_null()) && (!((*(kms)).funcs).is_null()))) && (((*((*(kms)).funcs)).pm_suspend).is_some())) {
        return (((*((*(kms)).funcs)).pm_suspend).unwrap_unchecked())(dev);
    }
    drm_kms_helper_poll_disable(ddev);
    return (0 as i32);
}

// source line 1993
unsafe extern "C" fn msm_pm_resume(mut dev: *mut device) -> i32 {
    let mut ddev: *mut drm_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_device);
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut kms: *mut msm_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_kms);
    if (!(!(dev).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    ddev = ((dev_get_drvdata(((dev) as *const device))) as *mut drm_device);
    if (((!(!(ddev).is_null()))) || ((!(!((*(ddev)).dev_private).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    r#priv = (((*(ddev)).dev_private) as *mut msm_drm_private);
    kms = (*(r#priv)).kms;
    if ((((!(kms).is_null()) && (!((*(kms)).funcs).is_null()))) && (((*((*(kms)).funcs)).pm_resume).is_some())) {
        return (((*((*(kms)).funcs)).pm_resume).unwrap_unchecked())(dev);
    }
    drm_kms_helper_poll_enable(ddev);
    return (0 as i32);
}

// source line 2020
unsafe extern "C" fn msm_runtime_suspend(mut dev: *mut device) -> i32 {
    let mut ddev: *mut drm_device = ((dev_get_drvdata(((dev) as *const device))) as *mut drm_device);
    let mut r#priv: *mut msm_drm_private = (((*(ddev)).dev_private) as *mut msm_drm_private);
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"\n\0".as_ptr()) as *const u8));
    if !((*(r#priv)).mdss).is_null() {
        msm_mdss_disable((*(r#priv)).mdss);
    } else {
        sde_power_resource_enable((((&raw mut (*(r#priv)).phandle)) as *mut sde_power_handle), ((0 as i32)) != 0, (*((*(ddev)).primary)).index);
    }
    return (0 as i32);
}

// source line 2035
unsafe extern "C" fn msm_runtime_resume(mut dev: *mut device) -> i32 {
    let mut ddev: *mut drm_device = ((dev_get_drvdata(((dev) as *const device))) as *mut drm_device);
    let mut r#priv: *mut msm_drm_private = (((*(ddev)).dev_private) as *mut msm_drm_private);
    let mut ret: i32 = 0 as i32;
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"\n\0".as_ptr()) as *const u8));
    if !((*(r#priv)).mdss).is_null() {
        ret = msm_mdss_enable((*(r#priv)).mdss);
    } else {
        ret = sde_power_resource_enable((((&raw mut (*(r#priv)).phandle)) as *mut sde_power_handle), ((1 as i32)) != 0, (*((*(ddev)).primary)).index);
    }
    return ret;
}

// source line 2065
unsafe extern "C" fn compare_of(mut dev: *mut device, mut data: *mut core::ffi::c_void) -> i32 {
    return (((((*(dev)).of_node) == (((data) as *mut device_node)))) as i32);
}

// source line 2076
unsafe extern "C" fn add_components_mdp(mut mdp_dev: *mut device, mut matchptr: *mut *mut component_match) -> i32 {
    let mut np: *mut device_node = (*(mdp_dev)).of_node;
    let mut ep_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut master_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    if (of_device_is_compatible(((np) as *const device_node), ((b"qcom,mdp4\0".as_ptr()) as *const u8))) != 0 {
        master_dev = mdp_dev;
    } else {
        master_dev = (*(mdp_dev)).parent;
    }
    {
        ep_node = of_graph_get_next_endpoint(((np) as *const device_node), (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node));
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut device_node = of_graph_get_next_endpoint(((np) as *const device_node), ep_node); ep_node = __v; __v }; }
            if !(((ep_node) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node)))) { break '__kf_loop_1; }
            let mut intf: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
            let mut ep: of_endpoint = core::mem::zeroed::<of_endpoint>();
            let mut ret: i32 = of_graph_parse_endpoint(((ep_node) as *const device_node), (((&raw mut (ep))) as *mut of_endpoint));
            if (ret) != 0 {
                { {
}
_dev_err(((mdp_dev) as *const device), ((b"[%s:%d] unable to parse port endpoint\n\0".as_ptr()) as *const u8), ((b"add_components_mdp\0".as_ptr()) as *const u8), (2103 as i32));
 };
                of_node_put(ep_node);
                return ret;
            }
            if (((of_device_is_compatible(((np) as *const device_node), ((b"qcom,mdp4\0".as_ptr()) as *const u8))) != 0) && ((((ep).port) == ((0 as u32))))) {
                continue '__kf_loop_1;
            }
            intf = of_graph_get_remote_port_parent(((ep_node) as *const device_node));
            if (!(!(intf).is_null())) {
                continue '__kf_loop_1;
            }
            if of_device_is_available(((intf) as *const device_node)) {
                drm_of_component_match_add(master_dev, matchptr, Some(compare_of), intf);
            }
            of_node_put(intf);
        }
    }
    return (0 as i32);
}

// source line 2134
unsafe extern "C" fn compare_name_mdp(mut dev: *mut device, mut data: *const core::ffi::c_void) -> i32 {
    return ((((strnstr(dev_name(((dev) as *const device)), ((b"mdp\0".as_ptr()) as *const u8), strlen(((b"mdp\0".as_ptr()) as *const u8)))) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)))) as i32);
}

// source line 2139
unsafe extern "C" fn add_display_components(mut dev: *mut device, mut matchptr: *mut *mut component_match) -> i32 {
    let mut mdp_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut ret: i32 = 0 as i32;
    if (of_device_is_compatible((((*(dev)).of_node) as *const device_node), ((b"qcom,sde-kms\0".as_ptr()) as *const u8))) != 0 {
        let mut np: *mut device_node = (*(dev)).of_node;
        let mut i: u32 = 0 as u32;
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                node = of_parse_phandle(((np) as *const device_node), ((b"connectors\0".as_ptr()) as *const u8), ((i) as i32));
                if (!(!(node).is_null())) {
                    break '__kf_loop_1;
                }
                component_match_add(dev, matchptr, Some(compare_of), ((node) as *mut core::ffi::c_void));
            }
        }
        return (0 as i32);
    }
    if (of_device_is_compatible((((*(dev)).of_node) as *const device_node), ((b"qcom,mdss\0".as_ptr()) as *const u8))) != 0 {
        ret = of_platform_populate((*(dev)).of_node, (core::ptr::null_mut::<core::ffi::c_void>() as *const of_device_id), (core::ptr::null_mut::<core::ffi::c_void>() as *const of_dev_auxdata), dev);
        if (ret) != 0 {
            { {
}
_dev_err(((dev) as *const device), ((b"[%s:%d] failed to populate children devices\n\0".as_ptr()) as *const u8), ((b"add_display_components\0".as_ptr()) as *const u8), (2170 as i32));
 };
            return ret;
        }
        mdp_dev = device_find_child(dev, (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), Some(compare_name_mdp));
        if (!(!(mdp_dev).is_null())) {
            { {
}
_dev_err(((dev) as *const device), ((b"[%s:%d] failed to find MDSS MDP node\n\0".as_ptr()) as *const u8), ((b"add_display_components\0".as_ptr()) as *const u8), (2176 as i32));
 };
            of_platform_depopulate(dev);
            return ((19 as i32)).wrapping_neg();
        }
        put_device(mdp_dev);
        component_match_add(dev, matchptr, Some(compare_of), (((*(mdp_dev)).of_node) as *mut core::ffi::c_void));
    } else {
        mdp_dev = dev;
    }
    ret = add_components_mdp(mdp_dev, matchptr);
    if (ret) != 0 {
        of_platform_depopulate(dev);
    }
    return ret;
}

// source line 2198
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_register_fence_error_event(mut ddev: *mut drm_device, mut ops: *mut msm_fence_error_ops, mut priv_data: *mut core::ffi::c_void) -> *mut core::ffi::c_void {
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut client_entry: *mut msm_fence_error_client_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_fence_error_client_entry);
    if (((!(!(ddev).is_null()))) || ((!(!((*(ddev)).dev_private).is_null())))) {
        __drm_err(((b"Invalid drm_device.\n\0".as_ptr()) as *const u8));
        return __kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64);
    }
    r#priv = (((*(ddev)).dev_private) as *mut msm_drm_private);
    if (!(!(ops).is_null())) {
        __drm_err(((b"invalid msm_fence_error_ops.\n\0".as_ptr()) as *const u8));
        return __kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64);
    }
    client_entry = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((40u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((40u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut msm_fence_error_client_entry);
    if (!(!(client_entry).is_null())) {
        __drm_err(((b"invalid client_entry.\n\0".as_ptr()) as *const u8));
        return __kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64);
    }
    mutex_lock((((&raw mut (*(r#priv)).fence_error_client_lock)) as *mut mutex));
    memcpy((((((&raw mut (*(client_entry)).ops)) as *mut msm_fence_error_ops)) as *mut core::ffi::c_void), ((ops) as *const core::ffi::c_void), (8u64));
    (*(client_entry)).data = priv_data;
    list_add((((&raw mut (*(client_entry)).list)) as *mut list_head), (((&raw mut (*(r#priv)).fence_error_client_list)) as *mut list_head));
    mutex_unlock((((&raw mut (*(r#priv)).fence_error_client_lock)) as *mut mutex));
    return ((client_entry) as *mut core::ffi::c_void);
}

// source line 2231
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_unregister_fence_error_event(mut ddev: *mut drm_device, mut client_entry_handle: *mut msm_fence_error_client_entry) -> i32 {
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut client_entry: *mut msm_fence_error_client_entry = client_entry_handle;
    if (((!(!(ddev).is_null()))) || ((!(!((*(ddev)).dev_private).is_null())))) {
        __drm_err(((b"Invalid drm_device.\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    r#priv = (((*(ddev)).dev_private) as *mut msm_drm_private);
    if IS_ERR_OR_NULL(((client_entry_handle) as *const core::ffi::c_void)) {
        __drm_err(((b"Invalid client_entry handle.\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(r#priv)).fence_error_client_lock)) as *mut mutex));
    list_del((((&raw mut (*(client_entry)).list)) as *mut list_head));
    kfree(((client_entry) as *const core::ffi::c_void));
    mutex_unlock((((&raw mut (*(r#priv)).fence_error_client_lock)) as *mut mutex));
    return (0 as i32);
}

// source line 2258
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_gem_smmu_address_space_get(mut dev: *mut drm_device, mut domain: u32) -> *mut msm_gem_address_space {
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut kms: *mut msm_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_kms);
    let mut funcs: *const msm_kms_funcs = (core::ptr::null_mut::<core::ffi::c_void>() as *const msm_kms_funcs);
    let mut aspace: *mut msm_gem_address_space = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_gem_address_space);
    if (((!(!(dev).is_null()))) || ((!(!((*(dev)).dev_private).is_null())))) {
        return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut msm_gem_address_space);
    }
    r#priv = (((*(dev)).dev_private) as *mut msm_drm_private);
    kms = (*(r#priv)).kms;
    if (!(!(kms).is_null())) {
        return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut msm_gem_address_space);
    }
    funcs = (*(kms)).funcs;
    if (((!(!(funcs).is_null()))) || ((!(((*(funcs)).get_address_space).is_some())))) {
        return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut msm_gem_address_space);
    }
    aspace = (((*(funcs)).get_address_space).unwrap_unchecked())((*(r#priv)).kms, domain);
    return (((if !(aspace).is_null() { ((aspace) as *mut core::ffi::c_void) } else { __kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64) })) as *mut msm_gem_address_space);
}

// source line 2286
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_get_mixer_count(mut r#priv: *mut msm_drm_private, mut mode: *const drm_display_mode, mut res: *const msm_resource_caps_info, mut num_lm: *mut u32) -> i32 {
    let mut kms: *mut msm_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_kms);
    let mut funcs: *const msm_kms_funcs = (core::ptr::null_mut::<core::ffi::c_void>() as *const msm_kms_funcs);
    if (!(!(r#priv).is_null())) {
        __drm_err(((b"invalid drm private struct\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    kms = (*(r#priv)).kms;
    if (!(!(kms).is_null())) {
        __drm_err(((b"invalid msm kms struct\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    funcs = (*(kms)).funcs;
    if (((!(!(funcs).is_null()))) || ((!(((*(funcs)).get_mixer_count).is_some())))) {
        __drm_err(((b"invalid function pointers\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    return (((*(funcs)).get_mixer_count).unwrap_unchecked())((((*(r#priv)).kms) as *const msm_kms), mode, res, num_lm);
}

// source line 2313
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_get_dsc_count(mut r#priv: *mut msm_drm_private, mut hdisplay: u32, mut num_dsc: *mut u32) -> i32 {
    let mut kms: *mut msm_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_kms);
    let mut funcs: *const msm_kms_funcs = (core::ptr::null_mut::<core::ffi::c_void>() as *const msm_kms_funcs);
    if (!(!(r#priv).is_null())) {
        __drm_err(((b"invalid drm private struct\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    kms = (*(r#priv)).kms;
    if (!(!(kms).is_null())) {
        __drm_err(((b"invalid msm kms struct\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    funcs = (*(kms)).funcs;
    if (((!(!(funcs).is_null()))) || ((!(((*(funcs)).get_dsc_count).is_some())))) {
        __drm_err(((b"invalid function pointers\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    return (((*(funcs)).get_dsc_count).unwrap_unchecked())((((*(r#priv)).kms) as *const msm_kms), hdisplay, num_dsc);
}

// source line 2339
unsafe extern "C" fn msm_drm_bind(mut dev: *mut device) -> i32 {
    return msm_drm_component_init(dev);
}

// source line 2344
unsafe extern "C" fn msm_drm_unbind(mut dev: *mut device) {
    msm_drm_uninit(dev);
}

// source line 2354
unsafe extern "C" fn msm_drm_component_dependency_check(mut dev: *mut device) -> i32 {
    let mut node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut np: *mut device_node = (*(dev)).of_node;
    let mut i: u32 = 0 as u32;
    if (!((of_device_is_compatible((((*(dev)).of_node) as *const device_node), ((b"qcom,sde-kms\0".as_ptr()) as *const u8))) != 0)) {
        return (0 as i32);
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            node = of_parse_phandle(((np) as *const device_node), ((b"connectors\0".as_ptr()) as *const u8), ((i) as i32));
            if (!(!(node).is_null())) {
                break '__kf_loop_1;
            }
            if (((((((((of_node_name_eq(((node) as *const device_node), ((b"qcom,sde_rscc\0".as_ptr()) as *const u8))) as i32)) != 0) || ((((of_node_name_eq(((node) as *const device_node), ((b"qcom,sde_cesta\0".as_ptr()) as *const u8))) as i32)) != 0))) && ((((of_device_is_available(((node) as *const device_node))) as i32)) != 0))) && ((of_node_check_flag(((node) as *const device_node), (((3 as i32)) as u64))) != 0)) {
                let mut pdev: *mut platform_device = of_find_device_by_node(node);
                if (!(!(platform_get_drvdata(((pdev) as *const platform_device))).is_null())) {
                    { {
}
_dev_err(((dev) as *const device), ((b"[%s:%d] qcom,sde_rscc/qcom,sde_cesta not probed yet\n\0".as_ptr()) as *const u8), ((b"msm_drm_component_dependency_check\0".as_ptr()) as *const u8), (2375 as i32));
 };
                    return ((517 as i32)).wrapping_neg();
                } else {
                    return (0 as i32);
                }
            }
        }
    }
    return (0 as i32);
}

// source line 2389
unsafe extern "C" fn msm_pdev_probe(mut pdev: *mut platform_device) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut r#match: *mut component_match = (core::ptr::null_mut::<core::ffi::c_void>() as *mut component_match);
    ret = msm_drm_component_dependency_check((((&raw mut (*(pdev)).dev)) as *mut device));
    if (ret) != 0 {
        return ret;
    }
    ret = msm_drm_device_init(pdev, (((&raw mut (msm_driver))) as *mut drm_driver));
    if (ret) != 0 {
        return ret;
    }
    ret = add_display_components((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw mut (r#match))) as *mut *mut component_match));
    if (ret) != 0 {
        return ret;
    }
    if (!(!(r#match).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    ((*(pdev)).dev).coherent_dma_mask = (4294967295 as u64);
    return component_master_add_with_match((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (msm_drm_ops))) as *const component_master_ops), r#match);
}

// source line 2412
unsafe extern "C" fn msm_pdev_remove(mut pdev: *mut platform_device) {
    component_master_del((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (msm_drm_ops))) as *const component_master_ops));
    of_platform_depopulate((((&raw mut (*(pdev)).dev)) as *mut device));
}

// source line 2419
unsafe extern "C" fn msm_pdev_shutdown(mut pdev: *mut platform_device) {
    let mut ddev: *mut drm_device = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut drm_device);
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    if (!(!(ddev).is_null())) {
        __drm_err(((b"invalid drm device node\n\0".as_ptr()) as *const u8));
        return;
    }
    r#priv = (((*(ddev)).dev_private) as *mut msm_drm_private);
    if (((!(!(r#priv).is_null()))) || ((!((*(r#priv)).registered)))) {
        __drm_err(((b"invalid msm drm private node or drm dev not registered\n\0".as_ptr()) as *const u8));
        return;
    }
    msm_lastclose(ddev);
    (*(r#priv)).shutdown_in_progress = ((1 as i32)) != 0;
}

// source line 2461
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn msm_drm_register() -> i32 {
    if (!(modeset)) {
        return ((22 as i32)).wrapping_neg();
    }
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"init\n\0".as_ptr()) as *const u8));
    sde_rsc_rpmh_register();
    sde_rsc_register();
    sde_cesta_register();
    msm_smmu_driver_init();
    sde_wb_register();
    __platform_driver_register((((&raw mut (msm_platform_driver))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"msm_drm\0".as_ptr()) as *const u8));
    dsi_display_register();
    msm_hdcp_register();
    dp_display_register();
    hdmi_display_register();
    msm_dsi_register();
    msm_edp_register();
    sde_shd_register();
    msm_lease_drm_register();
    return (0 as i32);
}

// source line 2484
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn msm_drm_unregister() {
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"fini\n\0".as_ptr()) as *const u8));
    msm_lease_drm_unregister();
    sde_wb_unregister();
    msm_edp_unregister();
    msm_dsi_unregister();
    sde_rotator_smmu_driver_unregister();
    sde_rotator_unregister();
    msm_smmu_driver_cleanup();
    msm_hdcp_unregister();
    hdmi_display_unregister();
    dp_display_unregister();
    dsi_display_unregister();
    sde_cesta_unregister();
    sde_rsc_unregister();
    sde_shd_unregister();
    platform_driver_unregister((((&raw mut (msm_platform_driver))) as *mut platform_driver));
}

