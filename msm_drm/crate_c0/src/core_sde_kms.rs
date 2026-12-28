// ===========================================================================
// LAYER 1: Module Core Logic — sde_kms
// Source: qcom/opensource/display-drivers/msm/sde/sde_kms.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_msm_drm_c0_t46_dma_map_single_attrs"]
    fn dma_map_single_attrs(dev: *mut device, ptr: *mut core::ffi::c_void, size: u64, dir: u32, attrs: u64) -> u64;
    #[link_name = "__kabi_wrap_msm_drm_c0_t46_trace_tracing_mark_write"]
    fn trace_tracing_mark_write(trace_type: u8, task: *const task_struct, name: *const u8, value: i32);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    #[unsafe(link_section = "__tracepoint_check")]
    #[used(compiler)]
    pub static __trace_check_tracing_mark_write: [u8; 19] = [116u8, 114u8, 97u8, 99u8, 105u8, 110u8, 103u8, 95u8, 109u8, 97u8, 114u8, 107u8, 95u8, 119u8, 114u8, 105u8, 116u8, 101u8, 0u8];
    pub static mut iommu_ports: [*const u8; 1] = unsafe { { let mut __init: [*const u8; 1] = core::mem::zeroed();
__init[0] = ((b"mdp_0\0".as_ptr()) as *const u8);
__init } };
    pub static mut sdecustom: bool = ((1 as i32)) != 0;
    pub static __param_str_sdecustom: [u8; 10] = [115u8, 100u8, 101u8, 99u8, 117u8, 115u8, 116u8, 111u8, 109u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_sdecustom: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_sdecustom))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_ops_bool))) as *const kernel_param_ops);
__init.perm = (((256 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arg = (((((&raw mut (sdecustom))) as *mut bool)) as *mut core::ffi::c_void);
__init } };
    pub static kms_funcs: msm_kms_funcs = unsafe { { let mut __init: msm_kms_funcs = core::mem::zeroed();
__init.hw_init = Some(sde_kms_hw_init);
__init.postinit = Some(sde_kms_postinit);
__init.irq_preinstall = Some(sde_irq_preinstall);
__init.irq_postinstall = Some(sde_irq_postinstall);
__init.irq_uninstall = Some(sde_irq_uninstall);
__init.irq = Some(sde_irq);
__init.preclose = Some(sde_kms_preclose);
__init.lastclose = Some(sde_kms_lastclose);
__init.prepare_fence = Some(sde_kms_prepare_fence);
__init.prepare_commit = Some(sde_kms_prepare_commit);
__init.commit = Some(sde_kms_commit);
__init.complete_commit = Some(sde_kms_complete_commit);
__init.get_msm_mode = Some(sde_kms_get_msm_mode);
__init.wait_for_crtc_commit_done = Some(sde_kms_wait_for_commit_done);
__init.wait_for_tx_complete = Some(sde_kms_wait_for_frame_transfer_complete);
__init.check_modified_format = Some(sde_format_check_modified_format);
__init.atomic_check = Some(sde_kms_atomic_check);
__init.get_format = Some(sde_get_msm_format);
__init.round_pixclk = Some(sde_kms_round_pixclk);
__init.display_early_wakeup = Some(sde_kms_display_early_wakeup);
__init.display_early_ept_hint = Some(sde_kms_display_early_ept_hint);
__init.pm_suspend = Some(sde_kms_pm_suspend);
__init.pm_resume = Some(sde_kms_pm_resume);
__init.destroy = Some(sde_kms_destroy);
__init.debugfs_destroy = Some(sde_kms_debugfs_destroy);
__init.cont_splash_config = Some(sde_kms_cont_splash_config);
__init.register_events = Some(_sde_kms_register_events);
__init.get_address_space = Some(_sde_kms_get_address_space);
__init.get_address_space_device = Some(_sde_kms_get_address_space_device);
__init.postopen = Some(_sde_kms_post_open);
__init.check_for_splash = Some(sde_kms_check_for_splash);
__init.trigger_null_flush = Some(sde_kms_trigger_null_flush);
__init.get_mixer_count = Some(sde_kms_get_mixer_count);
__init.get_dsc_count = Some(sde_kms_get_dsc_count);
__init.in_trusted_vm = Some(sde_kms_in_trusted_vm);
__init.in_loopback_mode = Some(sde_kms_in_loopback_mode);
__init } };
}
use __globals::__trace_check_tracing_mark_write;
use __globals::iommu_ports;
use __globals::sdecustom;
use __globals::__param_str_sdecustom;
use __globals::__param_sdecustom;
use __globals::kms_funcs;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___tracepoint_tracing_mark_write: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __tracepoint_tracing_mark_write ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___traceiter_tracing_mark_write: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __traceiter_tracing_mark_write ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___SCK__tp_func_tracing_mark_write: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __SCK__tp_func_tracing_mark_write ; .previous");

// source line 147
#[inline(always)]
unsafe extern "C" fn sde_kms_in_loopback_mode(mut crtc_state: *mut drm_crtc_state) -> bool {
    let mut cstate: *mut sde_crtc_state = { {
}
(((((((crtc_state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    return (*(cstate)).in_loopback_transition;
}

// source line 154
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_is_custom_client() -> bool {
    return sdecustom;
}

// source line 160
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_debugfs_get_root(mut sde_kms: *mut sde_kms) -> *mut core::ffi::c_void {
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    if (((((!(!(sde_kms).is_null()))) || ((!(!((*(sde_kms)).dev).is_null()))))) || ((!(!((*((*(sde_kms)).dev)).dev_private).is_null())))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    r#priv = (((*((*(sde_kms)).dev)).dev_private) as *mut msm_drm_private);
    return (((*(r#priv)).debug_root) as *mut core::ffi::c_void);
}

// source line 171
unsafe extern "C" fn _sde_debugfs_init(mut sde_kms: *mut sde_kms) -> i32 {
    let mut p: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut rc: i32 = 0 as i32;
    let mut debugfs_root: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    p = ((sde_hw_util_get_log_mask_ptr()) as *mut core::ffi::c_void);
    if (((!(!(sde_kms).is_null()))) || ((!(!(p).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    debugfs_root = sde_debugfs_get_root(sde_kms);
    if (!(!(debugfs_root).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    debugfs_create_x32(((b"hw_log_mask\0".as_ptr()) as *const u8), (((384 as i32)) as u16), ((debugfs_root) as *mut dentry), ((p) as *mut u32));
    sde_debugfs_vbif_init(sde_kms, ((debugfs_root) as *mut dentry));
    sde_debugfs_core_irq_init(sde_kms, ((debugfs_root) as *mut dentry));
    rc = sde_core_perf_debugfs_init((((&raw mut (*(sde_kms)).perf)) as *mut sde_core_perf), ((debugfs_root) as *mut dentry));
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to init perf %d\n\0".as_ptr()) as *const u8), ((b"_sde_debugfs_init\0".as_ptr()) as *const u8), (194 as i32), rc) };
        return rc;
    }
    sde_rm_debugfs_init((((&raw mut (*(sde_kms)).rm)) as *mut sde_rm), ((debugfs_root) as *mut dentry));
    if ((*((*(sde_kms)).catalog)).qdss_count) != 0 {
        debugfs_create_u32(((b"qdss\0".as_ptr()) as *const u8), (((384 as i32)) as u16), ((debugfs_root) as *mut dentry), (((((&raw mut (*(sde_kms)).qdss_enabled)) as *mut bool)) as *mut u32));
    }
    debugfs_create_u32(((b"pm_suspend_clk_dump\0".as_ptr()) as *const u8), (((384 as i32)) as u16), ((debugfs_root) as *mut dentry), (((((&raw mut (*(sde_kms)).pm_suspend_clk_dump)) as *mut bool)) as *mut u32));
    debugfs_create_u32(((b"hw_fence_status\0".as_ptr()) as *const u8), (((384 as i32)) as u16), ((debugfs_root) as *mut dentry), (((&raw mut (*(sde_kms)).debugfs_hw_fence)) as *mut u32));
    debugfs_create_u32(((b"disable_early_EPT_handling\0".as_ptr()) as *const u8), (((384 as i32)) as u16), ((debugfs_root) as *mut dentry), (((&raw mut (*(sde_kms)).debugfs_early_ept_handling)) as *mut u32));
    return (0 as i32);
}

// source line 212
unsafe extern "C" fn sde_kms_debugfs_destroy(mut kms: *mut msm_kms) {
    let mut sde_kms: *mut sde_kms = { {
}
(((((((kms) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_kms) };
    if !(sde_kms).is_null() {
        sde_debugfs_vbif_destroy(sde_kms);
        sde_debugfs_core_irq_destroy(sde_kms);
    }
}

// source line 223
unsafe extern "C" fn _sde_kms_dump_clks_state(mut sde_kms: *mut sde_kms) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut dev: *mut device = (*((*(sde_kms)).dev)).dev;
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            { {
}
_printk(((b"\x016[drm] runtime PM suspended:%d\0".as_ptr()) as *const u8), ((pm_runtime_suspended(dev)) as i32)) };
        } else {
            { {
}
_printk(((b"\x016[drm:%s:%d] runtime PM suspended:%d\0".as_ptr()) as *const u8), ((b"_sde_kms_dump_clks_state\0".as_ptr()) as *const u8), (228 as i32), ((pm_runtime_suspended(dev)) as i32)) };
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(sde_kms)).dsi_display_count))) { break '__kf_loop_1; }
            dsi_display_dump_clks_state((((*((*(sde_kms)).dsi_displays).wrapping_offset((i) as isize))) as *mut dsi_display));
        }
    }
    return (0 as i32);
}

// source line 252
unsafe extern "C" fn sde_kms_wait_for_frame_transfer_complete(mut kms: *mut msm_kms, mut crtc: *mut drm_crtc) {
    let mut encoder: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    let mut dev: *mut drm_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_device);
    let mut ret: i32 = 0 as i32;
    if (((((((!(!(kms).is_null()))) || ((!(!(crtc).is_null()))))) || ((!(!((*(crtc)).state).is_null()))))) || ((!(!((*(crtc)).dev).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid params\n\0".as_ptr()) as *const u8), ((b"sde_kms_wait_for_frame_transfer_complete\0".as_ptr()) as *const u8), (260 as i32)) };
        return;
    }
    if (!((*((*(crtc)).state)).enable)) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[crtc:%d] not enable\n\0".as_ptr()) as *const u8), ((*(crtc)).base).id);
            } else {
                (0 as i32);
            }
        }
        return;
    }
    if (!((*((*(crtc)).state)).active)) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[crtc:%d] not active\n\0".as_ptr()) as *const u8), ((*(crtc)).base).id);
            } else {
                (0 as i32);
            }
        }
        return;
    }
    dev = (*(crtc)).dev;
    {
        encoder = { {
}
((((((((*((((&raw mut ((*(dev)).mode_config).encoder_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut drm_encoder = { {
}
(((((((((*(encoder)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) }; encoder = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(encoder)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*(dev)).mode_config).encoder_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(encoder)).crtc) != (crtc)) {
                continue '__kf_loop_1;
            }
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_kms_wait_for_frame_transfer_complete\0".as_ptr()) as *const u8), (284 as i32), (4 as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (3235823343 as u32));
            ret = sde_encoder_wait_for_event(encoder, (((1 as i32)) as u32));
            if (((ret) != 0) && (((ret) != (((11 as i32)).wrapping_neg())))) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error][crtc: %d][enc: %d] wait for commit done returned %d\n\0".as_ptr()) as *const u8), ((b"sde_kms_wait_for_frame_transfer_complete\0".as_ptr()) as *const u8), (289 as i32), ((*(crtc)).base).id, ((*(encoder)).base).id, ret) };
                break '__kf_loop_1;
            }
        }
    }
}

// source line 295
unsafe extern "C" fn _sde_kms_secure_ctrl_xin_clients(mut sde_kms: *mut sde_kms, mut crtc: *mut drm_crtc, mut enable: bool) -> i32 {
    let mut dev: *mut drm_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_device);
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut sde_cfg: *mut sde_mdss_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_mdss_cfg);
    let mut plane: *mut drm_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_plane);
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    dev = (*(sde_kms)).dev;
    r#priv = (((*(dev)).dev_private) as *mut msm_drm_private);
    sde_cfg = (*(sde_kms)).catalog;
    ret = sde_vbif_halt_xin_mask(sde_kms, (*(sde_cfg)).sui_block_xin_mask, enable);
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to halt some xin-clients, ret:%d\n\0".as_ptr()) as *const u8), ((b"_sde_kms_secure_ctrl_xin_clients\0".as_ptr()) as *const u8), (311 as i32), ret) };
        return ret;
    }
    if enable {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(r#priv)).num_planes))) { break '__kf_loop_1; }
                plane = (*((((&raw mut (*(r#priv)).planes)) as *mut *mut drm_plane)).wrapping_offset((i) as isize));
                sde_plane_secure_ctrl_xin_client(plane, crtc);
            }
        }
    }
    return (0 as i32);
}

// source line 330
unsafe extern "C" fn _sde_kms_scm_call(mut sde_kms: *mut sde_kms, mut vmid: i32) -> i32 {
    let mut dummy: device = core::mem::zeroed::<device>();
    let mut dma_handle: u64 = 0 as u64;
    let mut num_sids: u32 = 0 as u32;
    let mut sec_sid: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut sde_cfg: *mut sde_mdss_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_mdss_cfg);
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut shm: qtee_shm = core::mem::zeroed::<qtee_shm>();
    let mut qtee_en: bool = false;
    let mut mem_addr: u64 = 0 as u64;
    let mut mem_size: u64 = 0 as u64;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_map_error: {
        dummy = core::mem::zeroed::<device>();
        sde_cfg = (*(sde_kms)).catalog;
        ret = (0 as i32);
        qtee_en = qtee_shmbridge_is_enabled();
        num_sids = (*(sde_cfg)).sec_sid_mask_count;
        if (!((num_sids) != 0)) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]secure SID masks not configured, vmid 0x%x\n\0".as_ptr()) as *const u8), ((b"_sde_kms_scm_call\0".as_ptr()) as *const u8), (345 as i32), vmid) };
            return ((22 as i32)).wrapping_neg();
        }
        if qtee_en {
            ret = qtee_shmbridge_allocate_shm(((((num_sids) as u64)).wrapping_mul((4u64))), (((&raw mut (shm))) as *mut qtee_shm));
            if (ret) != 0 {
                return ((12 as i32)).wrapping_neg();
            }
            sec_sid = (((shm).vaddr) as *mut u32);
            mem_addr = (shm).paddr;
            mem_size = (((4u64)).wrapping_mul(((num_sids) as u64)));
        } else {
            sec_sid = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof(((num_sids) as u64), (4u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof(((num_sids) as u64), (4u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u32);
            if (!(!(sec_sid).is_null())) {
                return ((12 as i32)).wrapping_neg();
            }
            mem_addr = virt_to_phys(((sec_sid) as *const core::ffi::c_void));
            mem_size = (((4u64)).wrapping_mul(((num_sids) as u64)));
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (num_sids))) { break '__kf_loop_1; }
                (*(sec_sid).wrapping_offset((i) as isize)) = (*((((&raw mut (*(sde_cfg)).sec_sid_mask)) as *mut u32)).wrapping_offset((i) as isize));
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"sid_mask[%d]: %d\n\0".as_ptr()) as *const u8), i, (*(sec_sid).wrapping_offset((i) as isize)));
                    } else {
                        (0 as i32);
                    }
                }
            }
        }
        ret = dma_coerce_mask_and_coherent((((&raw mut (dummy))) as *mut device), (18446744073709551615 as u64));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]Failed to set dma mask for dummy dev %d\n\0".as_ptr()) as *const u8), ((b"_sde_kms_scm_call\0".as_ptr()) as *const u8), (379 as i32), ret) };
            break '__lbl_map_error;
        }
        set_dma_ops((((&raw mut (dummy))) as *mut device), (core::ptr::null_mut::<core::ffi::c_void>() as *const dma_map_ops));
        dma_handle = dma_map_single_attrs((((&raw mut (dummy))) as *mut device), ((sec_sid) as *mut core::ffi::c_void), ((((num_sids) as u64)).wrapping_mul((4u64))), (((1 as i32)) as u32), (0 as u64));
        if (dma_mapping_error((((&raw mut (dummy))) as *mut device), dma_handle)) != 0 {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]dma_map_single for dummy dev failed vmid 0x%x\n\0".as_ptr()) as *const u8), ((b"_sde_kms_scm_call\0".as_ptr()) as *const u8), (388 as i32), vmid) };
            break '__lbl_map_error;
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"calling scm_call for vmid 0x%x, num_sids %d, qtee_en %d\0".as_ptr()) as *const u8), vmid, num_sids, ((qtee_en) as i32));
            } else {
                (0 as i32);
            }
        }
        ret = qcom_scm_mem_protect_sd_ctrl((((26 as i32)) as u32), mem_addr, mem_size, ((vmid) as u32));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]Error:scm_call2, vmid %d, ret%d\n\0".as_ptr()) as *const u8), ((b"_sde_kms_scm_call\0".as_ptr()) as *const u8), (398 as i32), vmid, ret) };
        }
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_kms_scm_call\0".as_ptr()) as *const u8), (400 as i32), ((-1i128) as i32), (24 as i32), (26 as i32), mem_size, vmid, ((qtee_en) as i32), num_sids, ret, (3235823343 as u32));
        dma_unmap_single_attrs((((&raw mut (dummy))) as *mut device), dma_handle, ((((num_sids) as u64)).wrapping_mul((4u64))), (((1 as i32)) as u32), (0 as u64));
    } // label: map_error
    if qtee_en {
        qtee_shmbridge_free_shm((((&raw mut (shm))) as *mut qtee_shm));
    } else {
        kfree(((sec_sid) as *const core::ffi::c_void));
    }
    return ret;
    0 as i32
}

// source line 414
unsafe extern "C" fn _sde_kms_detach_all_cb(mut sde_kms: *mut sde_kms, mut vmid: u32) -> i32 {
    let mut ret: u32 = 0 as u32;
    '__lbl_mmu_error: {
        '__lbl_scm_error: {
            if ((atomic_inc_return((((&raw mut (*(sde_kms)).detach_all_cb)) as *mut atomic_t))) > ((1 as i32))) {
                return (0 as i32);
            }
            ret = ((sde_kms_mmu_detach(sde_kms, ((0 as i32)) != 0)) as u32);
            if (ret) != 0 {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to detach all cb ret:%d\n\0".as_ptr()) as *const u8), ((b"_sde_kms_detach_all_cb\0".as_ptr()) as *const u8), (424 as i32), ret) };
                break '__lbl_mmu_error;
            }
            ret = ((_sde_kms_scm_call(sde_kms, ((vmid) as i32))) as u32);
            if (ret) != 0 {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]scm call failed for vmid:%d\n\0".as_ptr()) as *const u8), ((b"_sde_kms_detach_all_cb\0".as_ptr()) as *const u8), (430 as i32), vmid) };
                break '__lbl_scm_error;
            }
            return (0 as i32);
        } // label: scm_error
        sde_kms_mmu_attach(sde_kms, ((0 as i32)) != 0);
    } // label: mmu_error
    atomic_dec((((&raw mut (*(sde_kms)).detach_all_cb)) as *mut atomic_t));
    return ((ret) as i32);
    0 as i32
}

// source line 443
unsafe extern "C" fn _sde_kms_attach_all_cb(mut sde_kms: *mut sde_kms, mut vmid: u32, mut old_vmid: u32) -> i32 {
    let mut ret: u32 = 0 as u32;
    '__lbl_scm_error: {
        '__lbl_mmu_error: {
            if ((atomic_dec_return((((&raw mut (*(sde_kms)).detach_all_cb)) as *mut atomic_t))) != ((0 as i32))) {
                return (0 as i32);
            }
            ret = ((_sde_kms_scm_call(sde_kms, ((vmid) as i32))) as u32);
            if (ret) != 0 {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]scm call failed for vmid:%d\n\0".as_ptr()) as *const u8), ((b"_sde_kms_attach_all_cb\0".as_ptr()) as *const u8), (453 as i32), vmid) };
                break '__lbl_scm_error;
            }
            ret = ((sde_kms_mmu_attach(sde_kms, ((0 as i32)) != 0)) as u32);
            if (ret) != 0 {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to attach all cb ret:%d\n\0".as_ptr()) as *const u8), ((b"_sde_kms_attach_all_cb\0".as_ptr()) as *const u8), (460 as i32), ret) };
                break '__lbl_mmu_error;
            }
            return (0 as i32);
        } // label: mmu_error
        _sde_kms_scm_call(sde_kms, ((old_vmid) as i32));
    } // label: scm_error
    atomic_inc((((&raw mut (*(sde_kms)).detach_all_cb)) as *mut atomic_t));
    return ((ret) as i32);
    0 as i32
}

// source line 473
unsafe extern "C" fn _sde_kms_detach_sec_cb(mut sde_kms: *mut sde_kms, mut vmid: i32) -> i32 {
    let mut csf_ver: csf_version = core::mem::zeroed::<csf_version>();
    let mut ret: i32 = 0 as i32;
    '__lbl_mmu_error: {
        '__lbl_scm_error: {
            csf_ver = core::mem::zeroed::<csf_version>();
            if ((atomic_inc_return((((&raw mut (*(sde_kms)).detach_sec_cb)) as *mut atomic_t))) > ((1 as i32))) {
                return (0 as i32);
            }
            ret = sde_kms_mmu_detach(sde_kms, ((1 as i32)) != 0);
            if (ret) != 0 {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to detach sec cb ret:%d\n\0".as_ptr()) as *const u8), ((b"_sde_kms_detach_sec_cb\0".as_ptr()) as *const u8), (486 as i32), ret) };
                break '__lbl_mmu_error;
            }
            ret = _sde_kms_scm_call(sde_kms, vmid);
            if (ret) != 0 {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]scm call failed for vmid:%d\n\0".as_ptr()) as *const u8), ((b"_sde_kms_detach_sec_cb\0".as_ptr()) as *const u8), (492 as i32), vmid) };
                break '__lbl_scm_error;
            }
            ret = smmu_proxy_get_csf_version((((&raw mut (csf_ver))) as *mut csf_version));
            if (ret) != 0 {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]error in getting csf version, ret:%d\n\0".as_ptr()) as *const u8), ((b"_sde_kms_detach_sec_cb\0".as_ptr()) as *const u8), (499 as i32), ret) };
                break '__lbl_scm_error;
            }
            if (((((csf_ver).arch_ver) == ((((2 as i32)) as u32)))) && ((((csf_ver).max_ver) == ((((5 as i32)) as u32))))) {
                ret = smmu_proxy_switch_sid((*((*(sde_kms)).dev)).dev, (0 as u32));
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]smmu proxy switch sid failed, ret:%d\n\0".as_ptr()) as *const u8), ((b"_sde_kms_detach_sec_cb\0".as_ptr()) as *const u8), (506 as i32), ret) };
                    break '__lbl_scm_error;
                }
            }
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_kms_detach_sec_cb\0".as_ptr()) as *const u8), (511 as i32), ((-1i128) as i32), vmid, (csf_ver).arch_ver, (csf_ver).max_ver, (csf_ver).min_ver, ret, (3235823343 as u32));
            return (0 as i32);
        } // label: scm_error
        sde_kms_mmu_attach(sde_kms, ((1 as i32)) != 0);
    } // label: mmu_error
    atomic_dec((((&raw mut (*(sde_kms)).detach_sec_cb)) as *mut atomic_t));
    return ret;
    0 as i32
}

// source line 522
unsafe extern "C" fn _sde_kms_attach_sec_cb(mut sde_kms: *mut sde_kms, mut vmid: u32, mut old_vmid: u32) -> i32 {
    let mut csf_ver: csf_version = core::mem::zeroed::<csf_version>();
    let mut ret: i32 = 0 as i32;
    '__lbl_scm_error: {
        '__lbl_mmu_error: {
            csf_ver = core::mem::zeroed::<csf_version>();
            if ((atomic_dec_return((((&raw mut (*(sde_kms)).detach_sec_cb)) as *mut atomic_t))) != ((0 as i32))) {
                return (0 as i32);
            }
            ret = smmu_proxy_get_csf_version((((&raw mut (csf_ver))) as *mut csf_version));
            if (ret) != 0 {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]error in getting csf version, ret:%d\n\0".as_ptr()) as *const u8), ((b"_sde_kms_attach_sec_cb\0".as_ptr()) as *const u8), (536 as i32), ret) };
                break '__lbl_scm_error;
            }
            if (((((csf_ver).arch_ver) == ((((2 as i32)) as u32)))) && ((((csf_ver).max_ver) == ((((5 as i32)) as u32))))) {
                ret = smmu_proxy_switch_sid((*((*(sde_kms)).dev)).dev, (((1 as i32)) as u32));
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]smmu proxy switch sid failed, rc:%d\n\0".as_ptr()) as *const u8), ((b"_sde_kms_attach_sec_cb\0".as_ptr()) as *const u8), (543 as i32), ret) };
                    break '__lbl_scm_error;
                }
            }
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_kms_attach_sec_cb\0".as_ptr()) as *const u8), (548 as i32), ((-1i128) as i32), vmid, (csf_ver).arch_ver, (csf_ver).max_ver, (csf_ver).min_ver, ret, (3235823343 as u32));
            ret = _sde_kms_scm_call(sde_kms, ((vmid) as i32));
            if (ret) != 0 {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]scm call failed for vmid:%d\n\0".as_ptr()) as *const u8), ((b"_sde_kms_attach_sec_cb\0".as_ptr()) as *const u8), (552 as i32), vmid) };
                break '__lbl_scm_error;
            }
            ret = sde_kms_mmu_attach(sde_kms, ((1 as i32)) != 0);
            if (ret) != 0 {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to attach sec cb ret:%d\n\0".as_ptr()) as *const u8), ((b"_sde_kms_attach_sec_cb\0".as_ptr()) as *const u8), (558 as i32), ret) };
                break '__lbl_mmu_error;
            }
            return (0 as i32);
        } // label: mmu_error
        _sde_kms_scm_call(sde_kms, ((old_vmid) as i32));
    } // label: scm_error
    atomic_inc((((&raw mut (*(sde_kms)).detach_sec_cb)) as *mut atomic_t));
    return ret;
    0 as i32
}

// source line 571
unsafe extern "C" fn _sde_kms_sui_misr_ctrl(mut sde_kms: *mut sde_kms, mut crtc: *mut drm_crtc, mut enable: bool) -> i32 {
    let mut ret: i32 = 0 as i32;
    if enable {
        ret = pm_runtime_resume_and_get((*((*(sde_kms)).dev)).dev);
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to enable power resource %d\n\0".as_ptr()) as *const u8), ((b"_sde_kms_sui_misr_ctrl\0".as_ptr()) as *const u8), (579 as i32), ret) };
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_kms_sui_misr_ctrl\0".as_ptr()) as *const u8), (580 as i32), ((-1i128) as i32), ret, (60333 as i32), (3235823343 as u32));
            return ret;
        }
        sde_crtc_misr_setup(crtc, ((1 as i32)) != 0, (((1 as i32)) as u32));
        ret = _sde_kms_secure_ctrl_xin_clients(sde_kms, crtc, ((1 as i32)) != 0);
        if (ret) != 0 {
            sde_crtc_misr_setup(crtc, ((0 as i32)) != 0, (0 as u32));
            pm_runtime_put_sync((*((*(sde_kms)).dev)).dev);
            return ret;
        }
    } else {
        _sde_kms_secure_ctrl_xin_clients(sde_kms, crtc, ((0 as i32)) != 0);
        sde_crtc_misr_setup(crtc, ((0 as i32)) != 0, (0 as u32));
        pm_runtime_put_sync((*((*(sde_kms)).dev)).dev);
    }
    return (0 as i32);
}

// source line 602
unsafe extern "C" fn _sde_kms_secure_ctrl(mut sde_kms: *mut sde_kms, mut crtc: *mut drm_crtc, mut post_commit: bool) -> i32 {
    let mut smmu_state: *mut sde_kms_smmu_state_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms_smmu_state_data);
    let mut old_smmu_state: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut vmid: u32 = 0 as u32;
    '__lbl_end: {
        smmu_state = (((&raw mut (*(sde_kms)).smmu_state)) as *mut sde_kms_smmu_state_data);
        old_smmu_state = (((*(smmu_state)).state) as i32);
        ret = (0 as i32);
        if (((!(!(sde_kms).is_null()))) || ((!(!(crtc).is_null())))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid argument(s)\n\0".as_ptr()) as *const u8), ((b"_sde_kms_secure_ctrl\0".as_ptr()) as *const u8), (611 as i32)) };
            return ((22 as i32)).wrapping_neg();
        }
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_kms_secure_ctrl\0".as_ptr()) as *const u8), (617 as i32), ((-1i128) as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(smmu_state)).state, (*(smmu_state)).transition_type, ((post_commit) as i32), (*(smmu_state)).sui_misr_state, (*(smmu_state)).secure_level, (4369 as i32), (3235823343 as u32));
        if (((!(((*(smmu_state)).transition_type) != 0))) || ((((((*(smmu_state)).transition_type) == ((((2 as i32)) as u32)))) && ((!(post_commit)))))) {
            return (0 as i32);
        }
        if (((*(smmu_state)).sui_misr_state) == ((((1 as i32)) as u32))) {
            ret = _sde_kms_sui_misr_ctrl(sde_kms, crtc, ((1 as i32)) != 0);
            if (ret) != 0 {
                (*(smmu_state)).sui_misr_state = (0 as u32);
                break '__lbl_end;
            }
        }
        mutex_lock((((&raw mut (*(sde_kms)).secure_transition_lock)) as *mut mutex));
        match (((*(smmu_state)).state) as i128) {
            4 => '__kf_sw_1: {
                ret = _sde_kms_detach_all_cb(sde_kms, (((17 as i32)) as u32));
                if (!((ret) != 0)) {
                    (*(smmu_state)).state = (((1 as i32)) as u32);
                }
                break '__kf_sw_1;
            },
            3 => '__kf_sw_1: {
                ret = _sde_kms_attach_all_cb(sde_kms, (((10 as i32)) as u32), (((17 as i32)) as u32));
                if (!((ret) != 0)) {
                    (*(smmu_state)).state = (0 as u32);
                    (*(smmu_state)).secure_level = (0 as u32);
                }
                break '__kf_sw_1;
            },
            5 => '__kf_sw_1: {
                vmid = (((if (((*(smmu_state)).secure_level) == ((((1 as i32)) as u32))) { (17 as i32) } else { (29 as i32) })) as u32);
                ret = _sde_kms_detach_sec_cb(sde_kms, ((vmid) as i32));
                if (!((ret) != 0)) {
                    (*(smmu_state)).state = (((2 as i32)) as u32);
                }
                break '__kf_sw_1;
            },
            6 => '__kf_sw_1: {
                vmid = (((if (((*(smmu_state)).secure_level) == ((((1 as i32)) as u32))) { (17 as i32) } else { (29 as i32) })) as u32);
                ret = _sde_kms_attach_sec_cb(sde_kms, (((10 as i32)) as u32), vmid);
                if (!((ret) != 0)) {
                    (*(smmu_state)).state = (0 as u32);
                    (*(smmu_state)).secure_level = (0 as u32);
                }
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]crtc%d: invalid smmu state %d transition type %d\n\0".as_ptr()) as *const u8), ((b"_sde_kms_secure_ctrl\0".as_ptr()) as *const u8), (672 as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(smmu_state)).state, (*(smmu_state)).transition_type) };
                ret = ((22 as i32)).wrapping_neg();
                break '__kf_sw_1;
            },
        }
        mutex_unlock((((&raw mut (*(sde_kms)).secure_transition_lock)) as *mut mutex));
        if (((!((ret) != 0))) && ((((*(smmu_state)).sui_misr_state) == ((((2 as i32)) as u32))))) {
            ret = _sde_kms_sui_misr_ctrl(sde_kms, crtc, ((0 as i32)) != 0);
            if (ret) != 0 {
                break '__lbl_end;
            }
        }
    } // label: end
    (*(smmu_state)).transition_error = (0 as u32);
    if (ret) != 0 {
        (*(smmu_state)).transition_error = (((1 as i32)) as u32);
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]crtc%d: req_state %d, new_state %d, sec_lvl %d, ret %d\n\0".as_ptr()) as *const u8), ((b"_sde_kms_secure_ctrl\0".as_ptr()) as *const u8), (693 as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), old_smmu_state, (*(smmu_state)).state, (*(smmu_state)).secure_level, ret) };
        (*(smmu_state)).state = (*(smmu_state)).prev_state;
        (*(smmu_state)).secure_level = (*(smmu_state)).prev_secure_level;
        if (((*(smmu_state)).sui_misr_state) == ((((1 as i32)) as u32))) {
            _sde_kms_sui_misr_ctrl(sde_kms, crtc, ((0 as i32)) != 0);
        }
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"crtc %d: req_state %d, new_state %d, sec_lvl %d, ret %d\n\0".as_ptr()) as *const u8), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), old_smmu_state, (*(smmu_state)).state, (*(smmu_state)).secure_level, ret);
        } else {
            (0 as i32);
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_kms_secure_ctrl\0".as_ptr()) as *const u8), (709 as i32), ((-1i128) as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(smmu_state)).state, (*(smmu_state)).prev_state, (*(smmu_state)).transition_type, (*(smmu_state)).transition_error, (*(smmu_state)).secure_level, (*(smmu_state)).prev_secure_level, (*(smmu_state)).sui_misr_state, ret, (8738 as i32), (3235823343 as u32));
    (*(smmu_state)).sui_misr_state = (0 as u32);
    (*(smmu_state)).transition_type = (0 as u32);
    return ret;
    0 as i32
}

// source line 717
unsafe extern "C" fn sde_kms_prepare_secure_transition(mut kms: *mut msm_kms, mut state: *mut drm_atomic_commit) -> i32 {
    let mut crtc: *mut drm_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    let mut old_crtc_state: *mut drm_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc_state);
    let mut old_plane_state: *mut drm_plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_plane_state);
    let mut new_plane_state: *mut drm_plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_plane_state);
    let mut plane: *mut drm_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_plane);
    let mut plane_state: *mut drm_plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_plane_state);
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut dev: *mut drm_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_device);
    let mut i: i32 = 0 as i32;
    let mut ops: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut old_valid_fb: bool = false;
    let mut smmu_state: *mut sde_kms_smmu_state_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms_smmu_state_data);
    let mut funcs: *const drm_plane_helper_funcs = (core::ptr::null_mut::<core::ffi::c_void>() as *const drm_plane_helper_funcs);
    '__lbl_no_ops: {
        sde_kms = { {
}
(((((((kms) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_kms) };
        dev = (*(sde_kms)).dev;
        ops = (0 as i32);
        ret = (0 as i32);
        old_valid_fb = ((0 as i32)) != 0;
        smmu_state = (((&raw mut (*(sde_kms)).smmu_state)) as *mut sde_kms_smmu_state_data);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (((*((*(state)).dev)).mode_config).num_crtc))) { break '__kf_loop_1; }
                if (!(((!(((*((*(state)).crtcs).wrapping_offset((i) as isize))).ptr).is_null()) && (({ { { { { let __v: *mut drm_crtc = ((*((*(state)).crtcs).wrapping_offset((i) as isize))).ptr; crtc = __v; __v }; crtc }; { let __v: *mut drm_crtc_state = ((*((*(state)).crtcs).wrapping_offset((i) as isize))).old_state; old_crtc_state = __v; __v } }; old_crtc_state }; (1 as i32) }) != 0)))) {
                } else {
                    if (((!(!((*(crtc)).state).is_null()))) || ((!((*((*(crtc)).state)).active)))) {
                        continue '__kf_loop_1;
                    }
                    {
                        i = (0 as i32);
                        let mut __kf_first_2: bool = true;
                        '__kf_loop_2: loop {
                            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((i) < (((*((*(state)).dev)).mode_config).num_total_plane))) { break '__kf_loop_2; }
                            if (!(((!(((*((*(state)).planes).wrapping_offset((i) as isize))).ptr).is_null()) && (({ { { { { let __v: *mut drm_plane = ((*((*(state)).planes).wrapping_offset((i) as isize))).ptr; plane = __v; __v }; plane }; { let __v: *mut drm_plane_state = ((*((*(state)).planes).wrapping_offset((i) as isize))).old_state; plane_state = __v; __v } }; plane_state }; (1 as i32) }) != 0)))) {
                            } else {
                                if (!(!((*(plane_state)).crtc).is_null())) {
                                    continue '__kf_loop_2;
                                }
                                if !((*(plane_state)).fb).is_null() {
                                    old_valid_fb = ((1 as i32)) != 0;
                                    break '__kf_loop_2;
                                }
                            }
                        }
                    }
                    ops = sde_crtc_get_secure_transition_ops(crtc, old_crtc_state, old_valid_fb);
                    if ((ops) < ((0 as i32))) {
                        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid secure operations %x\n\0".as_ptr()) as *const u8), ((b"sde_kms_prepare_secure_transition\0".as_ptr()) as *const u8), (763 as i32), ops) };
                        return ops;
                    }
                    if (!((ops) != 0)) {
                        (*(smmu_state)).transition_error = (0 as u32);
                        break '__lbl_no_ops;
                    }
                    {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"%d:secure operations(%x) started on state:%pK\n\0".as_ptr()) as *const u8), ((*(crtc)).base).id, ops, (*(crtc)).state);
                        } else {
                            (0 as i32);
                        }
                    }
                    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_kms_prepare_secure_transition\0".as_ptr()) as *const u8), (774 as i32), ((-1i128) as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ops, (*(crtc)).state, ((old_valid_fb) as i32), (3235823343 as u32));
                    if (((((ops) as u64)) & ((2 as u64)))) != 0 {
                        {
                            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"wait_for_transfer_done\n\0".as_ptr()) as *const u8));
                            } else {
                                (0 as i32);
                            }
                        }
                        sde_kms_wait_for_frame_transfer_complete(kms, crtc);
                    }
                    if (((((ops) as u64)) & ((4 as u64)))) != 0 {
                        {
                            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"cleanup planes\n\0".as_ptr()) as *const u8));
                            } else {
                                (0 as i32);
                            }
                        }
                        drm_atomic_helper_cleanup_planes(dev, state);
                        {
                            i = (0 as i32);
                            let mut __kf_first_3: bool = true;
                            '__kf_loop_3: loop {
                                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                if !(((i) < (((*((*(state)).dev)).mode_config).num_total_plane))) { break '__kf_loop_3; }
                                if (!(((!(((*((*(state)).planes).wrapping_offset((i) as isize))).ptr).is_null()) && (({ { { { { { { let __v: *mut drm_plane = ((*((*(state)).planes).wrapping_offset((i) as isize))).ptr; plane = __v; __v }; plane }; { let __v: *mut drm_plane_state = ((*((*(state)).planes).wrapping_offset((i) as isize))).old_state; old_plane_state = __v; __v } }; old_plane_state }; { let __v: *mut drm_plane_state = ((*((*(state)).planes).wrapping_offset((i) as isize))).new_state; new_plane_state = __v; __v } }; new_plane_state }; (1 as i32) }) != 0)))) {
                                } else {
                                    sde_plane_destroy_fb(old_plane_state);
                                }
                            }
                        }
                    }
                    if (((((ops) as u64)) & ((1 as u64)))) != 0 {
                        {
                            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"secure ctrl\n\0".as_ptr()) as *const u8));
                            } else {
                                (0 as i32);
                            }
                        }
                        _sde_kms_secure_ctrl(sde_kms, crtc, ((0 as i32)) != 0);
                    }
                    if (((((ops) as u64)) & ((8 as u64)))) != 0 {
                        {
                            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"prepare planes %d\0".as_ptr()) as *const u8), (*((*(crtc)).state)).plane_mask);
                            } else {
                                (0 as i32);
                            }
                        }
                        {
                            plane = { {
}
((((((((*((((&raw mut ((*((*(crtc)).dev)).mode_config).plane_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_plane) };
                            let mut __kf_first_4: bool = true;
                            '__kf_loop_4: loop {
                                if __kf_first_4 { __kf_first_4 = false; } else { { let __v: *mut drm_plane = { {
}
(((((((((*(plane)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_plane) }; plane = __v; __v }; }
                                if !((!((list_is_head((((((&raw mut (*(plane)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*(crtc)).dev)).mode_config).plane_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_4; }
                                if (!(((((*((*(crtc)).state)).plane_mask) & (drm_plane_mask(((plane) as *const drm_plane))))) != 0)) {
                                } else {
                                    plane_state = (*(plane)).state;
                                    funcs = (*(plane)).helper_private;
                                    {
                                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"psde:%d FB[%u]\n\0".as_ptr()) as *const u8), ((*(plane)).base).id, ((*((*(plane)).fb)).base).id);
                                        } else {
                                            (0 as i32);
                                        }
                                    }
                                    if (!(!(funcs).is_null())) {
                                        continue '__kf_loop_4;
                                    }
                                    if ((((*(funcs)).prepare_fb).unwrap_unchecked())(plane, plane_state)) != 0 {
                                        ret = (((*(funcs)).prepare_fb).unwrap_unchecked())(plane, plane_state);
                                        if (ret) != 0 {
                                            return ret;
                                        }
                                    }
                                }
                            }
                        }
                    }
                    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_kms_prepare_secure_transition\0".as_ptr()) as *const u8), (816 as i32), ((-1i128) as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (8738 as i32), (3235823343 as u32));
                    {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"secure operations completed\n\0".as_ptr()) as *const u8));
                        } else {
                            (0 as i32);
                        }
                    }
                }
            }
        }
    } // label: no_ops
    return (0 as i32);
    0 as i32
}

// source line 824
unsafe extern "C" fn _sde_kms_release_shared_buffer(mut mem_addr: u64, mut splash_buffer_size: u32, mut ramdump_base: u32, mut ramdump_buffer_size: u32) -> i32 {
    let mut pfn_start: u64 = 0 as u64;
    let mut pfn_end: u64 = 0 as u64;
    let mut pfn_idx: u64 = 0 as u64;
    let mut ret: i32 = (0 as i32);
    if (((!((mem_addr) != 0))) || ((!((splash_buffer_size) != 0)))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid params\n\0".as_ptr()) as *const u8), ((b"_sde_kms_release_shared_buffer\0".as_ptr()) as *const u8), (833 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    if mi_dsi_display_ramdump_support() {
        if ((((((ramdump_base) as u64)) == (mem_addr))) && (((ramdump_buffer_size) <= (splash_buffer_size)))) {
            { let __old = mem_addr; let __nv = __old.wrapping_add(((ramdump_buffer_size) as u64)); mem_addr = __nv; __nv };
            { let __old = splash_buffer_size; let __nv = __old.wrapping_sub(ramdump_buffer_size); splash_buffer_size = __nv; __nv };
        }
    }
    pfn_start = ((mem_addr) >> (((12 as i32)) as u32));
    pfn_end = ((((mem_addr).wrapping_add(((splash_buffer_size) as u64)))) >> (((12 as i32)) as u32));
    {
        pfn_idx = pfn_start;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = pfn_idx; let __nv = (__old).wrapping_add(1); pfn_idx = __nv; __old }; }
            if !(((pfn_idx) < (pfn_end))) { break '__kf_loop_1; }
            free_reserved_page((((((18446744068340842496 as u64)) as *mut page)).wrapping_offset(((((memstart_addr) >> (((12 as i32)) as u32))) as isize).wrapping_neg())).wrapping_offset((pfn_idx) as isize));
        }
    }
    return ret;
}

// source line 877
unsafe extern "C" fn _sde_kms_one2one_mem_map_ipcc_reg(mut sde_kms: *mut sde_kms, mut buf_size: u32, mut buf_base: u64) -> i32 {
    let mut mmu: *mut msm_mmu = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_mmu);
    let mut ret: i32 = (0 as i32);
    if (((!(!((*((((&raw mut (*(sde_kms)).aspace)) as *mut *mut msm_gem_address_space)).wrapping_offset(((0 as i32)) as isize))).is_null()))) || ((!(!((*((*((((&raw mut (*(sde_kms)).aspace)) as *mut *mut msm_gem_address_space)).wrapping_offset(((0 as i32)) as isize)))).mmu).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]aspace not found for sde kms node\n\0".as_ptr()) as *const u8), ((b"_sde_kms_one2one_mem_map_ipcc_reg\0".as_ptr()) as *const u8), (885 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    mmu = (*((*((((&raw mut (*(sde_kms)).aspace)) as *mut *mut msm_gem_address_space)).wrapping_offset(((0 as i32)) as isize)))).mmu;
    if (!(!(mmu).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]mmu not found for aspace\n\0".as_ptr()) as *const u8), ((b"_sde_kms_one2one_mem_map_ipcc_reg\0".as_ptr()) as *const u8), (891 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((!(!((*(mmu)).funcs).is_null()))) || ((!(((*((*(mmu)).funcs)).one_to_one_map).is_some())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid input params for map\n\0".as_ptr()) as *const u8), ((b"_sde_kms_one2one_mem_map_ipcc_reg\0".as_ptr()) as *const u8), (896 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    ret = (((*((*(mmu)).funcs)).one_to_one_map).unwrap_unchecked())(mmu, ((buf_base) as u32), ((buf_base) as u32), buf_size, (3 as i32));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]one2one memory smmu map failed:%d\n\0".as_ptr()) as *const u8), ((b"_sde_kms_one2one_mem_map_ipcc_reg\0".as_ptr()) as *const u8), (903 as i32), ret) };
    }
    return ret;
}

// source line 908
unsafe extern "C" fn _sde_kms_splash_mem_get(mut sde_kms: *mut sde_kms, mut splash: *mut sde_splash_mem) -> i32 {
    let mut mmu: *mut msm_mmu = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_mmu);
    let mut ret: i32 = (0 as i32);
    if (!(!((*((((&raw mut (*(sde_kms)).aspace)) as *mut *mut msm_gem_address_space)).wrapping_offset(((0 as i32)) as isize))).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]aspace not found for sde kms node\n\0".as_ptr()) as *const u8), ((b"_sde_kms_splash_mem_get\0".as_ptr()) as *const u8), (915 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    mmu = (*((*((((&raw mut (*(sde_kms)).aspace)) as *mut *mut msm_gem_address_space)).wrapping_offset(((0 as i32)) as isize)))).mmu;
    if (!(!(mmu).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]mmu not found for aspace\n\0".as_ptr()) as *const u8), ((b"_sde_kms_splash_mem_get\0".as_ptr()) as *const u8), (921 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((!(!(splash).is_null()))) || ((!(!((*(mmu)).funcs).is_null()))))) || ((!(((*((*(mmu)).funcs)).one_to_one_map).is_some())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid input params for map\n\0".as_ptr()) as *const u8), ((b"_sde_kms_splash_mem_get\0".as_ptr()) as *const u8), (926 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(((*(splash)).ref_cnt) != 0)) {
        ret = (((*((*(mmu)).funcs)).one_to_one_map).unwrap_unchecked())(mmu, (((*(splash)).splash_buf_base) as u32), (((*(splash)).splash_buf_base) as u32), (*(splash)).splash_buf_size, (9 as i32));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]splash memory smmu map failed:%d\n\0".as_ptr()) as *const u8), ((b"_sde_kms_splash_mem_get\0".as_ptr()) as *const u8), (936 as i32), ret) };
        }
    }
    { let __lp = ((&raw mut (*(splash)).ref_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"one2one mapping done for base:%lx size:%u ref_cnt:%d\n\0".as_ptr()) as *const u8), (*(splash)).splash_buf_base, (*(splash)).splash_buf_size, (*(splash)).ref_cnt);
        } else {
            (0 as i32);
        }
    }
    return ret;
}

// source line 948
unsafe extern "C" fn _sde_kms_map_all_splash_regions(mut sde_kms: *mut sde_kms) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut ret: i32 = (0 as i32);
    let mut region: *mut sde_splash_mem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_splash_mem);
    if (!(!(sde_kms).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (((*(sde_kms)).splash_data).num_splash_displays))) { break '__kf_loop_1; }
            region = ((*((((&raw mut ((*(sde_kms)).splash_data).splash_display)) as *mut sde_splash_display)).wrapping_offset((i) as isize))).splash;
            ret = _sde_kms_splash_mem_get(sde_kms, region);
            if (ret) != 0 {
                return ret;
            }
            region = ((*((((&raw mut ((*(sde_kms)).splash_data).splash_display)) as *mut sde_splash_display)).wrapping_offset((i) as isize))).demura;
            if !(region).is_null() {
                ret = _sde_kms_splash_mem_get(sde_kms, region);
                if (ret) != 0 {
                    return ret;
                }
            }
        }
    }
    return ret;
}

// source line 975
unsafe extern "C" fn _sde_kms_splash_mem_put(mut sde_kms: *mut sde_kms, mut splash: *mut sde_splash_mem) -> i32 {
    let mut mmu: *mut msm_mmu = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_mmu);
    let mut rc: i32 = (0 as i32);
    if (((((((((!(!(sde_kms).is_null()))) || ((!(!((*((((&raw mut (*(sde_kms)).aspace)) as *mut *mut msm_gem_address_space)).wrapping_offset(((0 as i32)) as isize))).is_null()))))) || ((!(!((*((*((((&raw mut (*(sde_kms)).aspace)) as *mut *mut msm_gem_address_space)).wrapping_offset(((0 as i32)) as isize)))).mmu).is_null()))))) || ((!(!((*(sde_kms)).dev).is_null()))))) || ((!(!((*((*(sde_kms)).dev)).primary).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid params\n\0".as_ptr()) as *const u8), ((b"_sde_kms_splash_mem_put\0".as_ptr()) as *const u8), (983 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    mmu = (*((*((((&raw mut (*(sde_kms)).aspace)) as *mut *mut msm_gem_address_space)).wrapping_offset(((0 as i32)) as isize)))).mmu;
    if (((((((((!(!(splash).is_null()))) || ((!(((*(splash)).ref_cnt) != 0))))) || ((!(!(mmu).is_null()))))) || ((!(!((*(mmu)).funcs).is_null()))))) || ((!(((*((*(mmu)).funcs)).one_to_one_unmap).is_some())))) {
        return ((22 as i32)).wrapping_neg();
    }
    { let __lp = ((&raw mut (*(splash)).ref_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"splash base:%lx refcnt:%d\n\0".as_ptr()) as *const u8), (*(splash)).splash_buf_base, (*(splash)).ref_cnt);
        } else {
            (0 as i32);
        }
    }
    if (!(((*(splash)).ref_cnt) != 0)) {
        (((*((*(mmu)).funcs)).one_to_one_unmap).unwrap_unchecked())(mmu, (((*(splash)).splash_buf_base) as u32), (*(splash)).splash_buf_size);
        if (((*((*((*(sde_kms)).dev)).primary)).index) == ((0 as i32))) {
            rc = _sde_kms_release_shared_buffer((*(splash)).splash_buf_base, (*(splash)).splash_buf_size, (((*(splash)).ramdump_base) as u32), (*(splash)).ramdump_size);
            (*(splash)).splash_buf_base = (0 as u64);
            (*(splash)).splash_buf_size = (0 as u32);
        }
    }
    return rc;
}

// source line 1013
unsafe extern "C" fn _sde_kms_unmap_all_splash_regions(mut sde_kms: *mut sde_kms) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut ret: i32 = (0 as i32);
    let mut failure: i32 = (0 as i32);
    let mut region: *mut sde_splash_mem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_splash_mem);
    if (((!(!(sde_kms).is_null()))) || ((!((((*(sde_kms)).splash_data).num_splash_regions) != 0)))) {
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (((*(sde_kms)).splash_data).num_splash_displays))) { break '__kf_loop_1; }
            region = ((*((((&raw mut ((*(sde_kms)).splash_data).splash_display)) as *mut sde_splash_display)).wrapping_offset((i) as isize))).splash;
            ret = _sde_kms_splash_mem_put(sde_kms, region);
            if (ret) != 0 {
                failure = (1 as i32);
                { {
}
_printk(((b"\x013[drm:%s:%d] Error unmapping splash mem for display %d\n\0".as_ptr()) as *const u8), ((b"_sde_kms_unmap_all_splash_regions\0".as_ptr()) as *const u8), (1028 as i32), i) };
            }
            region = ((*((((&raw mut ((*(sde_kms)).splash_data).splash_display)) as *mut sde_splash_display)).wrapping_offset((i) as isize))).demura;
            if !(region).is_null() {
                ret = _sde_kms_splash_mem_put(sde_kms, region);
                if (ret) != 0 {
                    failure = (1 as i32);
                    { {
}
_printk(((b"\x013[drm:%s:%d] Error unmapping demura mem for display %d\n\0".as_ptr()) as *const u8), ((b"_sde_kms_unmap_all_splash_regions\0".as_ptr()) as *const u8), (1038 as i32), i) };
                }
            }
        }
    }
    if (failure) != 0 {
        ret = ((22 as i32)).wrapping_neg();
    }
    return ret;
}

// source line 1049
unsafe extern "C" fn _sde_kms_get_blank(mut crtc_state: *mut drm_crtc_state, mut conn_state: *mut drm_connector_state) -> i32 {
    let mut lp_mode: i32 = 0 as i32;
    let mut blank: i32 = 0 as i32;
    if (*(crtc_state)).active {
        lp_mode = (((if ((!(conn_state).is_null()) && (true)) { ((*((((&raw mut (*({ {
}
(((((((conn_state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) })).property_values)) as *mut msm_property_value)).wrapping_offset(((32 as i32)) as isize))).value } else { (0 as u64) })) as i32);
    } else {
        lp_mode = (5 as i32);
    }
    match ((lp_mode) as i128) {
        0 => '__kf_sw_1: {
            blank = (2 as i32);
            break '__kf_sw_1;
        },
        1 | 2 => '__kf_sw_1: {
            blank = (3 as i32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            blank = (1 as i32);
            break '__kf_sw_1;
        },
    }
    return blank;
}

// source line 1077
unsafe extern "C" fn _sde_kms_drm_check_dpms(mut old_state: *mut drm_atomic_commit, mut is_pre_commit: bool) {
    let mut notification: panel_event_notification = core::mem::zeroed::<panel_event_notification>();
    let mut connector: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut old_conn_state: *mut drm_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector_state);
    let mut old_crtc_state: *mut drm_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc_state);
    let mut crtc: *mut drm_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut i: i32 = 0 as i32;
    let mut old_mode: i32 = 0 as i32;
    let mut new_mode: i32 = 0 as i32;
    let mut old_fps: i32 = 0 as i32;
    let mut new_fps: i32 = 0 as i32;
    let mut panel_type: u32 = 0 as u32;
    let mut notif_type: i32 = 0 as i32;
    let mut old_mode_info: mi_mode_info = { let mut __init: mi_mode_info = core::mem::zeroed();
__init.ddic_mode = (0 as u32);
__init };
    let mut new_mode_info: mi_mode_info = { let mut __init: mi_mode_info = core::mem::zeroed();
__init.ddic_mode = (0 as u32);
__init };
    let mut start_ktime: i64 = 0 as i64;
    let mut elapsed_us: i64 = 0 as i64;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(old_state)).num_connector))) { break '__kf_loop_1; }
            if (!(((!(((*((*(old_state)).connectors).wrapping_offset((i) as isize))).ptr).is_null()) && (({ { { { { let __v: *mut drm_connector = ((*((*(old_state)).connectors).wrapping_offset((i) as isize))).ptr; connector = __v; __v }; connector }; { let __v: *mut drm_connector_state = ((*((*(old_state)).connectors).wrapping_offset((i) as isize))).old_state; old_conn_state = __v; __v } }; old_conn_state }; (1 as i32) }) != 0)))) {
            } else {
                crtc = (if !((*((*(connector)).state)).crtc).is_null() { (*((*(connector)).state)).crtc } else { (*(old_conn_state)).crtc });
                if (!(!(crtc).is_null())) {
                    continue '__kf_loop_1;
                }
                new_fps = drm_mode_vrefresh((((((&raw mut (*((*(crtc)).state)).mode)) as *mut drm_display_mode)) as *const drm_display_mode));
                new_mode = _sde_kms_get_blank((*(crtc)).state, (*(connector)).state);
                mi_sde_connector_state_get_mi_mode_info((*(connector)).state, (((&raw mut (new_mode_info))) as *mut mi_mode_info));
                if !((*(old_conn_state)).crtc).is_null() {
                    old_crtc_state = drm_atomic_get_old_crtc_state(((old_state) as *const drm_atomic_commit), (*(old_conn_state)).crtc);
                    old_fps = drm_mode_vrefresh((((((&raw mut (*(old_crtc_state)).mode)) as *mut drm_display_mode)) as *const drm_display_mode));
                    old_mode = _sde_kms_get_blank(old_crtc_state, old_conn_state);
                    mi_sde_connector_state_get_mi_mode_info(old_conn_state, (((&raw mut (old_mode_info))) as *mut mi_mode_info));
                } else {
                    old_fps = (0 as i32);
                    old_mode = (1 as i32);
                }
                if ((((old_mode) != (new_mode))) || (((((old_fps) != (new_fps))) && (((old_fps) != ((0 as i32))))))) {
                    c_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
                    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_kms_drm_check_dpms\0".as_ptr()) as *const u8), (1133 as i32), ((-1i128) as i32), old_mode, new_mode, old_fps, new_fps, (*(c_conn)).panel, (((*((*(crtc)).state)).active) as i32), (*(old_conn_state)).crtc, (3235823343 as u32));
                    (0 as i32);
                    sde_enc = { {
}
((((((((*(connector)).encoder) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
                    if ((!(sde_enc).is_null()) && ((((((*(sde_enc)).disp_info).event_notification_disabled) as i32)) != 0)) {
                        continue '__kf_loop_1;
                    }
                    if ((((old_mode) == (new_mode))) && (((old_fps) != (new_fps)))) {
                        notif_type = (4 as i32);
                    } else {
                        notif_type = new_mode;
                    }
                    if (!(!((*(c_conn)).panel).is_null())) {
                        continue '__kf_loop_1;
                    }
                    panel_type = (((if (((sde_encoder_is_primary_display((*(connector)).encoder)) as i32)) != 0 { (1 as i32) } else { (2 as i32) })) as u32);
                    (notification).notif_type = ((notif_type) as u32);
                    (notification).panel = (*(c_conn)).panel;
                    ((notification).notif_data).old_fps = ((old_fps) as u32);
                    ((notification).notif_data).new_fps = ((new_fps) as u32);
                    ((notification).notif_data).early_trigger = is_pre_commit;
                    start_ktime = ktime_get();
                    trace_tracing_mark_write((((66 as i32)) as u8), ((get_current()) as *const task_struct), ((b"panel_event_notification_trigger\0".as_ptr()) as *const u8), (0 as i32));
                    panel_event_notification_trigger(panel_type, (((&raw mut (notification))) as *mut panel_event_notification));
                    trace_tracing_mark_write((((69 as i32)) as u8), ((get_current()) as *const task_struct), ((b"panel_event_notification_trigger\0".as_ptr()) as *const u8), (0 as i32));
                    elapsed_us = ktime_us_delta(ktime_get(), start_ktime);
                    if (((((is_pre_commit) as i32)) != 0) || (((elapsed_us) > ((((1000 as i32)) as i64))))) {
                        if (((((old_mode_info).ddic_mode) == ((0 as u32)))) && ((((new_mode_info).ddic_mode) == ((0 as u32))))) {
                            (0 as i32);
                        } else {
                            (0 as i32);
                        }
                    }
                }
            }
        }
    }
}

// source line 1204
unsafe extern "C" fn sde_kms_vm_get_vm_crtc(mut state: *mut drm_atomic_commit) -> *mut drm_crtc {
    let mut i: i32 = 0 as i32;
    let mut vm_req: u32 = (0 as u32);
    let mut crtc: *mut drm_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    let mut vm_crtc: *mut drm_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    let mut new_cstate: *mut drm_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc_state);
    let mut old_cstate: *mut drm_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc_state);
    let mut vm_cstate: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((*((*(state)).dev)).mode_config).num_crtc))) { break '__kf_loop_1; }
            if (!(((!(((*((*(state)).crtcs).wrapping_offset((i) as isize))).ptr).is_null()) && (({ { { { { { { let __v: *mut drm_crtc = ((*((*(state)).crtcs).wrapping_offset((i) as isize))).ptr; crtc = __v; __v }; crtc }; { let __v: *mut drm_crtc_state = ((*((*(state)).crtcs).wrapping_offset((i) as isize))).old_state; old_cstate = __v; __v } }; old_cstate }; { let __v: *mut drm_crtc_state = ((*((*(state)).crtcs).wrapping_offset((i) as isize))).new_state; new_cstate = __v; __v } }; new_cstate }; (1 as i32) }) != 0)))) {
            } else {
                if (((!((*(new_cstate)).active))) && ((!((*(old_cstate)).active)))) {
                    continue '__kf_loop_1;
                }
                vm_cstate = { {
}
(((((((new_cstate) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
                vm_req = (((if ((!(vm_cstate).is_null()) && (true)) { ((*((((&raw mut (*(vm_cstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((24 as i32)) as isize))).value } else { (0 as u64) })) as u32);
                if ((vm_req) != ((0 as u32))) {
                    {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"valid vm request:%d found on crtc-%d\n\0".as_ptr()) as *const u8), vm_req, ((*(crtc)).base).id);
                        } else {
                            (0 as i32);
                        }
                    }
                    vm_crtc = crtc;
                    break '__kf_loop_1;
                }
            }
        }
    }
    return vm_crtc;
}

// source line 1231
unsafe extern "C" fn _sde_kms_update_pm_qos_irq_request(mut sde_kms: *mut sde_kms, mut mask: *const cpumask) {
    let mut cpu_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut cpu: i32 = (0 as i32);
    let mut cpu_irq_latency: u32 = ((*((*(sde_kms)).catalog)).perf).cpu_irq_latency;
    (*(sde_kms)).irq_cpu_mask = (*(mask));
    if cpumask_empty((((((&raw mut (*(sde_kms)).irq_cpu_mask)) as *mut cpumask)) as *const cpumask)) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"%s: irq_cpu_mask is empty\n\0".as_ptr()) as *const u8), ((b"_sde_kms_update_pm_qos_irq_request\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        return;
    }
    {
        cpu = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cpu; let __nv = (__old).wrapping_add(1); cpu = __nv; __old }; }
            if !({ { let __v: i32 = ((find_next_bit((((((&raw mut (*((((&raw mut (*(sde_kms)).irq_cpu_mask)) as *mut cpumask))).bits)) as *mut u64)) as *const u64), (((((32 as i32)) as u32)) as u64), ((cpu) as u64))) as i32); cpu = __v; __v }; ((((cpu) as u32)) < ((((32 as i32)) as u32))) }) { break '__kf_loop_1; }
            cpu_dev = get_cpu_device(((cpu) as u32));
            if (!(!(cpu_dev).is_null())) {
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"%s: failed to get cpu%d device\n\0".as_ptr()) as *const u8), ((b"_sde_kms_update_pm_qos_irq_request\0".as_ptr()) as *const u8), cpu);
                    } else {
                        (0 as i32);
                    }
                }
                continue '__kf_loop_1;
            }
            if (dev_pm_qos_request_active((((((((&raw mut (*(sde_kms)).pm_qos_irq_req)) as *mut dev_pm_qos_request)).wrapping_offset((cpu) as isize))) as *mut dev_pm_qos_request))) != 0 {
                dev_pm_qos_update_request((((((((&raw mut (*(sde_kms)).pm_qos_irq_req)) as *mut dev_pm_qos_request)).wrapping_offset((cpu) as isize))) as *mut dev_pm_qos_request), ((cpu_irq_latency) as i32));
            } else {
                dev_pm_qos_add_request(cpu_dev, (((((((&raw mut (*(sde_kms)).pm_qos_irq_req)) as *mut dev_pm_qos_request)).wrapping_offset((cpu) as isize))) as *mut dev_pm_qos_request), (((1 as i32)) as u32), ((cpu_irq_latency) as i32));
            }
        }
    }
}

// source line 1263
unsafe extern "C" fn _sde_kms_remove_pm_qos_irq_request(mut sde_kms: *mut sde_kms, mut mask: *const cpumask) {
    let mut cpu_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut cpu: i32 = (0 as i32);
    if cpumask_empty(mask) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"%s: irq_cpu_mask is empty\n\0".as_ptr()) as *const u8), ((b"_sde_kms_remove_pm_qos_irq_request\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        return;
    }
    {
        cpu = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cpu; let __nv = (__old).wrapping_add(1); cpu = __nv; __old }; }
            if !({ { let __v: i32 = ((find_next_bit((((&raw const (*(mask)).bits)) as *const u64), (((((32 as i32)) as u32)) as u64), ((cpu) as u64))) as i32); cpu = __v; __v }; ((((cpu) as u32)) < ((((32 as i32)) as u32))) }) { break '__kf_loop_1; }
            cpu_dev = get_cpu_device(((cpu) as u32));
            if (!(!(cpu_dev).is_null())) {
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"%s: failed to get cpu%d device\n\0".as_ptr()) as *const u8), ((b"_sde_kms_remove_pm_qos_irq_request\0".as_ptr()) as *const u8), cpu);
                    } else {
                        (0 as i32);
                    }
                }
                continue '__kf_loop_1;
            }
            if (dev_pm_qos_request_active((((((((&raw mut (*(sde_kms)).pm_qos_irq_req)) as *mut dev_pm_qos_request)).wrapping_offset((cpu) as isize))) as *mut dev_pm_qos_request))) != 0 {
                dev_pm_qos_remove_request((((((((&raw mut (*(sde_kms)).pm_qos_irq_req)) as *mut dev_pm_qos_request)).wrapping_offset((cpu) as isize))) as *mut dev_pm_qos_request));
            }
        }
    }
}

// source line 1287
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_kms_vm_primary_prepare_commit(mut sde_kms: *mut sde_kms, mut state: *mut drm_atomic_commit) -> i32 {
    let mut ddev: *mut drm_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_device);
    let mut crtc: *mut drm_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    let mut new_cstate: *mut drm_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc_state);
    let mut encoder: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    let mut connector: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut vm_ops: *mut sde_vm_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_vm_ops);
    let mut cstate: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    let mut iter: drm_connector_list_iter = core::mem::zeroed::<drm_connector_list_iter>();
    let mut vm_req: u32 = 0 as u32;
    let mut rc: i32 = (0 as i32);
    ddev = (*(sde_kms)).dev;
    vm_ops = sde_vm_get_ops(sde_kms);
    if (!(!(vm_ops).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    crtc = sde_kms_vm_get_vm_crtc(state);
    if (!(!(crtc).is_null())) {
        return (0 as i32);
    }
    new_cstate = drm_atomic_get_new_crtc_state(((state) as *const drm_atomic_commit), crtc);
    cstate = { {
}
(((((((new_cstate) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    vm_req = (((if ((!(cstate).is_null()) && (true)) { ((*((((&raw mut (*(cstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((24 as i32)) as isize))).value } else { (0 as u64) })) as u32);
    if ((vm_req) != ((0 as u32))) {
        {
            encoder = { {
}
((((((((*((((&raw mut ((*((*(crtc)).dev)).mode_config).encoder_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut drm_encoder = { {
}
(((((((((*(encoder)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) }; encoder = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(encoder)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*(crtc)).dev)).mode_config).encoder_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                if (!(((((*((*(crtc)).state)).encoder_mask) & (drm_encoder_mask(((encoder) as *const drm_encoder))))) != 0)) {
                } else {
                    if sde_encoder_in_clone_mode(encoder) {
                        continue '__kf_loop_1;
                    }
                    sde_encoder_vhm_trusted_vm_prepare(encoder, vm_req);
                }
            }
        }
    }
    if ((vm_req) != ((((2 as i32)) as u32))) {
        return (0 as i32);
    }
    sde_irq_update((((&raw mut (*(sde_kms)).base)) as *mut msm_kms), ((1 as i32)) != 0);
    if ((!((*(sde_kms)).hw_intr).is_null()) && ((((*((*(sde_kms)).hw_intr)).ops).clear_all_irqs).is_some())) {
        ((((*((*(sde_kms)).hw_intr)).ops).clear_all_irqs).unwrap_unchecked())((*(sde_kms)).hw_intr);
    }
    let mut __kforge_lcl_0: cpumask = core::mem::zeroed::<cpumask>();
    _sde_kms_remove_pm_qos_irq_request(sde_kms, (({ __kforge_lcl_0 = { let mut __init: cpumask = core::mem::zeroed();
__init.bits[0] = (4294967295 as u64);
__init };
(((&raw mut (__kforge_lcl_0))) as *mut cpumask) }) as *const cpumask));
    {
        encoder = { {
}
((((((((*((((&raw mut ((*((*(crtc)).dev)).mode_config).encoder_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut drm_encoder = { {
}
(((((((((*(encoder)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) }; encoder = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(encoder)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*(crtc)).dev)).mode_config).encoder_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
            if (!(((((*((*(crtc)).state)).encoder_mask) & (drm_encoder_mask(((encoder) as *const drm_encoder))))) != 0)) {
            } else {
                if sde_encoder_in_clone_mode(encoder) {
                    continue '__kf_loop_2;
                }
                sde_encoder_irq_control(encoder, ((1 as i32)) != 0);
            }
        }
    }
    drm_connector_list_iter_begin(ddev, (((&raw mut (iter))) as *mut drm_connector_list_iter));
    '__kf_loop_3: while !({ let __v: *mut drm_connector = drm_connector_list_iter_next((((&raw mut (iter))) as *mut drm_connector_list_iter)); connector = __v; __v }).is_null() {
        if (((drm_connector_mask(((connector) as *const drm_connector))) & ((*((*(crtc)).state)).connector_mask))) != 0 {
            sde_connector_schedule_status_work(connector, ((1 as i32)) != 0);
        }
    }
    drm_connector_list_iter_end((((&raw mut (iter))) as *mut drm_connector_list_iter));
    drm_crtc_vblank_on(crtc);
    sde_dbg_set_hw_ownership_status(((1 as i32)) != 0);
    if ((*(vm_ops)).vm_client_post_acquire).is_some() {
        rc = (((*(vm_ops)).vm_client_post_acquire).unwrap_unchecked())(sde_kms);
    }
    return rc;
}

// source line 1364
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_kms_vm_set_sid(mut sde_kms: *mut sde_kms, mut vm: u32) {
    let mut plane: *mut drm_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_plane);
    let mut ddev: *mut drm_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_device);
    let mut sde_cfg: *mut sde_mdss_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_mdss_cfg);
    ddev = (*(sde_kms)).dev;
    sde_cfg = (*(sde_kms)).catalog;
    {
        plane = { {
}
((((((((*((((&raw mut ((*(ddev)).mode_config).plane_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_plane) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut drm_plane = { {
}
(((((((((*(plane)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_plane) }; plane = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(plane)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*(ddev)).mode_config).plane_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            sde_plane_set_sid(plane, vm);
        }
    }
    if ((!((*(sde_kms)).hw_sid).is_null()) && ((((*((*(sde_kms)).hw_sid)).ops).set_vm_sid).is_some())) {
        ((((*((*(sde_kms)).hw_sid)).ops).set_vm_sid).unwrap_unchecked())((*(sde_kms)).hw_sid, vm, (*(sde_kms)).catalog);
    }
}

// source line 1380
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_kms_vm_trusted_prepare_commit(mut sde_kms: *mut sde_kms, mut state: *mut drm_atomic_commit) -> i32 {
    let mut crtc: *mut drm_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    let mut new_cstate: *mut drm_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc_state);
    let mut cstate: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    let mut vm_req: u32 = 0 as u32;
    crtc = sde_kms_vm_get_vm_crtc(state);
    if (!(!(crtc).is_null())) {
        return (0 as i32);
    }
    new_cstate = drm_atomic_get_new_crtc_state(((state) as *const drm_atomic_commit), crtc);
    cstate = { {
}
(((((((new_cstate) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    vm_req = (((if ((!(cstate).is_null()) && (true)) { ((*((((&raw mut (*(cstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((24 as i32)) as isize))).value } else { (0 as u64) })) as u32);
    if ((vm_req) != ((((2 as i32)) as u32))) {
        return (0 as i32);
    }
    if ((!((*(sde_kms)).hw_intr).is_null()) && ((((*((*(sde_kms)).hw_intr)).ops).clear_all_irqs).is_some())) {
        ((((*((*(sde_kms)).hw_intr)).ops).clear_all_irqs).unwrap_unchecked())((*(sde_kms)).hw_intr);
    }
    sde_kms_vm_set_sid(sde_kms, (((1 as i32)) as u32));
    sde_dbg_set_hw_ownership_status(((1 as i32)) != 0);
    return (0 as i32);
}

// source line 1410
unsafe extern "C" fn sde_kms_prepare_commit(mut kms: *mut msm_kms, mut state: *mut drm_atomic_commit) {
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut dev: *mut drm_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_device);
    let mut encoder: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    let mut crtc: *mut drm_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    let mut cstate: *mut drm_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc_state);
    let mut vm_ops: *mut sde_vm_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_vm_ops);
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut power_on_commit: bool = false;
    '__lbl_end: {
        '__lbl_end_vm: {
            power_on_commit = ((1 as i32)) != 0;
            if (!(!(kms).is_null())) {
                return;
            }
            sde_kms = { {
}
(((((((kms) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_kms) };
            dev = (*(sde_kms)).dev;
            if (((!(!(dev).is_null()))) || ((!(!((*(dev)).dev_private).is_null())))) {
                return;
            }
            r#priv = (((*(dev)).dev_private) as *mut msm_drm_private);
            trace_tracing_mark_write((((66 as i32)) as u8), ((get_current()) as *const task_struct), ((b"prepare_commit\0".as_ptr()) as *const u8), (0 as i32));
            rc = pm_runtime_resume_and_get((*((*(sde_kms)).dev)).dev);
            if ((rc) < ((0 as i32))) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to enable power resources %d\n\0".as_ptr()) as *const u8), ((b"sde_kms_prepare_commit\0".as_ptr()) as *const u8), (1435 as i32), rc) };
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_kms_prepare_commit\0".as_ptr()) as *const u8), (1436 as i32), ((-1i128) as i32), rc, (60333 as i32), (3235823343 as u32));
                break '__lbl_end;
            }
            if (*(sde_kms)).first_kickoff {
                {
                    i = (0 as i32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < (((*((*(state)).dev)).mode_config).num_crtc))) { break '__kf_loop_1; }
                        if (!(((!(((*((*(state)).crtcs).wrapping_offset((i) as isize))).ptr).is_null()) && (({ { { { { let __v: *mut drm_crtc = ((*((*(state)).crtcs).wrapping_offset((i) as isize))).ptr; crtc = __v; __v }; crtc }; { let __v: *mut drm_crtc_state = ((*((*(state)).crtcs).wrapping_offset((i) as isize))).new_state; cstate = __v; __v } }; cstate }; (1 as i32) }) != 0)))) {
                        } else {
                            if (((!((*((*(crtc)).state)).active))) || ((!(drm_crtc_state::__bf_get_active_changed((((*(crtc)).state) as *const drm_crtc_state)))))) {
                                power_on_commit = ((0 as i32)) != 0;
                            }
                        }
                    }
                }
                sde_power_scale_reg_bus((((&raw mut (*(r#priv)).phandle)) as *mut sde_power_handle), (((if (((power_on_commit) as i32)) != 0 { (1 as i32) } else { (3 as i32) })) as u32), ((0 as i32)) != 0);
                (*(sde_kms)).first_kickoff = ((0 as i32)) != 0;
            }
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (((*((*(state)).dev)).mode_config).num_crtc))) { break '__kf_loop_2; }
                    if (!(((!(((*((*(state)).crtcs).wrapping_offset((i) as isize))).ptr).is_null()) && (({ { { { { let __v: *mut drm_crtc = ((*((*(state)).crtcs).wrapping_offset((i) as isize))).ptr; crtc = __v; __v }; crtc }; { let __v: *mut drm_crtc_state = ((*((*(state)).crtcs).wrapping_offset((i) as isize))).new_state; cstate = __v; __v } }; cstate }; (1 as i32) }) != 0)))) {
                    } else {
                        {
                            encoder = { {
}
((((((((*((((&raw mut ((*(dev)).mode_config).encoder_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) };
                            let mut __kf_first_3: bool = true;
                            '__kf_loop_3: loop {
                                if __kf_first_3 { __kf_first_3 = false; } else { { let __v: *mut drm_encoder = { {
}
(((((((((*(encoder)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) }; encoder = __v; __v }; }
                                if !((!((list_is_head((((((&raw mut (*(encoder)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*(dev)).mode_config).encoder_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_3; }
                                if (!(((((*(cstate)).encoder_mask) & (drm_encoder_mask(((encoder) as *const drm_encoder))))) != 0)) {
                                } else {
                                    if ((sde_encoder_prepare_commit(encoder)) == (((110 as i32)).wrapping_neg())) {
                                        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]crtc:%d, initiating hw reset\n\0".as_ptr()) as *const u8), ((b"sde_kms_prepare_commit\0".as_ptr()) as *const u8), (1455 as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
                                        sde_encoder_needs_hw_reset(encoder);
                                        sde_crtc_set_needs_hw_reset(crtc);
                                    }
                                }
                            }
                        }
                    }
                }
            }
            sde_kms_prepare_secure_transition(kms, state);
            vm_ops = sde_vm_get_ops(sde_kms);
            if (!(!(vm_ops).is_null())) {
                break '__lbl_end_vm;
            }
            if ((*(vm_ops)).vm_prepare_commit).is_some() {
                (((*(vm_ops)).vm_prepare_commit).unwrap_unchecked())(sde_kms, state);
            }
        } // label: end_vm
        _sde_kms_drm_check_dpms(state, ((1 as i32)) != 0);
    } // label: end
    trace_tracing_mark_write((((69 as i32)) as u8), ((get_current()) as *const task_struct), ((b"prepare_commit\0".as_ptr()) as *const u8), (0 as i32));
}

// source line 1482
unsafe extern "C" fn sde_kms_commit(mut kms: *mut msm_kms, mut old_state: *mut drm_atomic_commit) {
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut crtc: *mut drm_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    let mut old_crtc_state: *mut drm_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc_state);
    let mut i: i32 = 0 as i32;
    if (((!(!(kms).is_null()))) || ((!(!(old_state).is_null())))) {
        return;
    }
    sde_kms = { {
}
(((((((kms) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_kms) };
    if (!(sde_kms_power_resource_is_enabled((*(sde_kms)).dev))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]power resource is not enabled\n\0".as_ptr()) as *const u8), ((b"sde_kms_commit\0".as_ptr()) as *const u8), (1495 as i32)) };
        return;
    }
    trace_tracing_mark_write((((66 as i32)) as u8), ((get_current()) as *const task_struct), ((b"sde_kms_commit\0".as_ptr()) as *const u8), (0 as i32));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((*((*(old_state)).dev)).mode_config).num_crtc))) { break '__kf_loop_1; }
            if (!(((!(((*((*(old_state)).crtcs).wrapping_offset((i) as isize))).ptr).is_null()) && (({ { { { { let __v: *mut drm_crtc = ((*((*(old_state)).crtcs).wrapping_offset((i) as isize))).ptr; crtc = __v; __v }; crtc }; { let __v: *mut drm_crtc_state = ((*((*(old_state)).crtcs).wrapping_offset((i) as isize))).old_state; old_crtc_state = __v; __v } }; old_crtc_state }; (1 as i32) }) != 0)))) {
            } else {
                if (*((*(crtc)).state)).active {
                    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_kms_commit\0".as_ptr()) as *const u8), (1502 as i32), ((-1i128) as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), old_state, (3235823343 as u32));
                    sde_crtc_commit_kickoff(crtc, old_crtc_state);
                }
            }
        }
    }
    trace_tracing_mark_write((((69 as i32)) as u8), ((get_current()) as *const task_struct), ((b"sde_kms_commit\0".as_ptr()) as *const u8), (0 as i32));
}

// source line 1510
unsafe extern "C" fn _sde_kms_free_splash_display_data(mut sde_kms: *mut sde_kms, mut splash_display: *mut sde_splash_display) {
    if (((((!(!(sde_kms).is_null()))) || ((!(!(splash_display).is_null()))))) || ((!((((*(sde_kms)).splash_data).num_splash_displays) != 0)))) {
        return;
    }
    if (((*(sde_kms)).splash_data).num_splash_regions) != 0 {
        _sde_kms_splash_mem_put(sde_kms, (*(splash_display)).splash);
        if !((*(splash_display)).demura).is_null() {
            _sde_kms_splash_mem_put(sde_kms, (*(splash_display)).demura);
        }
    }
    { let __lp = ((&raw mut ((*(sde_kms)).splash_data).num_splash_displays)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"cont_splash handoff done, remaining:%d\n\0".as_ptr()) as *const u8), ((*(sde_kms)).splash_data).num_splash_displays);
        } else {
            (0 as i32);
        }
    }
    memset(((splash_display) as *mut core::ffi::c_void), (0 as i32), (80u64));
}

// source line 1529
unsafe extern "C" fn _sde_kms_release_splash_resource(mut sde_kms: *mut sde_kms, mut crtc: *mut drm_crtc) {
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut splash_display: *mut sde_splash_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_splash_display);
    let mut i: i32 = 0 as i32;
    if (((!(!(sde_kms).is_null()))) || ((!(!(crtc).is_null())))) {
        return;
    }
    r#priv = (((*((*(sde_kms)).dev)).dev_private) as *mut msm_drm_private);
    if (((!((*((*(crtc)).state)).active))) || ((!((((*(sde_kms)).splash_data).num_splash_displays) != 0)))) {
        return;
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_kms_release_splash_resource\0".as_ptr()) as *const u8), (1545 as i32), ((-1i128) as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*((*(crtc)).state)).active) as i32), ((*(sde_kms)).splash_data).num_splash_displays, (3235823343 as u32));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            splash_display = (((((((&raw mut ((*(sde_kms)).splash_data).splash_display)) as *mut sde_splash_display)).wrapping_offset((i) as isize))) as *mut sde_splash_display);
            if ((!((*(splash_display)).encoder).is_null()) && (((crtc) == ((*((*(splash_display)).encoder)).crtc)))) {
                break '__kf_loop_1;
            }
        }
    }
    if ((i) >= ((2 as i32))) {
        return;
    }
    if (*(splash_display)).cont_splash_enabled {
        sde_encoder_update_caps_for_cont_splash((*(splash_display)).encoder, splash_display, ((0 as i32)) != 0);
        _sde_kms_free_splash_display_data(sde_kms, splash_display);
    }
    if (!((((*(sde_kms)).splash_data).num_splash_displays) != 0)) {
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((4 as i32)))) { break '__kf_loop_2; }
                sde_power_data_bus_set_quota((((&raw mut (*(r#priv)).phandle)) as *mut sde_power_handle), ((i) as u32), (0 as u64), (if ((*((((&raw mut ((*(r#priv)).phandle).ib_quota)) as *mut u64)).wrapping_offset((i) as isize))) != 0 { (*((((&raw mut ((*(r#priv)).phandle).ib_quota)) as *mut u64)).wrapping_offset((i) as isize)) } else { (((400000000 as i32)) as u64) }));
            }
        }
        sde_cesta_splash_release((((*((*((*(sde_kms)).dev)).primary)).index) as u32));
        pm_runtime_put_sync((*((*(sde_kms)).dev)).dev);
    }
}

// source line 1576
unsafe extern "C" fn sde_kms_cancel_delayed_work(mut crtc: *mut drm_crtc) {
    let mut connector: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut iter: drm_connector_list_iter = core::mem::zeroed::<drm_connector_list_iter>();
    let mut encoder: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    sde_crtc_cancel_delayed_work(crtc);
    drm_connector_list_iter_begin((*(crtc)).dev, (((&raw mut (iter))) as *mut drm_connector_list_iter));
    '__kf_loop_1: while !({ let __v: *mut drm_connector = drm_connector_list_iter_next((((&raw mut (iter))) as *mut drm_connector_list_iter)); connector = __v; __v }).is_null() {
        if (((drm_connector_mask(((connector) as *const drm_connector))) & ((*((*(crtc)).state)).connector_mask))) != 0 {
            sde_connector_schedule_status_work(connector, ((0 as i32)) != 0);
        }
    }
    drm_connector_list_iter_end((((&raw mut (iter))) as *mut drm_connector_list_iter));
    {
        encoder = { {
}
((((((((*((((&raw mut ((*((*(crtc)).dev)).mode_config).encoder_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut drm_encoder = { {
}
(((((((((*(encoder)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) }; encoder = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(encoder)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*(crtc)).dev)).mode_config).encoder_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
            if (!(((((*((*(crtc)).state)).encoder_mask) & (drm_encoder_mask(((encoder) as *const drm_encoder))))) != 0)) {
            } else {
                if sde_encoder_in_clone_mode(encoder) {
                    continue '__kf_loop_2;
                }
                sde_encoder_cancel_delayed_work(encoder);
            }
        }
    }
}

// source line 1601
unsafe extern "C" fn sde_kms_vm_force_disable_idle_pc(mut sde_kms: *mut sde_kms, mut vm_req: u32) {
    let mut dev: *mut drm_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_device);
    let mut enc: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    let mut enable: bool = false;
    if (((!(!(sde_kms).is_null()))) || (((vm_req) == ((0 as u32))))) {
        return;
    }
    dev = (*(sde_kms)).dev;
    enable = ((if ((vm_req) == ((((1 as i32)) as u32))) { (0 as i32) } else { (1 as i32) })) != 0;
    {
        enc = { {
}
((((((((*((((&raw mut ((*(dev)).mode_config).encoder_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut drm_encoder = { {
}
(((((((((*(enc)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) }; enc = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(enc)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*(dev)).mode_config).encoder_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (!(sde_encoder_is_dsi_display(enc))) {
                continue '__kf_loop_1;
            }
            sde_encoder_control_idle_pc(enc, enable);
        }
    }
}

// source line 1621
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_kms_vm_pre_release(mut sde_kms: *mut sde_kms, mut state: *mut drm_atomic_commit, mut is_primary: bool) -> i32 {
    let mut crtc: *mut drm_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    let mut encoder: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut rc: i32 = (0 as i32);
    crtc = sde_kms_vm_get_vm_crtc(state);
    if (!(!(crtc).is_null())) {
        return (0 as i32);
    }
    r#priv = (((*((*(sde_kms)).dev)).dev_private) as *mut msm_drm_private);
    sde_kms_wait_for_frame_transfer_complete((((&raw mut (*(sde_kms)).base)) as *mut msm_kms), crtc);
    sde_dbg_set_hw_ownership_status(((0 as i32)) != 0);
    sde_kms_cancel_delayed_work(crtc);
    kthread_flush_worker((((&raw mut ((*((((&raw mut (*(r#priv)).event_thread)) as *mut msm_drm_thread)).wrapping_offset(((*(crtc)).index) as isize))).worker)) as *mut kthread_worker));
    kthread_flush_worker((((&raw mut (*(r#priv)).pp_event_worker)) as *mut kthread_worker));
    {
        encoder = { {
}
((((((((*((((&raw mut ((*((*(crtc)).dev)).mode_config).encoder_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut drm_encoder = { {
}
(((((((((*(encoder)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) }; encoder = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(encoder)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*(crtc)).dev)).mode_config).encoder_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (!(((((*((*(crtc)).state)).encoder_mask) & (drm_encoder_mask(((encoder) as *const drm_encoder))))) != 0)) {
            } else {
                if sde_encoder_in_clone_mode(encoder) {
                    continue '__kf_loop_1;
                }
                sde_encoder_irq_control(encoder, ((0 as i32)) != 0);
            }
        }
    }
    if is_primary {
        let mut __kforge_lcl_0: cpumask = core::mem::zeroed::<cpumask>();
        _sde_kms_update_pm_qos_irq_request(sde_kms, (({ __kforge_lcl_0 = { let mut __init: cpumask = core::mem::zeroed();
__init.bits[0] = (4294967295 as u64);
__init };
(((&raw mut (__kforge_lcl_0))) as *mut cpumask) }) as *const cpumask));
        drm_crtc_vblank_off(crtc);
        sde_crtc_reset_sw_state(crtc);
    }
    return rc;
}

// source line 1667
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_kms_vm_trusted_post_commit(mut sde_kms: *mut sde_kms, mut state: *mut drm_atomic_commit) -> i32 {
    let mut vm_ops: *mut sde_vm_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_vm_ops);
    let mut crtc: *mut drm_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    let mut cstate: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    let mut new_cstate: *mut drm_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc_state);
    let mut vm_req: u32 = 0 as u32;
    let mut rc: i32 = (0 as i32);
    if (((!(!(sde_kms).is_null()))) || ((!(sde_vm_is_enabled(sde_kms))))) {
        return ((22 as i32)).wrapping_neg();
    }
    vm_ops = sde_vm_get_ops(sde_kms);
    crtc = sde_kms_vm_get_vm_crtc(state);
    if (!(!(crtc).is_null())) {
        return (0 as i32);
    }
    new_cstate = drm_atomic_get_new_crtc_state(((state) as *const drm_atomic_commit), crtc);
    cstate = { {
}
(((((((new_cstate) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    vm_req = (((if ((!(cstate).is_null()) && (true)) { ((*((((&raw mut (*(cstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((24 as i32)) as isize))).value } else { (0 as u64) })) as u32);
    if ((vm_req) != ((((1 as i32)) as u32))) {
        return (0 as i32);
    }
    sde_kms_vm_pre_release(sde_kms, state, ((0 as i32)) != 0);
    sde_kms_vm_set_sid(sde_kms, (0 as u32));
    sde_vm_lock(sde_kms);
    if ((*(vm_ops)).vm_release).is_some() {
        rc = (((*(vm_ops)).vm_release).unwrap_unchecked())(sde_kms);
    }
    sde_vm_unlock(sde_kms);
    return rc;
}

// source line 1705
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_kms_vm_primary_post_commit(mut sde_kms: *mut sde_kms, mut state: *mut drm_atomic_commit) -> i32 {
    let mut vm_ops: *mut sde_vm_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_vm_ops);
    let mut cstate: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    let mut crtc: *mut drm_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    let mut new_cstate: *mut drm_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc_state);
    let mut vm_req: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    '__lbl_exit: {
        rc = (0 as i32);
        if (((!(!(sde_kms).is_null()))) || ((!(sde_vm_is_enabled(sde_kms))))) {
            return ((22 as i32)).wrapping_neg();
        }
        vm_ops = sde_vm_get_ops(sde_kms);
        crtc = sde_kms_vm_get_vm_crtc(state);
        if (!(!(crtc).is_null())) {
            return (0 as i32);
        }
        new_cstate = drm_atomic_get_new_crtc_state(((state) as *const drm_atomic_commit), crtc);
        cstate = { {
}
(((((((new_cstate) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
        vm_req = (((if ((!(cstate).is_null()) && (true)) { ((*((((&raw mut (*(cstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((24 as i32)) as isize))).value } else { (0 as u64) })) as u32);
        sde_kms_vm_force_disable_idle_pc(sde_kms, vm_req);
        if ((vm_req) != ((((1 as i32)) as u32))) {
            return (0 as i32);
        }
        rc = sde_kms_vm_pre_release(sde_kms, state, ((1 as i32)) != 0);
        if (rc) != 0 {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]sde vm pre_release failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"sde_kms_vm_primary_post_commit\0".as_ptr()) as *const u8), (1736 as i32), rc) };
            break '__lbl_exit;
        }
        sde_cp_crtc_vm_primary_handoff(crtc);
        sde_vm_lock(sde_kms);
        if ((*(vm_ops)).vm_client_pre_release).is_some() {
            rc = (((*(vm_ops)).vm_client_pre_release).unwrap_unchecked())(sde_kms);
            if (rc) != 0 {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]sde vm client pre_release failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"sde_kms_vm_primary_post_commit\0".as_ptr()) as *const u8), (1750 as i32), rc) };
                sde_vm_unlock(sde_kms);
                break '__lbl_exit;
            }
        }
        sde_irq_update((((&raw mut (*(sde_kms)).base)) as *mut msm_kms), ((0 as i32)) != 0);
        if ((*(vm_ops)).vm_release).is_some() {
            if !((*(sde_kms)).vm).is_null() {
                (*((*(sde_kms)).vm)).crtc = crtc;
            }
            rc = (((*(vm_ops)).vm_release).unwrap_unchecked())(sde_kms);
            if (rc) != 0 {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]sde vm assign failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"sde_kms_vm_primary_post_commit\0".as_ptr()) as *const u8), (1765 as i32), rc) };
            }
        }
        sde_vm_unlock(sde_kms);
        _sde_crtc_vm_release_notify(crtc);
    } // label: exit
    return rc;
    0 as i32
}

// source line 1775
unsafe extern "C" fn sde_kms_complete_commit(mut kms: *mut msm_kms, mut old_state: *mut drm_atomic_commit) {
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut crtc: *mut drm_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    let mut old_crtc_state: *mut drm_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc_state);
    let mut connector: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut old_conn_state: *mut drm_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector_state);
    let mut params: msm_display_conn_params = core::mem::zeroed::<msm_display_conn_params>();
    let mut vm_ops: *mut sde_vm_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_vm_ops);
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    if (((!(!(kms).is_null()))) || ((!(!(old_state).is_null())))) {
        return;
    }
    sde_kms = { {
}
(((((((kms) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_kms) };
    if (((!(!((*(sde_kms)).dev).is_null()))) || ((!(!((*((*(sde_kms)).dev)).dev_private).is_null())))) {
        return;
    }
    r#priv = (((*((*(sde_kms)).dev)).dev_private) as *mut msm_drm_private);
    if (!(sde_kms_power_resource_is_enabled((*(sde_kms)).dev))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]power resource is not enabled\n\0".as_ptr()) as *const u8), ((b"sde_kms_complete_commit\0".as_ptr()) as *const u8), (1797 as i32)) };
        return;
    }
    trace_tracing_mark_write((((66 as i32)) as u8), ((get_current()) as *const task_struct), ((b"sde_kms_complete_commit\0".as_ptr()) as *const u8), (0 as i32));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((*((*(old_state)).dev)).mode_config).num_crtc))) { break '__kf_loop_1; }
            if (!(((!(((*((*(old_state)).crtcs).wrapping_offset((i) as isize))).ptr).is_null()) && (({ { { { { let __v: *mut drm_crtc = ((*((*(old_state)).crtcs).wrapping_offset((i) as isize))).ptr; crtc = __v; __v }; crtc }; { let __v: *mut drm_crtc_state = ((*((*(old_state)).crtcs).wrapping_offset((i) as isize))).old_state; old_crtc_state = __v; __v } }; old_crtc_state }; (1 as i32) }) != 0)))) {
            } else {
                sde_crtc_complete_commit(crtc, old_crtc_state);
                if ((((*(sde_kms)).smmu_state).transition_type) == ((((2 as i32)) as u32))) {
                    _sde_kms_secure_ctrl(sde_kms, crtc, ((1 as i32)) != 0);
                }
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(old_state)).num_connector))) { break '__kf_loop_2; }
            if (!(((!(((*((*(old_state)).connectors).wrapping_offset((i) as isize))).ptr).is_null()) && (({ { { { { let __v: *mut drm_connector = ((*((*(old_state)).connectors).wrapping_offset((i) as isize))).ptr; connector = __v; __v }; connector }; { let __v: *mut drm_connector_state = ((*((*(old_state)).connectors).wrapping_offset((i) as isize))).old_state; old_conn_state = __v; __v } }; old_conn_state }; (1 as i32) }) != 0)))) {
            } else {
                let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
                c_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
                if (!((((*(c_conn)).ops).post_kickoff).is_some())) {
                    continue '__kf_loop_2;
                }
                memset((((((&raw mut (params))) as *mut msm_display_conn_params)) as *mut core::ffi::c_void), (0 as i32), (40u64));
                sde_connector_complete_qsync_commit(connector, (((&raw mut (params))) as *mut msm_display_conn_params));
                rc = ((((*(c_conn)).ops).post_kickoff).unwrap_unchecked())(connector, (((&raw mut (params))) as *mut msm_display_conn_params));
                if (rc) != 0 {
                    { {
}
_printk(((b"\x013[drm:%s:%d] Connector Post kickoff failed rc=%d\n\0".as_ptr()) as *const u8), ((b"sde_kms_complete_commit\0".as_ptr()) as *const u8), (1826 as i32), rc) };
                }
                if ((!((*(connector)).encoder).is_null()) && ((((sde_encoder_in_video_psr((*(connector)).encoder)) as i32)) != 0)) {
                    sde_encoder_post_commit_bl_sr_work((*(connector)).encoder);
                }
            }
        }
    }
    vm_ops = sde_vm_get_ops(sde_kms);
    if ((!(vm_ops).is_null()) && (((*(vm_ops)).vm_post_commit).is_some())) {
        rc = (((*(vm_ops)).vm_post_commit).unwrap_unchecked())(sde_kms, old_state);
        if (rc) != 0 {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]vm post commit failed, rc = %d\n\0".as_ptr()) as *const u8), ((b"sde_kms_complete_commit\0".as_ptr()) as *const u8), (1837 as i32), rc) };
        }
    }
    _sde_kms_drm_check_dpms(old_state, ((0 as i32)) != 0);
    pm_runtime_put_sync((*((*(sde_kms)).dev)).dev);
    {
        i = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((*((*(old_state)).dev)).mode_config).num_crtc))) { break '__kf_loop_3; }
            if (!(((!(((*((*(old_state)).crtcs).wrapping_offset((i) as isize))).ptr).is_null()) && (({ { { { { let __v: *mut drm_crtc = ((*((*(old_state)).crtcs).wrapping_offset((i) as isize))).ptr; crtc = __v; __v }; crtc }; { let __v: *mut drm_crtc_state = ((*((*(old_state)).crtcs).wrapping_offset((i) as isize))).old_state; old_crtc_state = __v; __v } }; old_crtc_state }; (1 as i32) }) != 0)))) {
            } else {
                _sde_kms_release_splash_resource(sde_kms, crtc);
            }
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_kms_complete_commit\0".as_ptr()) as *const u8), (1846 as i32), (4 as i32), (8738 as i32), (3235823343 as u32));
    trace_tracing_mark_write((((69 as i32)) as u8), ((get_current()) as *const task_struct), ((b"sde_kms_complete_commit\0".as_ptr()) as *const u8), (0 as i32));
}

// source line 1850
unsafe extern "C" fn sde_kms_wait_for_commit_done(mut kms: *mut msm_kms, mut crtc: *mut drm_crtc) {
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut encoder: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    let mut cwb_enc: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    let mut dev: *mut drm_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_device);
    let mut ret: i32 = 0 as i32;
    let mut cwb_disabling: bool = false;
    if (((((!(!(kms).is_null()))) || ((!(!(crtc).is_null()))))) || ((!(!((*(crtc)).state).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid params\n\0".as_ptr()) as *const u8), ((b"sde_kms_wait_for_commit_done\0".as_ptr()) as *const u8), (1860 as i32)) };
        return;
    }
    dev = (*(crtc)).dev;
    sde_kms = { {
}
(((((((kms) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_kms) };
    if (!((*((*(crtc)).state)).enable)) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[crtc:%d] not enable\n\0".as_ptr()) as *const u8), ((*(crtc)).base).id);
            } else {
                (0 as i32);
            }
        }
        return;
    }
    if (!((*((*(crtc)).state)).active)) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[crtc:%d] not active\n\0".as_ptr()) as *const u8), ((*(crtc)).base).id);
            } else {
                (0 as i32);
            }
        }
        return;
    }
    if (!(sde_kms_power_resource_is_enabled((*(crtc)).dev))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]power resource is not enabled\n\0".as_ptr()) as *const u8), ((b"sde_kms_wait_for_commit_done\0".as_ptr()) as *const u8), (1878 as i32)) };
        return;
    }
    trace_tracing_mark_write((((66 as i32)) as u8), ((get_current()) as *const task_struct), ((b"sde_kms_wait_for_commit_done\0".as_ptr()) as *const u8), (0 as i32));
    {
        encoder = { {
}
((((((((*((((&raw mut ((*(dev)).mode_config).encoder_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut drm_encoder = { {
}
(((((((((*(encoder)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) }; encoder = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(encoder)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*(dev)).mode_config).encoder_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            cwb_disabling = ((0 as i32)) != 0;
            if (((*(encoder)).crtc) != (crtc)) {
                cwb_disabling = sde_encoder_is_cwb_disabling(encoder, crtc);
                if cwb_disabling {
                    cwb_enc = encoder;
                } else {
                    continue '__kf_loop_1;
                }
            }
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_kms_wait_for_commit_done\0".as_ptr()) as *const u8), (1898 as i32), (4 as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (3235823343 as u32));
            ret = sde_encoder_wait_for_event(encoder, (((if (((cwb_disabling) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) as u32));
            if (((ret) != 0) && (((ret) != (((11 as i32)).wrapping_neg())))) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]crtc:%d, enc:%d, cwb_d:%d, wait for commit done failed ret:%d\n\0".as_ptr()) as *const u8), ((b"sde_kms_wait_for_commit_done\0".as_ptr()) as *const u8), (1903 as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(encoder).is_null() { ((*(encoder)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((cwb_disabling) as i32), ret) };
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_kms_wait_for_commit_done\0".as_ptr()) as *const u8), (1905 as i32), ((-1i128) as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(encoder).is_null() { ((*(encoder)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((cwb_disabling) as i32), ret, (60333 as i32), (3235823343 as u32));
                sde_crtc_request_frame_reset(crtc, encoder);
                break '__kf_loop_1;
            }
            sde_encoder_hw_fence_error_handle(encoder);
            sde_crtc_complete_flip(crtc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_file));
        }
    }
    if !(cwb_enc).is_null() {
        sde_encoder_virt_reset(cwb_enc);
    }
    if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((40 as i32)) as u64), (((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((40 as i32)) as u64), (((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        sde_crtc_static_cache_read_kickoff(crtc);
    }
    trace_tracing_mark_write((((69 as i32)) as u8), ((get_current()) as *const task_struct), ((b"sde_kms_wait_for_commit_done\0".as_ptr()) as *const u8), (0 as i32));
}

// source line 1925
unsafe extern "C" fn sde_kms_prepare_fence(mut kms: *mut msm_kms, mut old_state: *mut drm_atomic_commit) {
    let mut crtc: *mut drm_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    let mut old_crtc_state: *mut drm_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc_state);
    let mut i: i32 = 0 as i32;
    if (((((((!(!(kms).is_null()))) || ((!(!(old_state).is_null()))))) || ((!(!((*(old_state)).dev).is_null()))))) || ((!(!((*(old_state)).acquire_ctx).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid argument(s)\n\0".as_ptr()) as *const u8), ((b"sde_kms_prepare_fence\0".as_ptr()) as *const u8), (1933 as i32)) };
        return;
    }
    trace_tracing_mark_write((((66 as i32)) as u8), ((get_current()) as *const task_struct), ((b"sde_kms_prepare_fence\0".as_ptr()) as *const u8), (0 as i32));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((*((*(old_state)).dev)).mode_config).num_crtc))) { break '__kf_loop_1; }
            if (!(((!(((*((*(old_state)).crtcs).wrapping_offset((i) as isize))).ptr).is_null()) && (({ { { { { let __v: *mut drm_crtc = ((*((*(old_state)).crtcs).wrapping_offset((i) as isize))).ptr; crtc = __v; __v }; crtc }; { let __v: *mut drm_crtc_state = ((*((*(old_state)).crtcs).wrapping_offset((i) as isize))).old_state; old_crtc_state = __v; __v } }; old_crtc_state }; (1 as i32) }) != 0)))) {
            } else {
                if ((((((*((*(crtc)).state)).active) as i32)) != 0) || ((((drm_crtc_state::__bf_get_active_changed((((*(crtc)).state) as *const drm_crtc_state))) as i32)) != 0)) {
                    sde_crtc_prepare_commit(crtc, old_crtc_state);
                }
            }
        }
    }
    trace_tracing_mark_write((((69 as i32)) as u8), ((get_current()) as *const task_struct), ((b"sde_kms_prepare_fence\0".as_ptr()) as *const u8), (0 as i32));
}

// source line 1953
unsafe extern "C" fn _sde_kms_get_displays(mut sde_kms: *mut sde_kms) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__6: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__7: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__8: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_exit_deinit_dsi: {
        '__lbl_exit_deinit_wb: {
            '__lbl_exit_deinit_dp: {
                '__lbl_exit_deinit_lb: {
                    '__lbl_exit_deinit_hdmi: {
                        rc = ((12 as i32)).wrapping_neg();
                        if (!(!(sde_kms).is_null())) {
                            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid sde kms\n\0".as_ptr()) as *const u8), ((b"_sde_kms_get_displays\0".as_ptr()) as *const u8), (1958 as i32)) };
                            return ((22 as i32)).wrapping_neg();
                        }
                        (*(sde_kms)).dsi_displays = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void);
                        (*(sde_kms)).dsi_display_count = dsi_display_get_num_of_displays((*(sde_kms)).dev);
                        if ((*(sde_kms)).dsi_display_count) != 0 {
                            (*(sde_kms)).dsi_displays = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof((((*(sde_kms)).dsi_display_count) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof((((*(sde_kms)).dsi_display_count) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut *mut core::ffi::c_void);
                            if (!(!((*(sde_kms)).dsi_displays).is_null())) {
                                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to allocate dsi displays\n\0".as_ptr()) as *const u8), ((b"_sde_kms_get_displays\0".as_ptr()) as *const u8), (1970 as i32)) };
                                break '__lbl_exit_deinit_dsi;
                            }
                            (*(sde_kms)).dsi_display_count = dsi_display_get_active_displays((*(sde_kms)).dev, (*(sde_kms)).dsi_displays, (((*(sde_kms)).dsi_display_count) as u32));
                        }
                        (*(sde_kms)).wb_displays = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void);
                        (*(sde_kms)).wb_display_count = ((sde_wb_get_num_of_displays((*(sde_kms)).dev)) as i32);
                        if ((*(sde_kms)).wb_display_count) != 0 {
                            (*(sde_kms)).wb_displays = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kmalloc_array_noprof((((*(sde_kms)).wb_display_count) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kmalloc_array_noprof((((*(sde_kms)).wb_display_count) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut *mut core::ffi::c_void);
                            if (!(!((*(sde_kms)).wb_displays).is_null())) {
                                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to allocate wb displays\n\0".as_ptr()) as *const u8), ((b"_sde_kms_get_displays\0".as_ptr()) as *const u8), (1986 as i32)) };
                                break '__lbl_exit_deinit_wb;
                            }
                            (*(sde_kms)).wb_display_count = wb_display_get_displays((*(sde_kms)).dev, (*(sde_kms)).wb_displays, (((*(sde_kms)).wb_display_count) as u32));
                        }
                        (*(sde_kms)).dp_displays = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void);
                        (*(sde_kms)).dp_display_count = dp_display_get_num_of_displays((*(sde_kms)).dev);
                        if ((*(sde_kms)).dp_display_count) != 0 {
                            (*(sde_kms)).dp_displays = (({ { let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__3 = _kmalloc_array_noprof((((*(sde_kms)).dp_display_count) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__3 = _kmalloc_array_noprof((((*(sde_kms)).dp_display_count) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__3 } }) as *mut *mut core::ffi::c_void);
                            if (!(!((*(sde_kms)).dp_displays).is_null())) {
                                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to allocate dp displays\n\0".as_ptr()) as *const u8), ((b"_sde_kms_get_displays\0".as_ptr()) as *const u8), (2001 as i32)) };
                                break '__lbl_exit_deinit_dp;
                            }
                            (*(sde_kms)).dp_display_count = dp_display_get_displays((*(sde_kms)).dev, (*(sde_kms)).dp_displays, (*(sde_kms)).dp_display_count);
                            (*(sde_kms)).dp_stream_count = dp_display_get_num_of_streams((*(sde_kms)).dev);
                        }
                        (*(sde_kms)).lb_displays = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void);
                        (*(sde_kms)).lb_disp_count = (if (((*((*(sde_kms)).catalog)).cac_version) == ((((41 as i32)) as u32))) { (*(sde_kms)).dsi_display_count } else { (0 as i32) });
                        if ((*(sde_kms)).lb_disp_count) != 0 {
                            (*(sde_kms)).lb_displays = (({ { let mut _res__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__6: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__5 = _kmalloc_array_noprof((((*(sde_kms)).lb_disp_count) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__5 = _kmalloc_array_noprof((((*(sde_kms)).lb_disp_count) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__5 } }) as *mut *mut core::ffi::c_void);
                            if (!(!((*(sde_kms)).lb_displays).is_null())) {
                                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to allocate LB displays\n\0".as_ptr()) as *const u8), ((b"_sde_kms_get_displays\0".as_ptr()) as *const u8), (2021 as i32)) };
                                break '__lbl_exit_deinit_lb;
                            }
                            {
                                i = (0 as i32);
                                let mut __kf_first_1: bool = true;
                                '__kf_loop_1: loop {
                                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                    if !(((i) < ((*(sde_kms)).lb_disp_count))) { break '__kf_loop_1; }
                                    (*((*(sde_kms)).lb_displays).wrapping_offset((i) as isize)) = (*((*(sde_kms)).dsi_displays).wrapping_offset((i) as isize));
                                }
                            }
                        }
                        (*(sde_kms)).hdmi_displays = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void);
                        (*(sde_kms)).hdmi_display_count = hdmi_display_get_num_of_displays((*(sde_kms)).dev);
                        if ((*(sde_kms)).hdmi_display_count) != 0 {
                            (*(sde_kms)).hdmi_displays = (({ { let mut _res__7: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__8: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__7 = _kmalloc_array_noprof((((*(sde_kms)).hdmi_display_count) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__7 = _kmalloc_array_noprof((((*(sde_kms)).hdmi_display_count) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__7 } }) as *mut *mut core::ffi::c_void);
                            if (!(!((*(sde_kms)).hdmi_displays).is_null())) {
                                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to allocate hdmi displays\n\0".as_ptr()) as *const u8), ((b"_sde_kms_get_displays\0".as_ptr()) as *const u8), (2037 as i32)) };
                                break '__lbl_exit_deinit_hdmi;
                            }
                            (*(sde_kms)).hdmi_display_count = hdmi_display_get_displays((*(sde_kms)).dev, (*(sde_kms)).hdmi_displays, (*(sde_kms)).hdmi_display_count);
                        }
                        return (0 as i32);
                    } // label: exit_deinit_hdmi
                    kfree((((*(sde_kms)).hdmi_displays) as *const core::ffi::c_void));
                    (*(sde_kms)).hdmi_display_count = (0 as i32);
                    (*(sde_kms)).hdmi_displays = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void);
                } // label: exit_deinit_lb
                kfree((((*(sde_kms)).lb_displays) as *const core::ffi::c_void));
                (*(sde_kms)).lb_disp_count = (0 as i32);
                (*(sde_kms)).lb_displays = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void);
            } // label: exit_deinit_dp
            kfree((((*(sde_kms)).dp_displays) as *const core::ffi::c_void));
            (*(sde_kms)).dp_stream_count = (0 as i32);
            (*(sde_kms)).dp_display_count = (0 as i32);
            (*(sde_kms)).dp_displays = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void);
        } // label: exit_deinit_wb
        kfree((((*(sde_kms)).wb_displays) as *const core::ffi::c_void));
        (*(sde_kms)).wb_display_count = (0 as i32);
        (*(sde_kms)).wb_displays = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void);
    } // label: exit_deinit_dsi
    kfree((((*(sde_kms)).dsi_displays) as *const core::ffi::c_void));
    (*(sde_kms)).dsi_display_count = (0 as i32);
    (*(sde_kms)).dsi_displays = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void);
    return rc;
    0 as i32
}

// source line 2081
unsafe extern "C" fn _sde_kms_release_displays(mut sde_kms: *mut sde_kms) {
    if (!(!(sde_kms).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid sde kms\n\0".as_ptr()) as *const u8), ((b"_sde_kms_release_displays\0".as_ptr()) as *const u8), (2084 as i32)) };
        return;
    }
    kfree((((*(sde_kms)).wb_displays) as *const core::ffi::c_void));
    (*(sde_kms)).wb_displays = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void);
    (*(sde_kms)).wb_display_count = (0 as i32);
    kfree((((*(sde_kms)).dsi_displays) as *const core::ffi::c_void));
    (*(sde_kms)).dsi_displays = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void);
    (*(sde_kms)).dsi_display_count = (0 as i32);
}

// source line 2097
#[unsafe(no_mangle)]
pub unsafe extern "C" fn setup_hdmi_displays(mut dev: *mut drm_device, mut r#priv: *mut msm_drm_private, mut sde_kms: *mut sde_kms, mut max_encoders: i32, mut max_dp_mixer_count: i32, mut max_dp_dsc_count: i32) -> i32 {
    static hdmi_ops: sde_connector_ops = unsafe { { let mut __init: sde_connector_ops = core::mem::zeroed();
__init.set_info_blob = Some(hdmi_connector_set_info_blob);
__init.post_init = Some(hdmi_connector_post_init);
__init.detect = Some(hdmi_connector_detect);
__init.get_modes = Some(hdmi_connector_get_modes);
__init.atomic_check = Some(hdmi_connector_atomic_check);
__init.mode_valid = Some(hdmi_connector_mode_valid);
__init.get_info = Some(hdmi_connector_get_info);
__init.get_mode_info = Some(hdmi_connector_get_mode_info);
__init.post_open = Some(hdmi_connector_post_open);
__init.check_status = (Option::<unsafe extern "C" fn(*mut drm_connector, *mut core::ffi::c_void, bool) -> i32>::None);
__init.set_colorspace = Some(hdmi_connector_set_colorspace);
__init.config_hdr = Some(hdmi_connector_config_hdr);
__init.cmd_transfer = (Option::<unsafe extern "C" fn(*mut drm_connector, *mut core::ffi::c_void, *const u8, u32, bool) -> i32>::None);
__init.cont_splash_config = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>::None);
__init.cont_splash_res_disable = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>::None);
__init.get_panel_vfp = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, i32, i32) -> i32>::None);
__init.update_pps = Some(hdmi_connector_update_pps);
__init.cmd_receive = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *const u8, u32, *mut u8, u32, *mut i64) -> i32>::None);
__init.install_properties = Some(hdmi_connector_install_properties);
__init.set_allowed_mode_switch = (Option::<unsafe extern "C" fn(*mut drm_connector, *mut core::ffi::c_void)>::None);
__init.set_dyn_bit_clk = (Option::<unsafe extern "C" fn(*mut drm_connector, u64) -> i32>::None);
__init.update_transfer_time = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u32) -> i32>::None);
__init } };
    let mut i: i32 = 0 as i32;
    let mut connector_poll: i32 = (0 as i32);
    let mut rc: i32 = 0 as i32;
    let mut display: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut connector: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut encoder: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    let mut info: msm_display_info = core::mem::zeroed::<msm_display_info>();
    let mut cesta_client_name: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut cesta_client: *mut sde_cesta_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cesta_client);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((((i) < ((*(sde_kms)).hdmi_display_count))) && ((((*(r#priv)).num_encoders) < (((max_encoders) as u32)))))) { break '__kf_loop_1; }
            display = (*((*(sde_kms)).hdmi_displays).wrapping_offset((i) as isize));
            encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
            memset((((((&raw mut (info))) as *mut msm_display_info)) as *mut core::ffi::c_void), (0 as i32), (152u64));
            rc = hdmi_connector_get_info((core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector), (((&raw mut (info))) as *mut msm_display_info), display);
            if (rc) != 0 {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to read hdmi info, %d\n\0".as_ptr()) as *const u8), ((b"setup_hdmi_displays\0".as_ptr()) as *const u8), (2146 as i32), rc) };
                continue '__kf_loop_1;
            }
            if ((((info).capabilities) & ((((4 as i32)) as u32)))) != 0 {
                connector_poll = (1 as i32);
            }
            snprintf((((&raw mut (cesta_client_name))) as *mut u8), (32u64), ((b"hdmi%u\0".as_ptr()) as *const u8), i);
            cesta_client = sde_cesta_create_client((((*((*(dev)).primary)).index) as u32), (((&raw mut (cesta_client_name))) as *mut u8));
            encoder = sde_encoder_init(dev, (((&raw mut (info))) as *mut msm_display_info), cesta_client);
            if IS_ERR_OR_NULL(((encoder) as *const core::ffi::c_void)) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]hdmi encoder init failed %d\n\0".as_ptr()) as *const u8), ((b"setup_hdmi_displays\0".as_ptr()) as *const u8), (2160 as i32), i) };
                continue '__kf_loop_1;
            }
            rc = hdmi_drm_bridge_init(display, encoder, ((max_dp_mixer_count) as u32), ((max_dp_dsc_count) as u32));
            if (rc) != 0 {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]hdmi bridge %d init failed, %d\n\0".as_ptr()) as *const u8), ((b"setup_hdmi_displays\0".as_ptr()) as *const u8), (2169 as i32), i, rc) };
                sde_encoder_destroy(encoder);
                continue '__kf_loop_1;
            }
            connector = ((sde_connector_init(dev, encoder, (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_panel), display, (((&raw const (hdmi_ops))) as *const sde_connector_ops), connector_poll, (11 as i32), ((0 as i32)) != 0)) as *mut core::ffi::c_void);
            if !(connector).is_null() {
                (*((((&raw mut (*(r#priv)).encoders)) as *mut *mut drm_encoder)).wrapping_offset(({ let __lp = ((&raw mut (*(r#priv)).num_encoders)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = encoder;
                (*((((&raw mut (*(r#priv)).connectors)) as *mut *mut drm_connector)).wrapping_offset(({ let __lp = ((&raw mut (*(r#priv)).num_connectors)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = ((connector) as *mut drm_connector);
            } else {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]hdmi %d connector init failed\n\0".as_ptr()) as *const u8), ((b"setup_hdmi_displays\0".as_ptr()) as *const u8), (2185 as i32), i) };
                hdmi_drm_bridge_deinit(display);
                sde_encoder_destroy(encoder);
            }
        }
    }
    return (0 as i32);
}

// source line 2202
unsafe extern "C" fn _sde_kms_setup_displays(mut dev: *mut drm_device, mut r#priv: *mut msm_drm_private, mut sde_kms: *mut sde_kms) -> i32 {
    static virt_ops: sde_connector_ops = unsafe { { let mut __init: sde_connector_ops = core::mem::zeroed();
__init.set_info_blob = Some(sde_lb_set_info_blob);
__init.detect = Some(sde_lb_detect);
__init.get_modes = Some(sde_lb_connector_get_modes);
__init.get_info = Some(sde_lb_display_get_info);
__init.get_mode_info = Some(sde_lb_get_mode_info);
__init } };
    static dsi_ops: sde_connector_ops = unsafe { { let mut __init: sde_connector_ops = core::mem::zeroed();
__init.set_info_blob = Some(dsi_conn_set_info_blob);
__init.detect = Some(dsi_conn_detect);
__init.get_modes = Some(dsi_connector_get_modes);
__init.pre_destroy = Some(dsi_connector_put_modes);
__init.mode_valid = Some(dsi_conn_mode_valid);
__init.get_info = Some(dsi_display_get_info);
__init.set_backlight = Some(dsi_display_set_backlight);
__init.soft_reset = Some(dsi_display_soft_reset);
__init.pre_kickoff = Some(dsi_conn_pre_kickoff);
__init.clk_ctrl = Some(dsi_display_set_clk_state);
__init.clk_get_rate = Some(dsi_display_get_clk_rate);
__init.idle_pc_ctrl = Some(dsi_display_set_idle_pc_state);
__init.set_power = Some(dsi_display_set_power);
__init.get_mode_info = Some(dsi_conn_get_mode_info);
__init.get_dst_format = Some(dsi_display_get_dst_format);
__init.post_kickoff = Some(dsi_conn_post_kickoff);
__init.check_status = Some(dsi_display_check_status);
__init.enable_event = Some(dsi_conn_enable_event);
__init.cmd_transfer = Some(dsi_display_cmd_transfer);
__init.cont_splash_config = Some(dsi_display_cont_splash_config);
__init.cont_splash_res_disable = Some(dsi_display_cont_splash_res_disable);
__init.get_panel_vfp = Some(dsi_display_get_panel_vfp);
__init.get_default_lms = Some(dsi_display_get_default_lms);
__init.cmd_receive = Some(dsi_display_cmd_receive);
__init.install_properties = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut drm_connector) -> i32>::None);
__init.set_allowed_mode_switch = Some(dsi_conn_set_allowed_mode_switch);
__init.set_dyn_bit_clk = Some(dsi_conn_set_dyn_bit_clk);
__init.get_qsync_min_fps = Some(dsi_conn_get_qsync_min_fps);
__init.get_avr_step_fps = Some(dsi_conn_get_avr_step_fps);
__init.process_dcs_cmd_bitmask = Some(dsi_display_process_dcs_cmd_bitmask);
__init.dcs_cmd_tx = Some(dsi_conn_dcs_cmd_tx);
__init.prepare_commit = Some(dsi_conn_prepare_commit);
__init.set_submode_info = Some(dsi_conn_set_submode_blob_info);
__init.get_num_lm_from_mode = Some(dsi_conn_get_lm_from_mode);
__init.update_transfer_time = Some(dsi_display_update_transfer_time);
__init.get_panel_scan_line = Some(dsi_display_get_panel_scan_line);
__init.check_cmd_defined = Some(dsi_conn_check_cmd_defined);
__init.avoid_cmd_transfer = Some(dsi_display_avoid_cmd_transfer);
__init } };
    static wb_ops: sde_connector_ops = unsafe { { let mut __init: sde_connector_ops = core::mem::zeroed();
__init.post_init = Some(sde_wb_connector_post_init);
__init.set_info_blob = Some(sde_wb_connector_set_info_blob);
__init.detect = Some(sde_wb_connector_detect);
__init.get_modes = Some(sde_wb_connector_get_modes);
__init.set_property = Some(sde_wb_connector_set_property);
__init.get_info = Some(sde_wb_get_info);
__init.soft_reset = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>::None);
__init.get_mode_info = Some(sde_wb_get_mode_info);
__init.get_dst_format = (Option::<unsafe extern "C" fn(*mut drm_connector, *mut core::ffi::c_void) -> u32>::None);
__init.check_status = (Option::<unsafe extern "C" fn(*mut drm_connector, *mut core::ffi::c_void, bool) -> i32>::None);
__init.cmd_transfer = (Option::<unsafe extern "C" fn(*mut drm_connector, *mut core::ffi::c_void, *const u8, u32, bool) -> i32>::None);
__init.cont_splash_config = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>::None);
__init.cont_splash_res_disable = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>::None);
__init.get_panel_vfp = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, i32, i32) -> i32>::None);
__init.cmd_receive = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *const u8, u32, *mut u8, u32, *mut i64) -> i32>::None);
__init.install_properties = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut drm_connector) -> i32>::None);
__init.set_dyn_bit_clk = (Option::<unsafe extern "C" fn(*mut drm_connector, u64) -> i32>::None);
__init.set_allowed_mode_switch = (Option::<unsafe extern "C" fn(*mut drm_connector, *mut core::ffi::c_void)>::None);
__init.update_transfer_time = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u32) -> i32>::None);
__init } };
    static dp_ops: sde_connector_ops = unsafe { { let mut __init: sde_connector_ops = core::mem::zeroed();
__init.set_info_blob = Some(dp_connector_set_info_blob);
__init.post_init = Some(dp_connector_post_init);
__init.detect = Some(dp_connector_detect);
__init.get_modes = Some(dp_connector_get_modes);
__init.atomic_check = Some(dp_connector_atomic_check);
__init.mode_valid = Some(dp_connector_mode_valid);
__init.get_info = Some(dp_connector_get_info);
__init.get_mode_info = Some(dp_connector_get_mode_info);
__init.post_open = Some(dp_connector_post_open);
__init.check_status = (Option::<unsafe extern "C" fn(*mut drm_connector, *mut core::ffi::c_void, bool) -> i32>::None);
__init.set_colorspace = Some(dp_connector_set_colorspace);
__init.config_hdr = Some(dp_connector_config_hdr);
__init.cmd_transfer = (Option::<unsafe extern "C" fn(*mut drm_connector, *mut core::ffi::c_void, *const u8, u32, bool) -> i32>::None);
__init.cont_splash_config = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>::None);
__init.cont_splash_res_disable = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>::None);
__init.get_panel_vfp = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, i32, i32) -> i32>::None);
__init.update_pps = Some(dp_connector_update_pps);
__init.cmd_receive = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *const u8, u32, *mut u8, u32, *mut i64) -> i32>::None);
__init.install_properties = Some(dp_connector_install_properties);
__init.set_allowed_mode_switch = (Option::<unsafe extern "C" fn(*mut drm_connector, *mut core::ffi::c_void)>::None);
__init.set_dyn_bit_clk = (Option::<unsafe extern "C" fn(*mut drm_connector, u64) -> i32>::None);
__init.update_transfer_time = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u32) -> i32>::None);
__init } };
    let mut info: msm_display_info = core::mem::zeroed::<msm_display_info>();
    let mut encoder: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    let mut display: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut connector: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut cesta_client: *mut sde_cesta_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cesta_client);
    let mut i: i32 = 0 as i32;
    let mut max_encoders: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    let mut dsc_count: u32 = (0 as u32);
    let mut mixer_count: u32 = (0 as u32);
    let mut max_dp_dsc_count: u32 = 0 as u32;
    let mut max_dp_mixer_count: u32 = 0 as u32;
    let mut clone_mask: u32 = (0 as u32);
    let mut cesta_client_name: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    if (((((!(!(dev).is_null()))) || ((!(!(r#priv).is_null()))))) || ((!(!(sde_kms).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid argument(s)\n\0".as_ptr()) as *const u8), ((b"_sde_kms_setup_displays\0".as_ptr()) as *const u8), (2310 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    max_encoders = (((((((((((*(sde_kms)).dsi_display_count).wrapping_add((*(sde_kms)).wb_display_count))).wrapping_add((*(sde_kms)).dp_display_count))).wrapping_add((*(sde_kms)).dp_stream_count))).wrapping_add((*(sde_kms)).lb_disp_count))).wrapping_add((*(sde_kms)).hdmi_display_count));
    if ((((max_encoders) as u64)) > ((16 as u64))) {
        max_encoders = (((16 as u64)) as i32);
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]capping number of displays to %d\0".as_ptr()) as *const u8), ((b"_sde_kms_setup_displays\0".as_ptr()) as *const u8), (2321 as i32), max_encoders) };
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((((i) < ((*(sde_kms)).wb_display_count))) && ((((*(r#priv)).num_encoders) < (((max_encoders) as u32)))))) { break '__kf_loop_1; }
            display = (*((*(sde_kms)).wb_displays).wrapping_offset((i) as isize));
            encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
            memset((((((&raw mut (info))) as *mut msm_display_info)) as *mut core::ffi::c_void), (0 as i32), (152u64));
            rc = sde_wb_get_info((core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector), (((&raw mut (info))) as *mut msm_display_info), display);
            if (rc) != 0 {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]wb get_info %d failed\n\0".as_ptr()) as *const u8), ((b"_sde_kms_setup_displays\0".as_ptr()) as *const u8), (2333 as i32), i) };
                continue '__kf_loop_1;
            }
            snprintf((((&raw mut (cesta_client_name))) as *mut u8), (32u64), ((b"wb%u\0".as_ptr()) as *const u8), i);
            cesta_client = sde_cesta_create_client((((*((*(dev)).primary)).index) as u32), (((&raw mut (cesta_client_name))) as *mut u8));
            encoder = sde_encoder_init(dev, (((&raw mut (info))) as *mut msm_display_info), cesta_client);
            if IS_ERR_OR_NULL(((encoder) as *const core::ffi::c_void)) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]encoder init failed for wb %d\n\0".as_ptr()) as *const u8), ((b"_sde_kms_setup_displays\0".as_ptr()) as *const u8), (2342 as i32), i) };
                continue '__kf_loop_1;
            }
            rc = sde_wb_drm_init(((display) as *mut sde_wb_device), encoder);
            if (rc) != 0 {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]wb bridge %d init failed, %d\n\0".as_ptr()) as *const u8), ((b"_sde_kms_setup_displays\0".as_ptr()) as *const u8), (2348 as i32), i, rc) };
                sde_encoder_destroy(encoder);
                continue '__kf_loop_1;
            }
            connector = ((sde_connector_init(dev, encoder, (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_panel), display, (((&raw const (wb_ops))) as *const sde_connector_ops), (1 as i32), (15 as i32), ((0 as i32)) != 0)) as *mut core::ffi::c_void);
            if !(connector).is_null() {
                (*((((&raw mut (*(r#priv)).encoders)) as *mut *mut drm_encoder)).wrapping_offset(({ let __lp = ((&raw mut (*(r#priv)).num_encoders)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = encoder;
                (*((((&raw mut (*(r#priv)).connectors)) as *mut *mut drm_connector)).wrapping_offset(({ let __lp = ((&raw mut (*(r#priv)).num_connectors)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = ((connector) as *mut drm_connector);
            } else {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]wb %d connector init failed\n\0".as_ptr()) as *const u8), ((b"_sde_kms_setup_displays\0".as_ptr()) as *const u8), (2364 as i32), i) };
                sde_wb_drm_deinit(((display) as *mut sde_wb_device));
                sde_encoder_destroy(encoder);
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((((i) < ((*(sde_kms)).dsi_display_count))) && ((((*(r#priv)).num_encoders) < (((max_encoders) as u32)))))) { break '__kf_loop_2; }
            display = (*((*(sde_kms)).dsi_displays).wrapping_offset((i) as isize));
            encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
            memset((((((&raw mut (info))) as *mut msm_display_info)) as *mut core::ffi::c_void), (0 as i32), (152u64));
            rc = dsi_display_get_info((core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector), (((&raw mut (info))) as *mut msm_display_info), display);
            if (rc) != 0 {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]dsi get_info %d failed\n\0".as_ptr()) as *const u8), ((b"_sde_kms_setup_displays\0".as_ptr()) as *const u8), (2379 as i32), i) };
                continue '__kf_loop_2;
            }
            snprintf((((&raw mut (cesta_client_name))) as *mut u8), (32u64), ((b"dsi%u\0".as_ptr()) as *const u8), i);
            cesta_client = sde_cesta_create_client((((*((*(dev)).primary)).index) as u32), (((&raw mut (cesta_client_name))) as *mut u8));
            encoder = sde_encoder_init(dev, (((&raw mut (info))) as *mut msm_display_info), cesta_client);
            if IS_ERR_OR_NULL(((encoder) as *const core::ffi::c_void)) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]encoder init failed for dsi %d\n\0".as_ptr()) as *const u8), ((b"_sde_kms_setup_displays\0".as_ptr()) as *const u8), (2387 as i32), i) };
                continue '__kf_loop_2;
            }
            rc = dsi_display_drm_bridge_init(((display) as *mut dsi_display), encoder, cesta_client);
            if (rc) != 0 {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]dsi bridge %d init failed, %d\n\0".as_ptr()) as *const u8), ((b"_sde_kms_setup_displays\0".as_ptr()) as *const u8), (2393 as i32), i, rc) };
                sde_encoder_destroy(encoder);
                continue '__kf_loop_2;
            }
            connector = ((sde_connector_init(dev, encoder, dsi_display_get_drm_panel(((display) as *mut dsi_display)), display, (((&raw const (dsi_ops))) as *const sde_connector_ops), (1 as i32), (16 as i32), ((0 as i32)) != 0)) as *mut core::ffi::c_void);
            if !(connector).is_null() {
                (*((((&raw mut (*(r#priv)).encoders)) as *mut *mut drm_encoder)).wrapping_offset(({ let __lp = ((&raw mut (*(r#priv)).num_encoders)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = encoder;
                (*((((&raw mut (*(r#priv)).connectors)) as *mut *mut drm_connector)).wrapping_offset(({ let __lp = ((&raw mut (*(r#priv)).num_connectors)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = ((connector) as *mut drm_connector);
            } else {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]dsi %d connector init failed\n\0".as_ptr()) as *const u8), ((b"_sde_kms_setup_displays\0".as_ptr()) as *const u8), (2409 as i32), i) };
                dsi_display_drm_bridge_deinit(((display) as *mut dsi_display));
                sde_encoder_destroy(encoder);
                continue '__kf_loop_2;
            }
            rc = dsi_display_drm_ext_bridge_init(((display) as *mut dsi_display), encoder, ((connector) as *mut drm_connector));
            if (rc) != 0 {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]dsi %d ext bridge init failed\n\0".as_ptr()) as *const u8), ((b"_sde_kms_setup_displays\0".as_ptr()) as *const u8), (2418 as i32), rc) };
                dsi_display_drm_bridge_deinit(((display) as *mut dsi_display));
                sde_connector_destroy(((connector) as *mut drm_connector));
                sde_encoder_destroy(encoder);
            }
            { let __old = dsc_count; let __nv = __old.wrapping_add((info).dsc_count); dsc_count = __nv; __nv };
            { let __old = mixer_count; let __nv = __old.wrapping_add((info).lm_count); mixer_count = __nv; __nv };
            if dsi_display_has_dsc_switch_support(((display) as *mut dsi_display)) {
                (*(sde_kms)).dsc_switch_support = ((1 as i32)) != 0;
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((((i) < ((*(sde_kms)).lb_disp_count))) && ((((*(r#priv)).num_encoders) < (((max_encoders) as u32)))))) { break '__kf_loop_3; }
            display = (*((*(sde_kms)).lb_displays).wrapping_offset((i) as isize));
            encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
            memset((((((&raw mut (info))) as *mut msm_display_info)) as *mut core::ffi::c_void), (0 as i32), (152u64));
            rc = sde_lb_display_get_info((core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector), (((&raw mut (info))) as *mut msm_display_info), display);
            encoder = sde_encoder_init(dev, (((&raw mut (info))) as *mut msm_display_info), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cesta_client));
            if IS_ERR_OR_NULL(((encoder) as *const core::ffi::c_void)) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]encoder init failed for loopback %d\n\0".as_ptr()) as *const u8), ((b"_sde_kms_setup_displays\0".as_ptr()) as *const u8), (2440 as i32), i) };
                continue '__kf_loop_3;
            }
            connector = ((sde_connector_init(dev, encoder, (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_panel), display, (((&raw const (virt_ops))) as *const sde_connector_ops), (1 as i32), (15 as i32), ((0 as i32)) != 0)) as *mut core::ffi::c_void);
            if !(connector).is_null() {
                (*((((&raw mut (*(r#priv)).encoders)) as *mut *mut drm_encoder)).wrapping_offset(({ let __lp = ((&raw mut (*(r#priv)).num_encoders)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = encoder;
                (*((((&raw mut (*(r#priv)).connectors)) as *mut *mut drm_connector)).wrapping_offset(({ let __lp = ((&raw mut (*(r#priv)).num_connectors)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = ((connector) as *mut drm_connector);
            } else {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]lb %d connector init failed\n\0".as_ptr()) as *const u8), ((b"_sde_kms_setup_displays\0".as_ptr()) as *const u8), (2451 as i32), i) };
                sde_encoder_destroy(encoder);
            }
        }
    }
    if ((((*((*(sde_kms)).catalog)).allowed_dsc_reservation_switch) != 0) && ((!((*(sde_kms)).dsc_switch_support)))) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"dsc switch not supported\n\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        (*((*(sde_kms)).catalog)).allowed_dsc_reservation_switch = (0 as u32);
    }
    max_dp_mixer_count = (if (((*((*(sde_kms)).catalog)).mixer_count) > (mixer_count)) { (((*((*(sde_kms)).catalog)).mixer_count).wrapping_sub(mixer_count)) } else { (0 as u32) });
    max_dp_dsc_count = (if (((*((*(sde_kms)).catalog)).dsc_count) > (dsc_count)) { (((*((*(sde_kms)).catalog)).dsc_count).wrapping_sub(dsc_count)) } else { (0 as u32) });
    if ((((*((*(sde_kms)).catalog)).allowed_dsc_reservation_switch) & ((((1 as i32)) as u32)))) != 0 {
        max_dp_dsc_count = (*((*(sde_kms)).catalog)).dsc_count;
    }
    {
        i = (0 as i32);
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((((i) < ((*(sde_kms)).dp_display_count))) && ((((*(r#priv)).num_encoders) < (((max_encoders) as u32)))))) { break '__kf_loop_4; }
            let mut idx: i32 = 0 as i32;
            let mut dp_info: dp_display_info = { let mut __init: dp_display_info = core::mem::zeroed();
__init.cell_idx = (0 as u32);
__init };
            let mut sst_cesta_client: *mut sde_cesta_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cesta_client);
            display = (*((*(sde_kms)).dp_displays).wrapping_offset((i) as isize));
            encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
            memset((((((&raw mut (info))) as *mut msm_display_info)) as *mut core::ffi::c_void), (0 as i32), (152u64));
            rc = dp_connector_get_info((core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector), (((&raw mut (info))) as *mut msm_display_info), display);
            if (rc) != 0 {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]dp get_info %d failed\n\0".as_ptr()) as *const u8), ((b"_sde_kms_setup_displays\0".as_ptr()) as *const u8), (2484 as i32), i) };
                continue '__kf_loop_4;
            }
            rc = dp_display_get_info(display, (((&raw mut (dp_info))) as *mut dp_display_info));
            if (rc) != 0 {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to read dp info, %d\n\0".as_ptr()) as *const u8), ((b"_sde_kms_setup_displays\0".as_ptr()) as *const u8), (2490 as i32), rc) };
                continue '__kf_loop_4;
            }
            (*((((&raw mut (info).h_tile_instance)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw mut (dp_info).intf_idx)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
            snprintf((((&raw mut (cesta_client_name))) as *mut u8), (32u64), ((b"dp%u\0".as_ptr()) as *const u8), i);
            cesta_client = sde_cesta_create_client((((*((*(dev)).primary)).index) as u32), (((&raw mut (cesta_client_name))) as *mut u8));
            sst_cesta_client = cesta_client;
            encoder = sde_encoder_init(dev, (((&raw mut (info))) as *mut msm_display_info), cesta_client);
            if IS_ERR_OR_NULL(((encoder) as *const core::ffi::c_void)) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]dp encoder init failed %d\n\0".as_ptr()) as *const u8), ((b"_sde_kms_setup_displays\0".as_ptr()) as *const u8), (2502 as i32), i) };
                continue '__kf_loop_4;
            }
            rc = dp_drm_bridge_init(display, encoder, max_dp_mixer_count, max_dp_dsc_count);
            if (rc) != 0 {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]dp bridge %d init failed, %d\n\0".as_ptr()) as *const u8), ((b"_sde_kms_setup_displays\0".as_ptr()) as *const u8), (2509 as i32), i, rc) };
                sde_encoder_destroy(encoder);
                continue '__kf_loop_4;
            }
            connector = ((sde_connector_init(dev, encoder, (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_panel), display, (((&raw const (dp_ops))) as *const sde_connector_ops), (1 as i32), (info).intf_type, ((0 as i32)) != 0)) as *mut core::ffi::c_void);
            if !(connector).is_null() {
                (*((((&raw mut (*(r#priv)).encoders)) as *mut *mut drm_encoder)).wrapping_offset(({ let __lp = ((&raw mut (*(r#priv)).num_encoders)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = encoder;
                (*((((&raw mut (*(r#priv)).connectors)) as *mut *mut drm_connector)).wrapping_offset(({ let __lp = ((&raw mut (*(r#priv)).num_connectors)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = ((connector) as *mut drm_connector);
            } else {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]dp %d connector init failed\n\0".as_ptr()) as *const u8), ((b"_sde_kms_setup_displays\0".as_ptr()) as *const u8), (2525 as i32), i) };
                dp_drm_bridge_deinit(display);
                sde_encoder_destroy(encoder);
            }
            { let __lp = ((&raw mut (info).capabilities)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((32 as i32)) as u32))); *__lp = __nv; __nv };
            {
                idx = (0 as i32);
                let mut __kf_first_5: bool = true;
                '__kf_loop_5: loop {
                    if __kf_first_5 { __kf_first_5 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
                    if !(((((((idx) as u32)) < ((dp_info).stream_cnt))) && ((((*(r#priv)).num_encoders) < (((max_encoders) as u32)))))) { break '__kf_loop_5; }
                    (*((((&raw mut (info).h_tile_instance)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw mut (dp_info).intf_idx)) as *mut u32)).wrapping_offset((idx) as isize));
                    if ((idx) == ((0 as i32))) {
                        cesta_client = sst_cesta_client;
                    } else {
                        snprintf((((&raw mut (cesta_client_name))) as *mut u8), (32u64), ((b"dp%u.%u\0".as_ptr()) as *const u8), i, idx);
                        cesta_client = sde_cesta_create_client((((*((*(dev)).primary)).index) as u32), (((&raw mut (cesta_client_name))) as *mut u8));
                    }
                    encoder = sde_encoder_init(dev, (((&raw mut (info))) as *mut msm_display_info), cesta_client);
                    if IS_ERR_OR_NULL(((encoder) as *const core::ffi::c_void)) {
                        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]dp mst encoder init failed %d\n\0".as_ptr()) as *const u8), ((b"_sde_kms_setup_displays\0".as_ptr()) as *const u8), (2552 as i32), i) };
                        continue '__kf_loop_5;
                    }
                    rc = dp_mst_drm_bridge_init(display, encoder);
                    if (rc) != 0 {
                        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]dp mst bridge %d init failed, %d\n\0".as_ptr()) as *const u8), ((b"_sde_kms_setup_displays\0".as_ptr()) as *const u8), (2559 as i32), i, rc) };
                        sde_encoder_destroy(encoder);
                        continue '__kf_loop_5;
                    }
                    (*((((&raw mut (*(r#priv)).encoders)) as *mut *mut drm_encoder)).wrapping_offset(({ let __lp = ((&raw mut (*(r#priv)).num_encoders)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = encoder;
                }
            }
        }
    }
    setup_hdmi_displays(dev, r#priv, sde_kms, max_encoders, ((max_dp_mixer_count) as i32), ((max_dp_dsc_count) as i32));
    {
        i = (0 as i32);
        let mut __kf_first_6: bool = true;
        '__kf_loop_6: loop {
            if __kf_first_6 { __kf_first_6 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(r#priv)).num_encoders))) { break '__kf_loop_6; }
            { let __old = clone_mask; let __nv = (__old | (drm_encoder_mask((((*((((&raw mut (*(r#priv)).encoders)) as *mut *mut drm_encoder)).wrapping_offset((i) as isize))) as *const drm_encoder)))); clone_mask = __nv; __nv };
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_7: bool = true;
        '__kf_loop_7: loop {
            if __kf_first_7 { __kf_first_7 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(r#priv)).num_encoders))) { break '__kf_loop_7; }
            (*((*((((&raw mut (*(r#priv)).encoders)) as *mut *mut drm_encoder)).wrapping_offset((i) as isize)))).possible_clones = clone_mask;
        }
    }
    return (0 as i32);
}

// source line 2589
unsafe extern "C" fn _sde_kms_drm_obj_destroy(mut sde_kms: *mut sde_kms) {
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut i: i32 = 0 as i32;
    if (!(!(sde_kms).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid sde_kms\n\0".as_ptr()) as *const u8), ((b"_sde_kms_drm_obj_destroy\0".as_ptr()) as *const u8), (2595 as i32)) };
        return;
    } else {
        if (!(!((*(sde_kms)).dev).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid dev\n\0".as_ptr()) as *const u8), ((b"_sde_kms_drm_obj_destroy\0".as_ptr()) as *const u8), (2598 as i32)) };
            return;
        } else {
            if (!(!((*((*(sde_kms)).dev)).dev_private).is_null())) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid dev_private\n\0".as_ptr()) as *const u8), ((b"_sde_kms_drm_obj_destroy\0".as_ptr()) as *const u8), (2601 as i32)) };
                return;
            }
        }
    }
    r#priv = (((*((*(sde_kms)).dev)).dev_private) as *mut msm_drm_private);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(r#priv)).num_crtcs))) { break '__kf_loop_1; }
            (((*((*((*((((&raw mut (*(r#priv)).crtcs)) as *mut *mut drm_crtc)).wrapping_offset((i) as isize)))).funcs)).destroy).unwrap_unchecked())((*((((&raw mut (*(r#priv)).crtcs)) as *mut *mut drm_crtc)).wrapping_offset((i) as isize)));
        }
    }
    (*(r#priv)).num_crtcs = (0 as u32);
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(r#priv)).num_planes))) { break '__kf_loop_2; }
            (((*((*((*((((&raw mut (*(r#priv)).planes)) as *mut *mut drm_plane)).wrapping_offset((i) as isize)))).funcs)).destroy).unwrap_unchecked())((*((((&raw mut (*(r#priv)).planes)) as *mut *mut drm_plane)).wrapping_offset((i) as isize)));
        }
    }
    (*(r#priv)).num_planes = (0 as u32);
    {
        i = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(r#priv)).num_connectors))) { break '__kf_loop_3; }
            (((*((*((*((((&raw mut (*(r#priv)).connectors)) as *mut *mut drm_connector)).wrapping_offset((i) as isize)))).funcs)).destroy).unwrap_unchecked())((*((((&raw mut (*(r#priv)).connectors)) as *mut *mut drm_connector)).wrapping_offset((i) as isize)));
        }
    }
    (*(r#priv)).num_connectors = (0 as u32);
    {
        i = (0 as i32);
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(r#priv)).num_encoders))) { break '__kf_loop_4; }
            (((*((*((*((((&raw mut (*(r#priv)).encoders)) as *mut *mut drm_encoder)).wrapping_offset((i) as isize)))).funcs)).destroy).unwrap_unchecked())((*((((&raw mut (*(r#priv)).encoders)) as *mut *mut drm_encoder)).wrapping_offset((i) as isize)));
        }
    }
    (*(r#priv)).num_encoders = (0 as u32);
    _sde_kms_release_displays(sde_kms);
}

// source line 2625
unsafe extern "C" fn _sde_kms_drm_obj_init(mut sde_kms: *mut sde_kms) -> i32 {
    let mut dev: *mut drm_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_device);
    let mut primary_planes: [*mut drm_plane; 32] = core::mem::zeroed::<[*mut drm_plane; 32]>();
    let mut plane: *mut drm_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_plane);
    let mut crtc: *mut drm_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut catalog: *mut sde_mdss_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_mdss_cfg);
    let mut primary_planes_idx: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut max_crtc_count: i32 = 0 as i32;
    let mut sspp_id: [u32; 32] = core::mem::zeroed::<[u32; 32]>();
    let mut master_plane_id: [u32; 32] = core::mem::zeroed::<[u32; 32]>();
    let mut num_virt_planes: u32 = 0 as u32;
    let mut dummy_mixer_count: u32 = 0 as u32;
    let mut primary: bool = false;
    let mut priority: i32 = 0 as i32;
    let mut __UNIQUE_ID_x__847: i32 = 0 as i32;
    let mut __UNIQUE_ID_y__848: i32 = 0 as i32;
    '__lbl_fail_irq: {
        '__lbl_fail: {
            primary_planes_idx = (0 as i32);
            num_virt_planes = (0 as u32);
            dummy_mixer_count = (0 as u32);
            if (((((!(!(sde_kms).is_null()))) || ((!(!((*(sde_kms)).dev).is_null()))))) || ((!(!((*((*(sde_kms)).dev)).dev).is_null())))) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid sde_kms\n\0".as_ptr()) as *const u8), ((b"_sde_kms_drm_obj_init\0".as_ptr()) as *const u8), (2642 as i32)) };
                return ((22 as i32)).wrapping_neg();
            }
            dev = (*(sde_kms)).dev;
            r#priv = (((*(dev)).dev_private) as *mut msm_drm_private);
            catalog = (*(sde_kms)).catalog;
            ret = sde_core_irq_domain_add(sde_kms);
            if (ret) != 0 {
                break '__lbl_fail_irq;
            }
            if (!((_sde_kms_get_displays(sde_kms)) != 0)) {
                _sde_kms_setup_displays(dev, r#priv, sde_kms);
            }
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < ((*(catalog)).mixer_count))) { break '__kf_loop_1; }
                    if ((*((((&raw mut (*(catalog)).mixer)) as *mut sde_lm_cfg)).wrapping_offset((i) as isize))).dummy_mixer {
                        { let __old = dummy_mixer_count; let __nv = (__old).wrapping_add(1); dummy_mixer_count = __nv; __old };
                    }
                }
            }
            max_crtc_count = (((((*(catalog)).mixer_count).wrapping_sub(dummy_mixer_count))) as i32);
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < ((*(catalog)).sspp_count))) { break '__kf_loop_2; }
                    primary = ((1 as i32)) != 0;
                    if ((primary_planes_idx) >= (max_crtc_count)) {
                        primary = ((0 as i32)) != 0;
                    }
                    plane = sde_plane_init(dev, ((*((((&raw mut (*(catalog)).sspp)) as *mut sde_sspp_cfg)).wrapping_offset((i) as isize))).id, primary, (((((1 as u64)) << ((max_crtc_count) as u32))).wrapping_sub((((1 as i32)) as u64))), (0 as u32));
                    if __kforge_is_err(((plane) as *const core::ffi::c_void)) {
                        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]sde_plane_init failed\n\0".as_ptr()) as *const u8), ((b"_sde_kms_drm_obj_init\0".as_ptr()) as *const u8), (2676 as i32)) };
                        ret = ((__kforge_ptr_err(((plane) as *const core::ffi::c_void))) as i32);
                        break '__lbl_fail;
                    }
                    (*((((&raw mut (*(r#priv)).planes)) as *mut *mut drm_plane)).wrapping_offset(({ let __lp = ((&raw mut (*(r#priv)).num_planes)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = plane;
                    if primary {
                        (*((((&raw mut (primary_planes))) as *mut *mut drm_plane)).wrapping_offset(({ let __old = primary_planes_idx; let __nv = (__old).wrapping_add(1); primary_planes_idx = __nv; __old }) as isize)) = plane;
                    }
                    if (((((sde_hw_sspp_multirect_enabled((((((((((&raw mut (*(catalog)).sspp)) as *mut sde_sspp_cfg)).wrapping_offset((i) as isize))) as *mut sde_sspp_cfg)) as *const sde_sspp_cfg))) as i32)) != 0) && ((((sde_is_custom_client()) as i32)) != 0)) {
                        priority = (((*(((*((((&raw mut (*(catalog)).sspp)) as *mut sde_sspp_cfg)).wrapping_offset((i) as isize))).sblk)).smart_dma_priority) as i32);
                        (*((((&raw mut (sspp_id))) as *mut u32)).wrapping_offset((((priority).wrapping_sub((1 as i32)))) as isize)) = ((*((((&raw mut (*(catalog)).sspp)) as *mut sde_sspp_cfg)).wrapping_offset((i) as isize))).id;
                        (*((((&raw mut (master_plane_id))) as *mut u32)).wrapping_offset((((priority).wrapping_sub((1 as i32)))) as isize)) = ((*(plane)).base).id;
                        { let __old = num_virt_planes; let __nv = (__old).wrapping_add(1); num_virt_planes = __nv; __old };
                    }
                }
            }
            {
                i = (0 as i32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < (num_virt_planes))) { break '__kf_loop_3; }
                    plane = sde_plane_init(dev, (*((((&raw mut (sspp_id))) as *mut u32)).wrapping_offset((i) as isize)), ((0 as i32)) != 0, (((((1 as u64)) << ((max_crtc_count) as u32))).wrapping_sub((((1 as i32)) as u64))), (*((((&raw mut (master_plane_id))) as *mut u32)).wrapping_offset((i) as isize)));
                    if __kforge_is_err(((plane) as *const core::ffi::c_void)) {
                        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]sde_plane for virtual SSPP init failed\n\0".as_ptr()) as *const u8), ((b"_sde_kms_drm_obj_init\0".as_ptr()) as *const u8), (2700 as i32)) };
                        ret = ((__kforge_ptr_err(((plane) as *const core::ffi::c_void))) as i32);
                        break '__lbl_fail;
                    }
                    (*((((&raw mut (*(r#priv)).planes)) as *mut *mut drm_plane)).wrapping_offset(({ let __lp = ((&raw mut (*(r#priv)).num_planes)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = plane;
                }
            }
            max_crtc_count = { let mut __UNIQUE_ID_x__847: i32 = max_crtc_count;
let mut __UNIQUE_ID_y__848: i32 = primary_planes_idx;
{
    {
    }
}
(if ((__UNIQUE_ID_x__847) < (__UNIQUE_ID_y__848)) { __UNIQUE_ID_x__847 } else { __UNIQUE_ID_y__848 }) };
            {
                i = (0 as i32);
                let mut __kf_first_4: bool = true;
                '__kf_loop_4: loop {
                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (max_crtc_count))) { break '__kf_loop_4; }
                    crtc = sde_crtc_init(dev, (*((((&raw mut (primary_planes))) as *mut *mut drm_plane)).wrapping_offset((i) as isize)));
                    if __kforge_is_err(((crtc) as *const core::ffi::c_void)) {
                        ret = ((__kforge_ptr_err(((crtc) as *const core::ffi::c_void))) as i32);
                        break '__lbl_fail;
                    }
                    (*((((&raw mut (*(r#priv)).crtcs)) as *mut *mut drm_crtc)).wrapping_offset(({ let __lp = ((&raw mut (*(r#priv)).num_crtcs)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = crtc;
                }
            }
            if sde_is_custom_client() {
                {
                    i = (0 as i32);
                    let mut __kf_first_5: bool = true;
                    '__kf_loop_5: loop {
                        if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as u32)) < ((*(r#priv)).num_planes))) { break '__kf_loop_5; }
                        (*((*((((&raw mut (*(r#priv)).planes)) as *mut *mut drm_plane)).wrapping_offset((i) as isize)))).possible_crtcs = (((((((1 as i32)) << (((*(r#priv)).num_crtcs) as u32))).wrapping_sub((1 as i32)))) as u32);
                    }
                }
            }
            {
                i = (0 as i32);
                let mut __kf_first_6: bool = true;
                '__kf_loop_6: loop {
                    if __kf_first_6 { __kf_first_6 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < ((*(r#priv)).num_encoders))) { break '__kf_loop_6; }
                    (*((*((((&raw mut (*(r#priv)).encoders)) as *mut *mut drm_encoder)).wrapping_offset((i) as isize)))).possible_crtcs = (((((((1 as i32)) << (((*(r#priv)).num_crtcs) as u32))).wrapping_sub((1 as i32)))) as u32);
                    if (((*(catalog)).max_cwb) > ((0 as u32))) {
                        (*((*((((&raw mut (*(r#priv)).encoders)) as *mut *mut drm_encoder)).wrapping_offset((i) as isize)))).possible_clones = sde_encoder_get_clones((*((((&raw mut (*(r#priv)).encoders)) as *mut *mut drm_encoder)).wrapping_offset((i) as isize)));
                    }
                }
            }
            return (0 as i32);
        } // label: fail
        _sde_kms_drm_obj_destroy(sde_kms);
    } // label: fail_irq
    sde_core_irq_domain_fini(sde_kms);
    return ret;
    0 as i32
}

// source line 2747
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_kms_timeline_status(mut dev: *mut drm_device) {
    let mut crtc: *mut drm_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    let mut conn: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut conn_iter: drm_connector_list_iter = core::mem::zeroed::<drm_connector_list_iter>();
    if (!(!(dev).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid drm device node\n\0".as_ptr()) as *const u8), ((b"sde_kms_timeline_status\0".as_ptr()) as *const u8), (2754 as i32)) };
        return;
    }
    {
        crtc = { {
}
((((((((*((((&raw mut ((*(dev)).mode_config).crtc_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_crtc) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut drm_crtc = { {
}
(((((((((*(crtc)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_crtc) }; crtc = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(crtc)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*(dev)).mode_config).crtc_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            sde_crtc_timeline_status(crtc);
        }
    }
    if mutex_is_locked((((&raw mut ((*(dev)).mode_config).mutex)) as *mut mutex)) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]dumping conn_timeline without mode_config lock\n\0".as_ptr()) as *const u8), ((b"sde_kms_timeline_status\0".as_ptr()) as *const u8), (2765 as i32)) };
        drm_connector_list_iter_begin(dev, (((&raw mut (conn_iter))) as *mut drm_connector_list_iter));
        '__kf_loop_2: while !({ let __v: *mut drm_connector = drm_connector_list_iter_next((((&raw mut (conn_iter))) as *mut drm_connector_list_iter)); conn = __v; __v }).is_null() {
            sde_conn_timeline_status(conn);
        }
        drm_connector_list_iter_end((((&raw mut (conn_iter))) as *mut drm_connector_list_iter));
        return;
    }
    mutex_lock((((&raw mut ((*(dev)).mode_config).mutex)) as *mut mutex));
    drm_connector_list_iter_begin(dev, (((&raw mut (conn_iter))) as *mut drm_connector_list_iter));
    '__kf_loop_3: while !({ let __v: *mut drm_connector = drm_connector_list_iter_next((((&raw mut (conn_iter))) as *mut drm_connector_list_iter)); conn = __v; __v }).is_null() {
        sde_conn_timeline_status(conn);
    }
    drm_connector_list_iter_end((((&raw mut (conn_iter))) as *mut drm_connector_list_iter));
    mutex_unlock((((&raw mut ((*(dev)).mode_config).mutex)) as *mut mutex));
}

// source line 2781
unsafe extern "C" fn sde_kms_postinit(mut kms: *mut msm_kms) -> i32 {
    let mut sde_kms: *mut sde_kms = { {
}
(((((((kms) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_kms) };
    let mut dev: *mut drm_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_device);
    let mut crtc: *mut drm_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    let mut conn: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut conn_iter: drm_connector_list_iter = core::mem::zeroed::<drm_connector_list_iter>();
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    if (((((((!(!(sde_kms).is_null()))) || ((!(!((*(sde_kms)).dev).is_null()))))) || ((!(!((*((*(sde_kms)).dev)).dev).is_null()))))) || ((!(!((*((*(sde_kms)).dev)).dev_private).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid sde_kms\n\0".as_ptr()) as *const u8), ((b"sde_kms_postinit\0".as_ptr()) as *const u8), (2793 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    dev = (*(sde_kms)).dev;
    r#priv = (((*((*(sde_kms)).dev)).dev_private) as *mut msm_drm_private);
    sde_kms_handle_power_event((((8 as i32)) as u32), ((sde_kms) as *mut core::ffi::c_void));
    (*(sde_kms)).power_event = sde_power_handle_register_event((((&raw mut (*(r#priv)).phandle)) as *mut sde_power_handle), (((9 as i32)) as u32), Some(sde_kms_handle_power_event), ((sde_kms) as *mut core::ffi::c_void), ((b"kms\0".as_ptr()) as *mut u8));
    if (((*(sde_kms)).splash_data).num_splash_displays) != 0 {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"Skipping MDP Resources disable\n\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
    } else {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
                sde_power_data_bus_set_quota((((&raw mut (*(r#priv)).phandle)) as *mut sde_power_handle), ((i) as u32), (0 as u64), (((400000000 as i32)) as u64));
            }
        }
        sde_cesta_splash_release((((*((*((*(sde_kms)).dev)).primary)).index) as u32));
        pm_runtime_put_sync((*((*(sde_kms)).dev)).dev);
    }
    rc = _sde_debugfs_init(sde_kms);
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]sde_debugfs init failed: %d\n\0".as_ptr()) as *const u8), ((b"sde_kms_postinit\0".as_ptr()) as *const u8), (2824 as i32), rc) };
    }
    {
        crtc = { {
}
((((((((*((((&raw mut ((*(dev)).mode_config).crtc_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_crtc) };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut drm_crtc = { {
}
(((((((((*(crtc)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_crtc) }; crtc = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(crtc)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*(dev)).mode_config).crtc_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
            sde_crtc_post_init(dev, crtc);
        }
    }
    drm_connector_list_iter_begin(dev, (((&raw mut (conn_iter))) as *mut drm_connector_list_iter));
    '__kf_loop_3: while !({ let __v: *mut drm_connector = drm_connector_list_iter_next((((&raw mut (conn_iter))) as *mut drm_connector_list_iter)); conn = __v; __v }).is_null() {
        sde_connector_post_init(dev, conn);
    }
    drm_connector_list_iter_end((((&raw mut (conn_iter))) as *mut drm_connector_list_iter));
    return rc;
}

// source line 2837
unsafe extern "C" fn sde_kms_round_pixclk(mut kms: *mut msm_kms, mut rate: u64, mut encoder: *mut drm_encoder) -> i64 {
    return ((rate) as i64);
}

// source line 2843
unsafe extern "C" fn _sde_kms_hw_destroy(mut sde_kms: *mut sde_kms, mut pdev: *mut platform_device) {
    let mut dev: *mut drm_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_device);
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut vm_ops: *mut sde_vm_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_vm_ops);
    let mut i: i32 = 0 as i32;
    if (((!(!(sde_kms).is_null()))) || ((!(!(pdev).is_null())))) {
        return;
    }
    dev = (*(sde_kms)).dev;
    if (!(!(dev).is_null())) {
        return;
    }
    r#priv = (((*(dev)).dev_private) as *mut msm_drm_private);
    if (!(!(r#priv).is_null())) {
        return;
    }
    if (*(sde_kms)).genpd_init {
        (*(sde_kms)).genpd_init = ((0 as i32)) != 0;
        pm_genpd_remove((((&raw mut (*(sde_kms)).genpd)) as *mut generic_pm_domain));
        of_genpd_del_provider(((*(pdev)).dev).of_node);
    }
    vm_ops = sde_vm_get_ops(sde_kms);
    if ((!(vm_ops).is_null()) && (((*(vm_ops)).vm_deinit).is_some())) {
        (((*(vm_ops)).vm_deinit).unwrap_unchecked())(sde_kms, vm_ops);
    }
    if !((*(sde_kms)).hw_intr).is_null() {
        sde_hw_intr_destroy((*(sde_kms)).hw_intr);
    }
    (*(sde_kms)).hw_intr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_intr);
    if !((*(sde_kms)).power_event).is_null() {
        sde_power_handle_unregister_event((((&raw mut (*(r#priv)).phandle)) as *mut sde_power_handle), (*(sde_kms)).power_event);
    }
    _sde_kms_release_displays(sde_kms);
    _sde_kms_unmap_all_splash_regions(sde_kms);
    if !((*(sde_kms)).catalog).is_null() {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*((*(sde_kms)).catalog)).vbif_count))) { break '__kf_loop_1; }
                let mut vbif_idx: u32 = ((*((((&raw mut (*((*(sde_kms)).catalog)).vbif)) as *mut sde_vbif_cfg)).wrapping_offset((i) as isize))).id;
                if ((((vbif_idx) < ((((2 as i32)) as u32)))) && (!((*((((&raw mut (*(sde_kms)).hw_vbif)) as *mut *mut sde_hw_vbif)).wrapping_offset((vbif_idx) as isize))).is_null())) {
                    sde_hw_vbif_destroy((*((((&raw mut (*(sde_kms)).hw_vbif)) as *mut *mut sde_hw_vbif)).wrapping_offset((vbif_idx) as isize)));
                }
            }
        }
    }
    if (*(sde_kms)).rm_init {
        sde_rm_destroy((((&raw mut (*(sde_kms)).rm)) as *mut sde_rm));
    }
    (*(sde_kms)).rm_init = ((0 as i32)) != 0;
    if !((*(sde_kms)).catalog).is_null() {
        sde_hw_catalog_deinit((*(sde_kms)).catalog);
    }
    (*(sde_kms)).catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_mdss_cfg);
    if !((*(sde_kms)).sid).is_null() {
        msm_iounmap(pdev, (*(sde_kms)).sid);
    }
    (*(sde_kms)).sid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if !((*(sde_kms)).hw_sw_fuse).is_null() {
        sde_hw_sw_fuse_destroy((*(sde_kms)).hw_sw_fuse);
    }
    (*(sde_kms)).hw_sw_fuse = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_sw_fuse);
    if !((*(sde_kms)).sw_fuse).is_null() {
        msm_iounmap(pdev, (*(sde_kms)).sw_fuse);
    }
    (*(sde_kms)).sw_fuse = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if !((*(sde_kms)).reg_dma).is_null() {
        msm_iounmap(pdev, (*(sde_kms)).reg_dma);
    }
    (*(sde_kms)).reg_dma = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if !((*((((&raw mut (*(sde_kms)).vbif)) as *mut *mut core::ffi::c_void)).wrapping_offset(((1 as i32)) as isize))).is_null() {
        msm_iounmap(pdev, (*((((&raw mut (*(sde_kms)).vbif)) as *mut *mut core::ffi::c_void)).wrapping_offset(((1 as i32)) as isize)));
    }
    (*((((&raw mut (*(sde_kms)).vbif)) as *mut *mut core::ffi::c_void)).wrapping_offset(((1 as i32)) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if !((*((((&raw mut (*(sde_kms)).vbif)) as *mut *mut core::ffi::c_void)).wrapping_offset(((0 as i32)) as isize))).is_null() {
        msm_iounmap(pdev, (*((((&raw mut (*(sde_kms)).vbif)) as *mut *mut core::ffi::c_void)).wrapping_offset(((0 as i32)) as isize)));
    }
    (*((((&raw mut (*(sde_kms)).vbif)) as *mut *mut core::ffi::c_void)).wrapping_offset(((0 as i32)) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if !((*(sde_kms)).mmio).is_null() {
        msm_iounmap(pdev, (*(sde_kms)).mmio);
    }
    (*(sde_kms)).mmio = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if !((*((*(sde_kms)).dev)).primary).is_null() {
        sde_reg_dma_deinit((((*((*((*(sde_kms)).dev)).primary)).index) as u32));
    }
    _sde_kms_mmu_destroy(sde_kms);
}

// source line 2935
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_kms_mmu_detach(mut sde_kms: *mut sde_kms, mut secure_only: bool) -> i32 {
    let mut i: i32 = 0 as i32;
    if (!(!(sde_kms).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            let mut mmu: *mut msm_mmu = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_mmu);
            let mut aspace: *mut msm_gem_address_space = (*((((&raw mut (*(sde_kms)).aspace)) as *mut *mut msm_gem_address_space)).wrapping_offset((i) as isize));
            if (!(!(aspace).is_null())) {
                continue '__kf_loop_1;
            }
            mmu = (*((*((((&raw mut (*(sde_kms)).aspace)) as *mut *mut msm_gem_address_space)).wrapping_offset((i) as isize)))).mmu;
            if (((((secure_only) as i32)) != 0) && ((!((((*((*((*(aspace)).mmu)).funcs)).is_domain_secure).unwrap_unchecked())(mmu))))) {
                continue '__kf_loop_1;
            }
            msm_gem_aspace_domain_attach_detach_update(aspace, ((1 as i32)) != 0);
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"Detaching domain:%d\n\0".as_ptr()) as *const u8), i);
                } else {
                    (0 as i32);
                }
            }
            (((*((*((*(aspace)).mmu)).funcs)).detach).unwrap_unchecked())(mmu, (((((((&raw mut (iommu_ports))) as *const *const u8)) as *mut *const u8)) as *const *const u8), (((1 as u64)) as i32));
            (*(aspace)).domain_attached = ((0 as i32)) != 0;
        }
    }
    return (0 as i32);
}

// source line 2968
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_kms_mmu_attach(mut sde_kms: *mut sde_kms, mut secure_only: bool) -> i32 {
    let mut i: i32 = 0 as i32;
    if (!(!(sde_kms).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            let mut mmu: *mut msm_mmu = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_mmu);
            let mut aspace: *mut msm_gem_address_space = (*((((&raw mut (*(sde_kms)).aspace)) as *mut *mut msm_gem_address_space)).wrapping_offset((i) as isize));
            if (!(!(aspace).is_null())) {
                continue '__kf_loop_1;
            }
            mmu = (*((*((((&raw mut (*(sde_kms)).aspace)) as *mut *mut msm_gem_address_space)).wrapping_offset((i) as isize)))).mmu;
            if (((((secure_only) as i32)) != 0) && ((!((((*((*((*(aspace)).mmu)).funcs)).is_domain_secure).unwrap_unchecked())(mmu))))) {
                continue '__kf_loop_1;
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"Attaching domain:%d\n\0".as_ptr()) as *const u8), i);
                } else {
                    (0 as i32);
                }
            }
            (((*((*((*(aspace)).mmu)).funcs)).attach).unwrap_unchecked())(mmu, (((((((&raw mut (iommu_ports))) as *const *const u8)) as *mut *const u8)) as *const *const u8), (((1 as u64)) as i32));
            (*(aspace)).domain_attached = ((1 as i32)) != 0;
            msm_gem_aspace_domain_attach_detach_update(aspace, ((0 as i32)) != 0);
        }
    }
    return (0 as i32);
}

// source line 2999
unsafe extern "C" fn sde_kms_destroy(mut kms: *mut msm_kms) {
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut dev: *mut drm_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_device);
    if (!(!(kms).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid kms\n\0".as_ptr()) as *const u8), ((b"sde_kms_destroy\0".as_ptr()) as *const u8), (3005 as i32)) };
        return;
    }
    sde_kms = { {
}
(((((((kms) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_kms) };
    dev = (*(sde_kms)).dev;
    if (((!(!(dev).is_null()))) || ((!(!((*(dev)).dev).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid device\n\0".as_ptr()) as *const u8), ((b"sde_kms_destroy\0".as_ptr()) as *const u8), (3012 as i32)) };
        return;
    }
    _sde_kms_hw_destroy(sde_kms, { {
}
((((((((*(dev)).dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) });
    kfree(((sde_kms) as *const core::ffi::c_void));
}

// source line 3020
unsafe extern "C" fn sde_kms_helper_clear_dim_layers(mut state: *mut drm_atomic_commit, mut crtc: *mut drm_crtc) {
    let mut crtc_state: *mut drm_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc_state);
    let mut c_state: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    if (((!(!(state).is_null()))) || ((!(!(crtc).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid params\n\0".as_ptr()) as *const u8), ((b"sde_kms_helper_clear_dim_layers\0".as_ptr()) as *const u8), (3026 as i32)) };
        return;
    }
    crtc_state = drm_atomic_get_new_crtc_state(((state) as *const drm_atomic_commit), crtc);
    c_state = { {
}
(((((((crtc_state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    _sde_crtc_clear_dim_layers_v1(crtc_state);
    set_bit((((1 as i32)) as i64), (((((&raw mut (*(c_state)).dirty)) as *mut u64)) as *mut u64));
}

// source line 3037
unsafe extern "C" fn sde_kms_set_crtc_for_conn(mut dev: *mut drm_device, mut enc: *mut drm_encoder, mut state: *mut drm_atomic_commit) -> i32 {
    let mut conn: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut tmp_conn: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut conn_iter: drm_connector_list_iter = core::mem::zeroed::<drm_connector_list_iter>();
    let mut crtc_state: *mut drm_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc_state);
    let mut conn_state: *mut drm_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector_state);
    let mut ret: i32 = (0 as i32);
    drm_connector_list_iter_begin(dev, (((&raw mut (conn_iter))) as *mut drm_connector_list_iter));
    '__kf_loop_1: while !({ let __v: *mut drm_connector = drm_connector_list_iter_next((((&raw mut (conn_iter))) as *mut drm_connector_list_iter)); tmp_conn = __v; __v }).is_null() {
        if ((enc) == ((*((*(tmp_conn)).state)).best_encoder)) {
            conn = tmp_conn;
            break '__kf_loop_1;
        }
    }
    drm_connector_list_iter_end((((&raw mut (conn_iter))) as *mut drm_connector_list_iter));
    if (((!(!(conn).is_null()))) || ((!(!((*(enc)).crtc).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid params for enc:%d\n\0".as_ptr()) as *const u8), ((b"sde_kms_set_crtc_for_conn\0".as_ptr()) as *const u8), (3057 as i32), (if !(enc).is_null() { ((*(enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return ((22 as i32)).wrapping_neg();
    }
    crtc_state = drm_atomic_get_crtc_state(state, (*(enc)).crtc);
    if __kforge_is_err(((crtc_state) as *const core::ffi::c_void)) {
        ret = ((__kforge_ptr_err(((crtc_state) as *const core::ffi::c_void))) as i32);
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]error %d getting crtc %d state\n\0".as_ptr()) as *const u8), ((b"sde_kms_set_crtc_for_conn\0".as_ptr()) as *const u8), (3065 as i32), ret, (if !((*(enc)).crtc).is_null() { ((*((*(enc)).crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return ret;
    }
    conn_state = drm_atomic_get_connector_state(state, conn);
    if __kforge_is_err(((conn_state) as *const core::ffi::c_void)) {
        ret = ((__kforge_ptr_err(((conn_state) as *const core::ffi::c_void))) as i32);
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]error %d getting connector %d state\n\0".as_ptr()) as *const u8), ((b"sde_kms_set_crtc_for_conn\0".as_ptr()) as *const u8), (3073 as i32), ret, (if !(conn).is_null() { ((*(conn)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return ret;
    }
    sde_crtc_force_async_mode(enc, crtc_state);
    (*(crtc_state)).active = ((1 as i32)) != 0;
    (*(crtc_state)).enable = ((1 as i32)) != 0;
    ret = drm_atomic_set_crtc_for_connector(conn_state, (*(enc)).crtc);
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]error %d setting the crtc\n\0".as_ptr()) as *const u8), ((b"sde_kms_set_crtc_for_conn\0".as_ptr()) as *const u8), (3082 as i32), ret) };
    }
    return ret;
}

// source line 3087
unsafe extern "C" fn _sde_kms_plane_force_remove(mut plane: *mut drm_plane, mut state: *mut drm_atomic_commit) {
    let mut plane_state: *mut drm_plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_plane_state);
    let mut ret: i32 = (0 as i32);
    plane_state = drm_atomic_get_plane_state(state, plane);
    if __kforge_is_err(((plane_state) as *const core::ffi::c_void)) {
        ret = ((__kforge_ptr_err(((plane_state) as *const core::ffi::c_void))) as i32);
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]error %d getting plane %d state\n\0".as_ptr()) as *const u8), ((b"_sde_kms_plane_force_remove\0".as_ptr()) as *const u8), (3097 as i32), ret, ((*(plane)).base).id) };
        return;
    }
    (*(plane)).old_fb = (*(plane)).fb;
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"disabling plane %d\n\0".as_ptr()) as *const u8), ((*(plane)).base).id);
        } else {
            (0 as i32);
        }
    }
    ret = drm_atomic_set_crtc_for_plane(plane_state, (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc));
    if ((ret) != ((0 as i32))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]error %d disabling plane %d\n\0".as_ptr()) as *const u8), ((b"_sde_kms_plane_force_remove\0".as_ptr()) as *const u8), (3108 as i32), ret, ((*(plane)).base).id) };
    }
    drm_atomic_set_fb_for_plane(plane_state, (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_framebuffer));
}

// source line 3113
unsafe extern "C" fn _sde_kms_connector_add_refcount(mut sde_kms: *mut sde_kms, mut state: *mut drm_atomic_commit) -> i32 {
    let mut dev: *mut drm_device = (*(sde_kms)).dev;
    let mut conn: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut conn_state: *mut drm_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector_state);
    let mut conn_iter: drm_connector_list_iter = core::mem::zeroed::<drm_connector_list_iter>();
    let mut c_state: *mut sde_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector_state);
    let mut ret: i32 = (0 as i32);
    drm_connector_list_iter_begin(dev, (((&raw mut (conn_iter))) as *mut drm_connector_list_iter));
    '__kf_loop_1: while !({ let __v: *mut drm_connector = drm_connector_list_iter_next((((&raw mut (conn_iter))) as *mut drm_connector_list_iter)); conn = __v; __v }).is_null() {
        conn_state = drm_atomic_get_connector_state(state, conn);
        if __kforge_is_err(((conn_state) as *const core::ffi::c_void)) {
            ret = ((__kforge_ptr_err(((conn_state) as *const core::ffi::c_void))) as i32);
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]error %d getting connector %d state\n\0".as_ptr()) as *const u8), ((b"_sde_kms_connector_add_refcount\0".as_ptr()) as *const u8), (3133 as i32), ret, (if !(conn).is_null() { ((*(conn)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
            return ret;
        }
        c_state = { {
}
(((((((conn_state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) };
        if !((*(c_state)).out_fb).is_null() {
            drm_framebuffer_put((*(c_state)).out_fb);
        }
    }
    drm_connector_list_iter_end((((&raw mut (conn_iter))) as *mut drm_connector_list_iter));
    return ret;
}

// source line 3145
unsafe extern "C" fn _sde_kms_remove_fbs(mut sde_kms: *mut sde_kms, mut file: *mut drm_file, mut state: *mut drm_atomic_commit) -> i32 {
    let mut dev: *mut drm_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_device);
    let mut fb: *mut drm_framebuffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_framebuffer);
    let mut tfb: *mut drm_framebuffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_framebuffer);
    let mut fbs: list_head = core::mem::zeroed::<list_head>();
    let mut plane: *mut drm_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_plane);
    let mut crtc: *mut drm_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    let mut crtc_mask: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut drm_enc: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    '__lbl_end: {
        '__lbl_error: {
            dev = (*(sde_kms)).dev;
            crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
            crtc_mask = (0 as u32);
            ret = (0 as i32);
            INIT_LIST_HEAD((((&raw mut (fbs))) as *mut list_head));
            {
                { { let __v: *mut drm_framebuffer = { {
}
((((((((*((((&raw mut (*(file)).fbs)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_framebuffer) }; fb = __v; __v }; { let __v: *mut drm_framebuffer = { {
}
(((((((((*(fb)).filp_head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_framebuffer) }; tfb = __v; __v } };
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut drm_framebuffer = tfb; fb = __v; __v }; { let __v: *mut drm_framebuffer = { {
}
(((((((((*(tfb)).filp_head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_framebuffer) }; tfb = __v; __v } }; }
                    if !((!((list_is_head((((((&raw mut (*(fb)).filp_head)) as *mut list_head)) as *const list_head), (((((&raw mut (*(file)).fbs)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                    if ((drm_framebuffer_read_refcount(((fb) as *const drm_framebuffer))) > ((((1 as i32)) as u32))) {
                        list_move_tail((((&raw mut (*(fb)).filp_head)) as *mut list_head), (((&raw mut (fbs))) as *mut list_head));
                        {
                            plane = { {
}
((((((((*((((&raw mut ((*(dev)).mode_config).plane_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_plane) };
                            let mut __kf_first_2: bool = true;
                            '__kf_loop_2: loop {
                                if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut drm_plane = { {
}
(((((((((*(plane)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_plane) }; plane = __v; __v }; }
                                if !((!((list_is_head((((((&raw mut (*(plane)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*(dev)).mode_config).plane_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                                if ((!((*(plane)).state).is_null()) && ((((*((*(plane)).state)).fb) == (fb)))) {
                                    if !((*((*(plane)).state)).crtc).is_null() {
                                        { let __old = crtc_mask; let __nv = (__old | (drm_crtc_mask((((*((*(plane)).state)).crtc) as *const drm_crtc)))); crtc_mask = __nv; __nv };
                                    }
                                    _sde_kms_plane_force_remove(plane, state);
                                }
                            }
                        }
                    } else {
                        list_del_init((((&raw mut (*(fb)).filp_head)) as *mut list_head));
                        drm_framebuffer_put(fb);
                    }
                }
            }
            if (list_empty((((((&raw mut (fbs))) as *mut list_head)) as *const list_head))) != 0 {
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"skip commit as no fb(s)\n\0".as_ptr()) as *const u8));
                    } else {
                        (0 as i32);
                    }
                }
                if (((((*(sde_kms)).dsi_display_count) as u32)) == (((*(sde_kms)).splash_data).num_splash_displays)) {
                    _sde_kms_connector_add_refcount(sde_kms, state);
                }
                return (0 as i32);
            }
            {
                crtc = { {
}
((((((((*((((&raw mut ((*(dev)).mode_config).crtc_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_crtc) };
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __v: *mut drm_crtc = { {
}
(((((((((*(crtc)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_crtc) }; crtc = __v; __v }; }
                    if !((!((list_is_head((((((&raw mut (*(crtc)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*(dev)).mode_config).crtc_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_3; }
                    if (((((crtc_mask) & (drm_crtc_mask(((crtc) as *const drm_crtc))))) != 0) && (((((*((*(crtc)).state)).active) as i32)) != 0)) {
                        {
                            drm_enc = { {
}
((((((((*((((&raw mut ((*((*(crtc)).dev)).mode_config).encoder_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) };
                            let mut __kf_first_4: bool = true;
                            '__kf_loop_4: loop {
                                if __kf_first_4 { __kf_first_4 = false; } else { { let __v: *mut drm_encoder = { {
}
(((((((((*(drm_enc)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) }; drm_enc = __v; __v }; }
                                if !((!((list_is_head((((((&raw mut (*(drm_enc)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*(crtc)).dev)).mode_config).encoder_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_4; }
                                if (!(((((*((*(crtc)).state)).encoder_mask) & (drm_encoder_mask(((drm_enc) as *const drm_encoder))))) != 0)) {
                                } else {
                                    ret = sde_kms_set_crtc_for_conn(dev, drm_enc, state);
                                    if (ret) != 0 {
                                        break '__lbl_error;
                                    }
                                }
                            }
                        }
                        sde_kms_helper_clear_dim_layers(state, crtc);
                    }
                }
            }
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_kms_remove_fbs\0".as_ptr()) as *const u8), (3196 as i32), ((-1i128) as i32), state, crtc_mask, (3235823343 as u32));
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"null commit after removing all the pipes\n\0".as_ptr()) as *const u8));
                } else {
                    (0 as i32);
                }
            }
            ret = drm_atomic_commit(state);
        } // label: error
        if (ret) != 0 {
            {
                { { let __v: *mut drm_framebuffer = { {
}
((((((((*((((&raw mut (fbs))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_framebuffer) }; fb = __v; __v }; { let __v: *mut drm_framebuffer = { {
}
(((((((((*(fb)).filp_head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_framebuffer) }; tfb = __v; __v } };
                let mut __kf_first_5: bool = true;
                '__kf_loop_5: loop {
                    if __kf_first_5 { __kf_first_5 = false; } else { { { let __v: *mut drm_framebuffer = tfb; fb = __v; __v }; { let __v: *mut drm_framebuffer = { {
}
(((((((((*(tfb)).filp_head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_framebuffer) }; tfb = __v; __v } }; }
                    if !((!((list_is_head((((((&raw mut (*(fb)).filp_head)) as *mut list_head)) as *const list_head), (((((&raw mut (fbs))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_5; }
                    list_move_tail((((&raw mut (*(fb)).filp_head)) as *mut list_head), (((&raw mut (*(file)).fbs)) as *mut list_head));
                }
            }
            if ((((ret) == (((35 as i32)).wrapping_neg()))) || (((ret) == (((512 as i32)).wrapping_neg())))) {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"atomic commit failed in preclose, ret:%d\n\0".as_ptr()) as *const u8), ret);
                } else {
                    (0 as i32);
                }
            } else {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]atomic commit failed in preclose, ret:%d\n\0".as_ptr()) as *const u8), ((b"_sde_kms_remove_fbs\0".as_ptr()) as *const u8), (3212 as i32), ret) };
            }
            break '__lbl_end;
        }
        '__kf_loop_6: while (!((list_empty((((((&raw mut (fbs))) as *mut list_head)) as *const list_head))) != 0)) {
            fb = { {
}
((((((((*((((&raw mut (fbs))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_framebuffer) };
            list_del_init((((&raw mut (*(fb)).filp_head)) as *mut list_head));
            drm_framebuffer_put(fb);
        }
        {
            crtc = { {
}
((((((((*((((&raw mut ((*(dev)).mode_config).crtc_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_crtc) };
            let mut __kf_first_7: bool = true;
            '__kf_loop_7: loop {
                if __kf_first_7 { __kf_first_7 = false; } else { { let __v: *mut drm_crtc = { {
}
(((((((((*(crtc)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_crtc) }; crtc = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(crtc)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*(dev)).mode_config).crtc_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_7; }
                if (((!((ret) != 0))) && ((((crtc_mask) & (drm_crtc_mask(((crtc) as *const drm_crtc))))) != 0)) {
                    sde_kms_cancel_delayed_work(crtc);
                }
            }
        }
    } // label: end
    return ret;
    0 as i32
}

// source line 3232
unsafe extern "C" fn sde_kms_preclose(mut kms: *mut msm_kms, mut file: *mut drm_file) {
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut dev: *mut drm_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_device);
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut i: u32 = 0 as u32;
    let mut state: *mut drm_atomic_commit = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_atomic_commit);
    let mut ctx: drm_modeset_acquire_ctx = core::mem::zeroed::<drm_modeset_acquire_ctx>();
    let mut ret: i32 = 0 as i32;
    let mut __ret_warn_on: i32 = 0 as i32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                sde_kms = { {
}
(((((((kms) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_kms) };
                dev = (*(sde_kms)).dev;
                r#priv = (((*(dev)).dev_private) as *mut msm_drm_private);
                state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_atomic_commit);
                ret = (0 as i32);
                {
                    i = (0 as u32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((*(r#priv)).num_crtcs))) { break '__kf_loop_1; }
                        sde_crtc_complete_flip((*((((&raw mut (*(r#priv)).crtcs)) as *mut *mut drm_crtc)).wrapping_offset((i) as isize)), file);
                    }
                }
                drm_modeset_acquire_init((((&raw mut (ctx))) as *mut drm_modeset_acquire_ctx), (0 as u32));
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: retry
            1 => {
                ret = drm_modeset_lock_all_ctx(dev, (((&raw mut (ctx))) as *mut drm_modeset_acquire_ctx));
                if ((ret) == (((35 as i32)).wrapping_neg())) {
                    drm_modeset_backoff((((&raw mut (ctx))) as *mut drm_modeset_acquire_ctx));
                    __kforge_lbl = 1; continue '__kforge_sm;
                } else {
                    if ({ let mut __ret_warn_on: i32 = (((!((!((ret) != 0))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_drm_c0_sde_kms_18();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
                        __kforge_lbl = 2; continue '__kforge_sm;
                    }
                }
                state = drm_atomic_commit_alloc(dev);
                if (!(!(state).is_null())) {
                    ret = ((12 as i32)).wrapping_neg();
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                (*(state)).acquire_ctx = (((&raw mut (ctx))) as *mut drm_modeset_acquire_ctx);
                {
                    i = (0 as u32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((((5 as i32)) as u32)))) { break '__kf_loop_2; }
                        ret = _sde_kms_remove_fbs(sde_kms, file, state);
                        if ((((ret) != (((35 as i32)).wrapping_neg()))) && (((ret) != (((512 as i32)).wrapping_neg())))) {
                            break '__kf_loop_2;
                        }
                        drm_atomic_commit_clear(state);
                        drm_modeset_backoff((((&raw mut (ctx))) as *mut drm_modeset_acquire_ctx));
                    }
                }
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: end
            2 => {
                if !(state).is_null() {
                    drm_atomic_commit_put(state);
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"sde preclose done, ret:%d\n\0".as_ptr()) as *const u8), ret);
                    } else {
                        (0 as i32);
                    }
                }
                drm_modeset_drop_locks((((&raw mut (ctx))) as *mut drm_modeset_acquire_ctx));
                drm_modeset_acquire_fini((((&raw mut (ctx))) as *mut drm_modeset_acquire_ctx));
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
}

// source line 3281
unsafe extern "C" fn _sde_kms_helper_reset_custom_properties(mut sde_kms: *mut sde_kms, mut state: *mut drm_atomic_commit) -> i32 {
    let mut dev: *mut drm_device = (*(sde_kms)).dev;
    let mut plane: *mut drm_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_plane);
    let mut plane_state: *mut drm_plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_plane_state);
    let mut crtc: *mut drm_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    let mut crtc_state: *mut drm_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc_state);
    let mut conn: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut conn_state: *mut drm_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector_state);
    let mut conn_iter: drm_connector_list_iter = core::mem::zeroed::<drm_connector_list_iter>();
    let mut ret: i32 = (0 as i32);
    {
        plane = { {
}
((((((((*((((&raw mut ((*(dev)).mode_config).plane_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_plane) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut drm_plane = { {
}
(((((((((*(plane)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_plane) }; plane = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(plane)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*(dev)).mode_config).plane_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            plane_state = drm_atomic_get_plane_state(state, plane);
            if __kforge_is_err(((plane_state) as *const core::ffi::c_void)) {
                ret = ((__kforge_ptr_err(((plane_state) as *const core::ffi::c_void))) as i32);
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]error %d getting plane %d state\n\0".as_ptr()) as *const u8), ((b"_sde_kms_helper_reset_custom_properties\0".as_ptr()) as *const u8), (3299 as i32), ret, (if !(plane).is_null() { ((*(plane)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
                return ret;
            }
            ret = sde_plane_helper_reset_custom_properties(plane, plane_state);
            if (ret) != 0 {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]error %d resetting plane props %d\n\0".as_ptr()) as *const u8), ((b"_sde_kms_helper_reset_custom_properties\0".as_ptr()) as *const u8), (3307 as i32), ret, (if !(plane).is_null() { ((*(plane)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
                return ret;
            }
        }
    }
    {
        crtc = { {
}
((((((((*((((&raw mut ((*(dev)).mode_config).crtc_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_crtc) };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut drm_crtc = { {
}
(((((((((*(crtc)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_crtc) }; crtc = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(crtc)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*(dev)).mode_config).crtc_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
            crtc_state = drm_atomic_get_crtc_state(state, crtc);
            if __kforge_is_err(((crtc_state) as *const core::ffi::c_void)) {
                ret = ((__kforge_ptr_err(((crtc_state) as *const core::ffi::c_void))) as i32);
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]error %d getting crtc %d state\n\0".as_ptr()) as *const u8), ((b"_sde_kms_helper_reset_custom_properties\0".as_ptr()) as *const u8), (3316 as i32), ret, (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
                return ret;
            }
            ret = sde_crtc_helper_reset_custom_properties(crtc, crtc_state);
            if (ret) != 0 {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]error %d resetting crtc props %d\n\0".as_ptr()) as *const u8), ((b"_sde_kms_helper_reset_custom_properties\0".as_ptr()) as *const u8), (3323 as i32), ret, (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
                return ret;
            }
        }
    }
    drm_connector_list_iter_begin(dev, (((&raw mut (conn_iter))) as *mut drm_connector_list_iter));
    '__kf_loop_3: while !({ let __v: *mut drm_connector = drm_connector_list_iter_next((((&raw mut (conn_iter))) as *mut drm_connector_list_iter)); conn = __v; __v }).is_null() {
        conn_state = drm_atomic_get_connector_state(state, conn);
        if __kforge_is_err(((conn_state) as *const core::ffi::c_void)) {
            ret = ((__kforge_ptr_err(((conn_state) as *const core::ffi::c_void))) as i32);
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]error %d getting connector %d state\n\0".as_ptr()) as *const u8), ((b"_sde_kms_helper_reset_custom_properties\0".as_ptr()) as *const u8), (3334 as i32), ret, (if !(conn).is_null() { ((*(conn)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
            return ret;
        }
        ret = sde_connector_helper_reset_custom_properties(conn, conn_state);
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]error %d resetting connector props %d\n\0".as_ptr()) as *const u8), ((b"_sde_kms_helper_reset_custom_properties\0".as_ptr()) as *const u8), (3342 as i32), ret, (if !(conn).is_null() { ((*(conn)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
            return ret;
        }
    }
    drm_connector_list_iter_end((((&raw mut (conn_iter))) as *mut drm_connector_list_iter));
    return ret;
}

// source line 3351
unsafe extern "C" fn sde_kms_lastclose(mut kms: *mut msm_kms) {
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut dev: *mut drm_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_device);
    let mut state: *mut drm_atomic_commit = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_atomic_commit);
    let mut ctx: drm_modeset_acquire_ctx = core::mem::zeroed::<drm_modeset_acquire_ctx>();
    let mut ret: i32 = 0 as i32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                if (!(!(kms).is_null())) {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid argument\n\0".as_ptr()) as *const u8), ((b"sde_kms_lastclose\0".as_ptr()) as *const u8), (3360 as i32)) };
                    return;
                }
                sde_kms = { {
}
(((((((kms) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_kms) };
                dev = (*(sde_kms)).dev;
                drm_modeset_acquire_init((((&raw mut (ctx))) as *mut drm_modeset_acquire_ctx), (0 as u32));
                state = drm_atomic_commit_alloc(dev);
                if (!(!(state).is_null())) {
                    ret = ((12 as i32)).wrapping_neg();
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                (*(state)).acquire_ctx = (((&raw mut (ctx))) as *mut drm_modeset_acquire_ctx);
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_kms_lastclose\0".as_ptr()) as *const u8), (3376 as i32), ((-1i128) as i32), (4369 as i32), (3235823343 as u32));
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: retry
            1 => {
                ret = drm_modeset_lock_all_ctx(dev, (((&raw mut (ctx))) as *mut drm_modeset_acquire_ctx));
                if (ret) != 0 {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                ret = _sde_kms_helper_reset_custom_properties(sde_kms, state);
                if (ret) != 0 {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                ret = drm_atomic_commit(state);
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: out_state
            2 => {
                if ((ret) == (((35 as i32)).wrapping_neg())) {
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                drm_atomic_commit_put(state);
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: out_ctx
            3 => {
                drm_modeset_drop_locks((((&raw mut (ctx))) as *mut drm_modeset_acquire_ctx));
                drm_modeset_acquire_fini((((&raw mut (ctx))) as *mut drm_modeset_acquire_ctx));
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]kms lastclose failed: %d\n\0".as_ptr()) as *const u8), ((b"sde_kms_lastclose\0".as_ptr()) as *const u8), (3398 as i32), ret) };
                }
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_kms_lastclose\0".as_ptr()) as *const u8), (3400 as i32), ((-1i128) as i32), ret, (8738 as i32), (3235823343 as u32));
                return;
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: backoff
            4 => {
                drm_atomic_commit_clear(state);
                drm_modeset_backoff((((&raw mut (ctx))) as *mut drm_modeset_acquire_ctx));
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_kms_lastclose\0".as_ptr()) as *const u8), (3407 as i32), ((-1i128) as i32), ret, (13107 as i32), (3235823343 as u32));
                __kforge_lbl = 1; continue '__kforge_sm;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
}

// source line 3411
unsafe extern "C" fn _sde_kms_validate_vm_request(mut state: *mut drm_atomic_commit, mut sde_kms: *mut sde_kms, mut vm_req: u32, mut vm_owns_hw: bool) -> i32 {
    let mut crtc: *mut drm_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    let mut active_crtc: *mut drm_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    let mut global_active_crtc: *mut drm_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    let mut new_cstate: *mut drm_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc_state);
    let mut old_cstate: *mut drm_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc_state);
    let mut active_cstate: *mut drm_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc_state);
    let mut encoder: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    let mut connector: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut new_connstate: *mut drm_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector_state);
    let mut vm_ops: *mut sde_vm_ops = sde_vm_get_ops(sde_kms);
    let mut catalog: *mut sde_mdss_cfg = (*(sde_kms)).catalog;
    let mut sde_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut dsi_display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut i: u32 = 0 as u32;
    let mut commit_crtc_cnt: u32 = (0 as u32);
    let mut global_crtc_cnt: u32 = (0 as u32);
    let mut crtc_encoder_cnt: u32 = (0 as u32);
    let mut idle_pc_state: u32 = 0 as u32;
    let mut rc: i32 = (0 as i32);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((((*((*(state)).dev)).mode_config).num_crtc) as u32)))) { break '__kf_loop_1; }
            if (!(((!(((*((*(state)).crtcs).wrapping_offset((i) as isize))).ptr).is_null()) && (({ { { { { { { let __v: *mut drm_crtc = ((*((*(state)).crtcs).wrapping_offset((i) as isize))).ptr; crtc = __v; __v }; crtc }; { let __v: *mut drm_crtc_state = ((*((*(state)).crtcs).wrapping_offset((i) as isize))).old_state; old_cstate = __v; __v } }; old_cstate }; { let __v: *mut drm_crtc_state = ((*((*(state)).crtcs).wrapping_offset((i) as isize))).new_state; new_cstate = __v; __v } }; new_cstate }; (1 as i32) }) != 0)))) {
            } else {
                let mut new_state: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
                if (((!((*(new_cstate)).active))) && ((!((*(old_cstate)).active)))) {
                    continue '__kf_loop_1;
                }
                new_state = { {
}
(((((((new_cstate) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
                idle_pc_state = (((if ((!(new_state).is_null()) && (true)) { ((*((((&raw mut (*(new_state)).property_values)) as *mut msm_property_value)).wrapping_offset(((22 as i32)) as isize))).value } else { (0 as u64) })) as u32);
                active_crtc = crtc;
                active_cstate = new_cstate;
                { let __old = commit_crtc_cnt; let __nv = (__old).wrapping_add(1); commit_crtc_cnt = __nv; __old };
            }
        }
    }
    {
        crtc = { {
}
((((((((*((((&raw mut ((*((*(sde_kms)).dev)).mode_config).crtc_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_crtc) };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut drm_crtc = { {
}
(((((((((*(crtc)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_crtc) }; crtc = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(crtc)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*(sde_kms)).dev)).mode_config).crtc_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
            if (!((*((*(crtc)).state)).active)) {
                continue '__kf_loop_2;
            }
            { let __old = global_crtc_cnt; let __nv = (__old).wrapping_add(1); global_crtc_cnt = __nv; __old };
            global_active_crtc = crtc;
        }
    }
    if !(active_crtc).is_null() {
        {
            encoder = { {
}
((((((((*((((&raw mut ((*((*(active_crtc)).dev)).mode_config).encoder_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) };
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __v: *mut drm_encoder = { {
}
(((((((((*(encoder)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) }; encoder = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(encoder)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*(active_crtc)).dev)).mode_config).encoder_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_3; }
                if (!(((((*(active_cstate)).encoder_mask) & (drm_encoder_mask(((encoder) as *const drm_encoder))))) != 0)) {
                } else {
                    { let __old = crtc_encoder_cnt; let __nv = (__old).wrapping_add(1); crtc_encoder_cnt = __nv; __old };
                }
            }
        }
    }
    {
        i = (0 as u32);
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(state)).num_connector) as u32)))) { break '__kf_loop_4; }
            if (!(((!(((*((*(state)).connectors).wrapping_offset((i) as isize))).ptr).is_null()) && (({ { { { { let __v: *mut drm_connector = ((*((*(state)).connectors).wrapping_offset((i) as isize))).ptr; connector = __v; __v }; connector }; { let __v: *mut drm_connector_state = ((*((*(state)).connectors).wrapping_offset((i) as isize))).new_state; new_connstate = __v; __v } }; new_connstate }; (1 as i32) }) != 0)))) {
            } else {
                let mut conn_mask: i32 = (((*(active_cstate)).connector_mask) as i32);
                if (((drm_connector_mask(((connector) as *const drm_connector))) & (((conn_mask) as u32)))) != 0 {
                    sde_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
                    dsi_display = (((*(sde_conn)).display) as *mut dsi_display);
                    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_kms_validate_vm_request\0".as_ptr()) as *const u8), (3462 as i32), ((-1i128) as i32), (if !(connector).is_null() { ((*(connector)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(active_crtc).is_null() { ((*(active_crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), i, (*(dsi_display)).r#type, (((*(dsi_display)).trusted_vm_env) as i32), (3235823343 as u32));
                    {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"VM display:%s, conn:%d, crtc:%d, type:%d, tvm:%d\n\0".as_ptr()) as *const u8), (*(dsi_display)).name, (if !(connector).is_null() { ((*(connector)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(active_crtc).is_null() { ((*(active_crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(dsi_display)).r#type, (((*(dsi_display)).trusted_vm_env) as i32));
                        } else {
                            (0 as i32);
                        }
                    }
                    break '__kf_loop_4;
                }
            }
        }
    }
    if ((((!(active_crtc).is_null()) && (!(global_active_crtc).is_null()))) && (((((((commit_crtc_cnt) > ((*(catalog)).max_trusted_vm_displays))) || (((global_crtc_cnt) > ((*(catalog)).max_trusted_vm_displays))))) || (((active_crtc) != (global_active_crtc)))))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]VM switch failed; MAX:%d a_cnt:%d g_cnt:%d a_crtc:%d g_crtc:%d\n\0".as_ptr()) as *const u8), ((b"_sde_kms_validate_vm_request\0".as_ptr()) as *const u8), (3477 as i32), (*(catalog)).max_trusted_vm_displays, commit_crtc_cnt, global_crtc_cnt, (if !(active_crtc).is_null() { ((*(active_crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(global_active_crtc).is_null() { ((*(global_active_crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return ((7 as i32)).wrapping_neg();
    } else {
        if ((((vm_req) == ((((1 as i32)) as u32)))) && (((((idle_pc_state) == ((((1 as i32)) as u32)))) || (((crtc_encoder_cnt) > ((((1 as i32)) as u32))))))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]VM switch failed; idle-pc:%d max:%d encoder_cnt:%d\n\0".as_ptr()) as *const u8), ((b"_sde_kms_validate_vm_request\0".as_ptr()) as *const u8), (3487 as i32), idle_pc_state, (1 as i32), crtc_encoder_cnt) };
            return ((22 as i32)).wrapping_neg();
        }
    }
    if ((((vm_req) == ((((2 as i32)) as u32)))) && ((!(vm_owns_hw)))) {
        rc = (((*(vm_ops)).vm_acquire).unwrap_unchecked())(sde_kms);
        if (rc) != 0 {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]VM acquire failed; hw_owner:%d, rc:%d\n\0".as_ptr()) as *const u8), ((b"_sde_kms_validate_vm_request\0".as_ptr()) as *const u8), (3494 as i32), ((vm_owns_hw) as i32), rc) };
            return rc;
        }
        if ((*(vm_ops)).vm_resource_init).is_some() {
            rc = (((*(vm_ops)).vm_resource_init).unwrap_unchecked())(sde_kms, state);
            if (((rc) != 0) && (((*(vm_ops)).vm_release).is_some())) {
                rc = (((*(vm_ops)).vm_release).unwrap_unchecked())(sde_kms);
            }
        }
    }
    return rc;
}

// source line 3508
unsafe extern "C" fn sde_kms_check_vm_request(mut kms: *mut msm_kms, mut state: *mut drm_atomic_commit) -> i32 {
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut crtc: *mut drm_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    let mut new_cstate: *mut drm_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc_state);
    let mut old_cstate: *mut drm_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc_state);
    let mut vm_ops: *mut sde_vm_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_vm_ops);
    let mut old_vm_req: u32 = (0 as u32);
    let mut new_vm_req: u32 = (0 as u32);
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    let mut vm_req_active: bool = ((0 as i32)) != 0;
    let mut prev_vm_req: bool = ((0 as i32)) != 0;
    let mut vm_owns_hw: bool = false;
    if (((!(!(kms).is_null()))) || ((!(!(state).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    sde_kms = { {
}
(((((((kms) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_kms) };
    vm_ops = sde_vm_get_ops(sde_kms);
    if (!(!(vm_ops).is_null())) {
        return (0 as i32);
    }
    if (((((!(((*(vm_ops)).vm_request_valid).is_some()))) || ((!(((*(vm_ops)).vm_owns_hw).is_some()))))) || ((!(((*(vm_ops)).vm_acquire).is_some())))) {
        return ((22 as i32)).wrapping_neg();
    }
    {
        crtc = { {
}
((((((((*((((&raw mut ((*((*(state)).dev)).mode_config).crtc_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_crtc) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut drm_crtc = { {
}
(((((((((*(crtc)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_crtc) }; crtc = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(crtc)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*(state)).dev)).mode_config).crtc_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((!((*(crtc)).state).is_null()) && ((((if ((!({ {
}
((((((((*(crtc)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) }).is_null()) && (true)) { ((*((((&raw mut (*({ {
}
((((((((*(crtc)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) })).property_values)) as *mut msm_property_value)).wrapping_offset(((24 as i32)) as isize))).value } else { (0 as u64) })) == ((((1 as i32)) as u64))))) {
                prev_vm_req = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((*((*(state)).dev)).mode_config).num_crtc))) { break '__kf_loop_2; }
            if (!(((!(((*((*(state)).crtcs).wrapping_offset((i) as isize))).ptr).is_null()) && (({ { { { { { { let __v: *mut drm_crtc = ((*((*(state)).crtcs).wrapping_offset((i) as isize))).ptr; crtc = __v; __v }; crtc }; { let __v: *mut drm_crtc_state = ((*((*(state)).crtcs).wrapping_offset((i) as isize))).old_state; old_cstate = __v; __v } }; old_cstate }; { let __v: *mut drm_crtc_state = ((*((*(state)).crtcs).wrapping_offset((i) as isize))).new_state; new_cstate = __v; __v } }; new_cstate }; (1 as i32) }) != 0)))) {
            } else {
                let mut old_state: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
                let mut new_state: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
                if (((!((*(new_cstate)).active))) && ((!((*(old_cstate)).active)))) {
                    continue '__kf_loop_2;
                }
                new_state = { {
}
(((((((new_cstate) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
                new_vm_req = (((if ((!(new_state).is_null()) && (true)) { ((*((((&raw mut (*(new_state)).property_values)) as *mut msm_property_value)).wrapping_offset(((24 as i32)) as isize))).value } else { (0 as u64) })) as u32);
                old_state = { {
}
(((((((old_cstate) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
                old_vm_req = (((if ((!(old_state).is_null()) && (true)) { ((*((((&raw mut (*(old_state)).property_values)) as *mut msm_property_value)).wrapping_offset(((24 as i32)) as isize))).value } else { (0 as u64) })) as u32);
                if (((((old_vm_req) != 0) || ((new_vm_req) != 0))) || ((((prev_vm_req) as i32)) != 0)) {
                    if (!(vm_req_active)) {
                        sde_vm_lock(sde_kms);
                        vm_owns_hw = sde_vm_owns_hw(sde_kms);
                    }
                    rc = (((*(vm_ops)).vm_request_valid).unwrap_unchecked())(sde_kms, old_vm_req, new_vm_req);
                    if (rc) != 0 {
                        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]VM transition check failed; o_state:%d, n_state:%d, hw_owner:%d, rc:%d\n\0".as_ptr()) as *const u8), ((b"sde_kms_check_vm_request\0".as_ptr()) as *const u8), (3567 as i32), old_vm_req, new_vm_req, ((vm_owns_hw) as i32), rc) };
                        sde_vm_unlock(sde_kms);
                        vm_req_active = ((0 as i32)) != 0;
                        break '__kf_loop_2;
                    } else {
                        if ((((old_vm_req) == ((((2 as i32)) as u32)))) && (((new_vm_req) == ((0 as u32))))) {
                            {
                                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"VM transition valid; ignore further checks\n\0".as_ptr()) as *const u8));
                                } else {
                                    (0 as i32);
                                }
                            }
                            if (!(vm_req_active)) {
                                sde_vm_unlock(sde_kms);
                            }
                        } else {
                            vm_req_active = ((1 as i32)) != 0;
                        }
                    }
                }
            }
        }
    }
    if vm_req_active {
        rc = _sde_kms_validate_vm_request(state, sde_kms, new_vm_req, vm_owns_hw);
        sde_vm_unlock(sde_kms);
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_kms_check_vm_request\0".as_ptr()) as *const u8), (3585 as i32), ((-1i128) as i32), old_vm_req, new_vm_req, ((vm_req_active) as i32), ((vm_owns_hw) as i32), rc, (3235823343 as u32));
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"VM  o_state:%d, n_state:%d, hw_owner:%d, rc:%d\n\0".as_ptr()) as *const u8), old_vm_req, new_vm_req, (if (((vm_req_active) as i32)) != 0 { ((vm_owns_hw) as i32) } else { ((1 as i32)).wrapping_neg() }), rc);
            } else {
                (0 as i32);
            }
        }
    }
    return rc;
}

// source line 3593
unsafe extern "C" fn sde_kms_check_secure_transition(mut kms: *mut msm_kms, mut state: *mut drm_atomic_commit) -> i32 {
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut dev: *mut drm_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_device);
    let mut crtc: *mut drm_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    let mut cur_crtc: *mut drm_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    let mut global_crtc: *mut drm_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    let mut crtc_state: *mut drm_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc_state);
    let mut active_crtc_cnt: i32 = (0 as i32);
    let mut global_active_crtc_cnt: i32 = (0 as i32);
    let mut sec_session: bool = ((0 as i32)) != 0;
    let mut global_sec_session: bool = ((0 as i32)) != 0;
    let mut fb_sec_session: bool = ((0 as i32)) != 0;
    let mut global_fb_sec_session: bool = ((0 as i32)) != 0;
    let mut fb_ns: u32 = (0 as u32);
    let mut fb_sec: u32 = (0 as u32);
    let mut fb_sec_dir: u32 = (0 as u32);
    let mut i: i32 = 0 as i32;
    if (((!(!(kms).is_null()))) || ((!(!(state).is_null())))) {
        return ((22 as i32)).wrapping_neg();
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid arguments\n\0".as_ptr()) as *const u8), ((b"sde_kms_check_secure_transition\0".as_ptr()) as *const u8), (3609 as i32)) };
    }
    sde_kms = { {
}
(((((((kms) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_kms) };
    dev = (*(sde_kms)).dev;
    {
        let mut plane: *mut drm_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_plane);
        let mut old_ps: *mut drm_plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_plane_state);
        let mut new_ps: *mut drm_plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_plane_state);
        let mut old_cs: *mut drm_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc_state);
        let mut new_cs: *mut drm_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc_state);
        let mut any_secure: bool = ((0 as i32)) != 0;
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (((*((*(state)).dev)).mode_config).num_crtc))) { break '__kf_loop_1; }
                if (!(((!(((*((*(state)).crtcs).wrapping_offset((i) as isize))).ptr).is_null()) && (({ { { { { { { let __v: *mut drm_crtc = ((*((*(state)).crtcs).wrapping_offset((i) as isize))).ptr; crtc = __v; __v }; crtc }; { let __v: *mut drm_crtc_state = ((*((*(state)).crtcs).wrapping_offset((i) as isize))).old_state; old_cs = __v; __v } }; old_cs }; { let __v: *mut drm_crtc_state = ((*((*(state)).crtcs).wrapping_offset((i) as isize))).new_state; new_cs = __v; __v } }; new_cs }; (1 as i32) }) != 0)))) {
                } else {
                    if (((((if ((!({ {
}
(((((((new_cs) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) }).is_null()) && (true)) { ((*((((&raw mut (*({ {
}
(((((((new_cs) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) })).property_values)) as *mut msm_property_value)).wrapping_offset(((19 as i32)) as isize))).value } else { (0 as u64) })) != ((0 as u64)))) || ((((if ((!({ {
}
(((((((old_cs) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) }).is_null()) && (true)) { ((*((((&raw mut (*({ {
}
(((((((old_cs) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) })).property_values)) as *mut msm_property_value)).wrapping_offset(((19 as i32)) as isize))).value } else { (0 as u64) })) != ((0 as u64))))) {
                        any_secure = ((1 as i32)) != 0;
                        break '__kf_loop_1;
                    }
                }
            }
        }
        if (!(any_secure)) {
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (((*((*(state)).dev)).mode_config).num_total_plane))) { break '__kf_loop_2; }
                    if (!(((!(((*((*(state)).planes).wrapping_offset((i) as isize))).ptr).is_null()) && (({ { { { { { { let __v: *mut drm_plane = ((*((*(state)).planes).wrapping_offset((i) as isize))).ptr; plane = __v; __v }; plane }; { let __v: *mut drm_plane_state = ((*((*(state)).planes).wrapping_offset((i) as isize))).old_state; old_ps = __v; __v } }; old_ps }; { let __v: *mut drm_plane_state = ((*((*(state)).planes).wrapping_offset((i) as isize))).new_state; new_ps = __v; __v } }; new_ps }; (1 as i32) }) != 0)))) {
                    } else {
                        if (((((if ((!({ {
}
(((((((new_ps) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane_state) }).is_null()) && (true)) { ((*((((&raw mut (*({ {
}
(((((((new_ps) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane_state) })).property_values)) as *mut msm_property_value)).wrapping_offset(((41 as i32)) as isize))).value } else { (0 as u64) })) != ((0 as u64)))) || ((((if ((!({ {
}
(((((((old_ps) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane_state) }).is_null()) && (true)) { ((*((((&raw mut (*({ {
}
(((((((old_ps) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane_state) })).property_values)) as *mut msm_property_value)).wrapping_offset(((41 as i32)) as isize))).value } else { (0 as u64) })) != ((0 as u64))))) {
                            any_secure = ((1 as i32)) != 0;
                            break '__kf_loop_2;
                        }
                    }
                }
            }
        }
        if core::hint::likely((!(any_secure))) {
            return (0 as i32);
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((*((*(state)).dev)).mode_config).num_crtc))) { break '__kf_loop_3; }
            if (!(((!(((*((*(state)).crtcs).wrapping_offset((i) as isize))).ptr).is_null()) && (({ { { { { let __v: *mut drm_crtc = ((*((*(state)).crtcs).wrapping_offset((i) as isize))).ptr; crtc = __v; __v }; crtc }; { let __v: *mut drm_crtc_state = ((*((*(state)).crtcs).wrapping_offset((i) as isize))).new_state; crtc_state = __v; __v } }; crtc_state }; (1 as i32) }) != 0)))) {
            } else {
                if (!((*(crtc_state)).active)) {
                    continue '__kf_loop_3;
                }
                { let __old = active_crtc_cnt; let __nv = (__old).wrapping_add(1); active_crtc_cnt = __nv; __old };
                sde_crtc_state_find_plane_fb_modes(crtc_state, (((&raw mut (fb_ns))) as *mut u32), (((&raw mut (fb_sec))) as *mut u32), (((&raw mut (fb_sec_dir))) as *mut u32));
                if (fb_sec_dir) != 0 {
                    sec_session = ((1 as i32)) != 0;
                }
                if (fb_sec) != 0 {
                    fb_sec_session = ((1 as i32)) != 0;
                }
                cur_crtc = crtc;
            }
        }
    }
    {
        crtc = { {
}
((((((((*((((&raw mut ((*(dev)).mode_config).crtc_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_crtc) };
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __v: *mut drm_crtc = { {
}
(((((((((*(crtc)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_crtc) }; crtc = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(crtc)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*(dev)).mode_config).crtc_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_4; }
            if (!((*((*(crtc)).state)).active)) {
                continue '__kf_loop_4;
            }
            { let __old = global_active_crtc_cnt; let __nv = (__old).wrapping_add(1); global_active_crtc_cnt = __nv; __old };
            if ((crtc) != (cur_crtc)) {
                fb_ns = { let __v: u32 = { let __v: u32 = (0 as u32); fb_sec_dir = __v; __v }; fb_sec = __v; __v };
                sde_crtc_find_plane_fb_modes(crtc, (((&raw mut (fb_ns))) as *mut u32), (((&raw mut (fb_sec))) as *mut u32), (((&raw mut (fb_sec_dir))) as *mut u32));
                if (fb_sec_dir) != 0 {
                    global_sec_session = ((1 as i32)) != 0;
                }
                if (fb_sec) != 0 {
                    global_fb_sec_session = ((1 as i32)) != 0;
                }
                global_crtc = crtc;
            }
        }
    }
    if (((((((global_sec_session) as i32)) != 0) || ((((sec_session) as i32)) != 0))) && ((((((fb_sec_session) as i32)) != 0) || ((((global_fb_sec_session) as i32)) != 0)))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]crtc%d secure check failed sec_dir:%d, g_sec_dir:%d, sec:%d, g_sec:%d\n\0".as_ptr()) as *const u8), ((b"sde_kms_check_secure_transition\0".as_ptr()) as *const u8), (3691 as i32), (if !(cur_crtc).is_null() { ((*(cur_crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((sec_session) as i32), ((global_sec_session) as i32), ((fb_sec_session) as i32), ((global_fb_sec_session) as i32)) };
        return ((1 as i32)).wrapping_neg();
    }
    if (((!(global_sec_session))) && ((!(sec_session)))) {
        return (0 as i32);
    }
    if ((((global_active_crtc_cnt) > ((1 as i32)))) || (((active_crtc_cnt) > ((1 as i32))))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]crtc%d secure check failed global_active:%d active:%d\n\0".as_ptr()) as *const u8), ((b"sde_kms_check_secure_transition\0".as_ptr()) as *const u8), (3709 as i32), (if !(cur_crtc).is_null() { ((*(cur_crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), global_active_crtc_cnt, active_crtc_cnt) };
        return ((1 as i32)).wrapping_neg();
    } else {
        if ((((!(global_crtc).is_null()) && (!(cur_crtc).is_null()))) && (((global_crtc) != (cur_crtc)))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]crtc%d-sec%d not allowed during crtc%d-sec%d\n\0".as_ptr()) as *const u8), ((b"sde_kms_check_secure_transition\0".as_ptr()) as *const u8), (3719 as i32), ((*(cur_crtc)).base).id, ((sec_session) as i32), ((*(global_crtc)).base).id, ((global_sec_session) as i32)) };
            return ((1 as i32)).wrapping_neg();
        }
    }
    return (0 as i32);
}

// source line 3726
unsafe extern "C" fn sde_kms_vm_res_release(mut kms: *mut msm_kms, mut state: *mut drm_atomic_commit) {
    let mut crtc: *mut drm_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    let mut new_cstate: *mut drm_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc_state);
    let mut cstate: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    let mut vm_ops: *mut sde_vm_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_vm_ops);
    let mut vm_req: u32 = 0 as u32;
    let mut sde_kms: *mut sde_kms = { {
}
(((((((kms) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_kms) };
    vm_ops = sde_vm_get_ops(sde_kms);
    if (!(!(vm_ops).is_null())) {
        return;
    }
    crtc = sde_kms_vm_get_vm_crtc(state);
    if (!(!(crtc).is_null())) {
        return;
    }
    new_cstate = drm_atomic_get_new_crtc_state(((state) as *const drm_atomic_commit), crtc);
    cstate = { {
}
(((((((new_cstate) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    vm_req = (((if ((!(cstate).is_null()) && (true)) { ((*((((&raw mut (*(cstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((24 as i32)) as isize))).value } else { (0 as u64) })) as u32);
    if ((vm_req) != ((((2 as i32)) as u32))) {
        return;
    }
    sde_vm_lock(sde_kms);
    if ((*(vm_ops)).vm_acquire_fail_handler).is_some() {
        (((*(vm_ops)).vm_acquire_fail_handler).unwrap_unchecked())(sde_kms);
    }
    sde_vm_unlock(sde_kms);
}

// source line 3758
unsafe extern "C" fn sde_kms_check_cwb_concurreny(mut kms: *mut msm_kms, mut state: *mut drm_atomic_commit) -> i32 {
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut crtc: *mut drm_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    let mut old_crtc_state: *mut drm_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc_state);
    let mut new_crtc_state: *mut drm_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc_state);
    let mut encoder: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    let mut cstate: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    let mut i: i32 = (0 as i32);
    let mut cnt: i32 = (0 as i32);
    let mut max_cwb: i32 = (0 as i32);
    if (((!(!(kms).is_null()))) || ((!(!(state).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid arguments\n\0".as_ptr()) as *const u8), ((b"sde_kms_check_cwb_concurreny\0".as_ptr()) as *const u8), (3769 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    sde_kms = { {
}
(((((((kms) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_kms) };
    max_cwb = (((*((*(sde_kms)).catalog)).max_cwb) as i32);
    if (!((max_cwb) != 0)) {
        return (0 as i32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((*((*(state)).dev)).mode_config).num_crtc))) { break '__kf_loop_1; }
            if (!(((!(((*((*(state)).crtcs).wrapping_offset((i) as isize))).ptr).is_null()) && (({ { { { { { { let __v: *mut drm_crtc = ((*((*(state)).crtcs).wrapping_offset((i) as isize))).ptr; crtc = __v; __v }; crtc }; { let __v: *mut drm_crtc_state = ((*((*(state)).crtcs).wrapping_offset((i) as isize))).old_state; old_crtc_state = __v; __v } }; old_crtc_state }; { let __v: *mut drm_crtc_state = ((*((*(state)).crtcs).wrapping_offset((i) as isize))).new_state; new_crtc_state = __v; __v } }; new_crtc_state }; (1 as i32) }) != 0)))) {
            } else {
                cstate = { {
}
(((((((new_crtc_state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
                {
                    encoder = { {
}
((((((((*((((&raw mut ((*((*(crtc)).dev)).mode_config).encoder_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) };
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut drm_encoder = { {
}
(((((((((*(encoder)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) }; encoder = __v; __v }; }
                        if !((!((list_is_head((((((&raw mut (*(encoder)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*(crtc)).dev)).mode_config).encoder_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                        if (!(((((*(cstate)).cwb_enc_mask) & (drm_encoder_mask(((encoder) as *const drm_encoder))))) != 0)) {
                        } else {
                            { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __old };
                            {
                                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"crtc%d has cwb%d attached to it\n\0".as_ptr()) as *const u8), ((*(crtc)).base).id, ((*(encoder)).base).id);
                                } else {
                                    (0 as i32);
                                }
                            }
                        }
                    }
                }
                if ((cnt) > (max_cwb)) {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]found %d cwb in the atomic state, max supported %d\n\0".as_ptr()) as *const u8), ((b"sde_kms_check_cwb_concurreny\0".as_ptr()) as *const u8), (3788 as i32), cnt, max_cwb) };
                    return ((95 as i32)).wrapping_neg();
                }
            }
        }
    }
    return (0 as i32);
}

// source line 3796
unsafe extern "C" fn sde_kms_atomic_check(mut kms: *mut msm_kms, mut state: *mut drm_atomic_commit) -> i32 {
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut dev: *mut drm_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_device);
    let mut ret: i32 = 0 as i32;
    '__lbl_end: {
        '__lbl_vm_clean_up: {
            if (((!(!(kms).is_null()))) || ((!(!(state).is_null())))) {
                return ((22 as i32)).wrapping_neg();
            }
            sde_kms = { {
}
(((((((kms) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_kms) };
            dev = (*(sde_kms)).dev;
            trace_tracing_mark_write((((66 as i32)) as u8), ((get_current()) as *const task_struct), ((b"atomic_check\0".as_ptr()) as *const u8), (0 as i32));
            if sde_kms_is_suspend_blocked(dev) {
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"suspended, skip atomic_check\n\0".as_ptr()) as *const u8));
                    } else {
                        (0 as i32);
                    }
                }
                ret = ((16 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            ret = sde_kms_check_vm_request(kms, state);
            if (ret) != 0 {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]vm switch request checks failed\n\0".as_ptr()) as *const u8), ((b"sde_kms_atomic_check\0".as_ptr()) as *const u8), (3818 as i32)) };
                break '__lbl_end;
            }
            ret = drm_atomic_helper_check(dev, state);
            if (ret) != 0 {
                break '__lbl_vm_clean_up;
            }
            ret = sde_kms_check_secure_transition(kms, state);
            if (ret) != 0 {
                break '__lbl_vm_clean_up;
            }
            ret = sde_kms_check_cwb_concurreny(kms, state);
            if (ret) != 0 {
                break '__lbl_vm_clean_up;
            }
            break '__lbl_end;
        } // label: vm_clean_up
        sde_kms_vm_res_release(kms, state);
    } // label: end
    trace_tracing_mark_write((((69 as i32)) as u8), ((get_current()) as *const task_struct), ((b"atomic_check\0".as_ptr()) as *const u8), (0 as i32));
    return ret;
    0 as i32
}

// source line 3851
unsafe extern "C" fn _sde_kms_get_address_space(mut kms: *mut msm_kms, mut domain: u32) -> *mut msm_gem_address_space {
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    if (!(!(kms).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid kms\n\0".as_ptr()) as *const u8), ((b"_sde_kms_get_address_space\0".as_ptr()) as *const u8), (3857 as i32)) };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_gem_address_space);
    }
    sde_kms = { {
}
(((((((kms) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_kms) };
    if (!(!(sde_kms).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid sde_kms\n\0".as_ptr()) as *const u8), ((b"_sde_kms_get_address_space\0".as_ptr()) as *const u8), (3863 as i32)) };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_gem_address_space);
    }
    if ((domain) >= ((((4 as i32)) as u32))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_gem_address_space);
    }
    return (if ((!((*((((&raw mut (*(sde_kms)).aspace)) as *mut *mut msm_gem_address_space)).wrapping_offset((domain) as isize))).is_null()) && (((((*((*((((&raw mut (*(sde_kms)).aspace)) as *mut *mut msm_gem_address_space)).wrapping_offset((domain) as isize)))).domain_attached) as i32)) != 0)) { (*((((&raw mut (*(sde_kms)).aspace)) as *mut *mut msm_gem_address_space)).wrapping_offset((domain) as isize)) } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_gem_address_space) });
}

// source line 3875
unsafe extern "C" fn _sde_kms_get_address_space_device(mut kms: *mut msm_kms, mut domain: u32) -> *mut device {
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut aspace: *mut msm_gem_address_space = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_gem_address_space);
    if (!(!(kms).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid kms\n\0".as_ptr()) as *const u8), ((b"_sde_kms_get_address_space_device\0".as_ptr()) as *const u8), (3882 as i32)) };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    }
    sde_kms = { {
}
(((((((kms) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_kms) };
    if (((((!(!(sde_kms).is_null()))) || ((!(!((*(sde_kms)).dev).is_null()))))) || ((!(!((*((*(sde_kms)).dev)).dev).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid params\n\0".as_ptr()) as *const u8), ((b"_sde_kms_get_address_space_device\0".as_ptr()) as *const u8), (3888 as i32)) };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    }
    aspace = _sde_kms_get_address_space(kms, domain);
    return (if ((!(aspace).is_null()) && (((((*(aspace)).domain_attached) as i32)) != 0)) { msm_gem_get_aspace_device(aspace) } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut device) });
}

// source line 3898
unsafe extern "C" fn _sde_kms_post_open(mut kms: *mut msm_kms, mut file: *mut drm_file) {
    let mut dev: *mut drm_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_device);
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut connector: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut conn_iter: drm_connector_list_iter = core::mem::zeroed::<drm_connector_list_iter>();
    let mut sde_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    if (!(!(kms).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid kms\n\0".as_ptr()) as *const u8), ((b"_sde_kms_post_open\0".as_ptr()) as *const u8), (3907 as i32)) };
        return;
    }
    sde_kms = { {
}
(((((((kms) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_kms) };
    dev = (*(sde_kms)).dev;
    if (!(!(dev).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid device\n\0".as_ptr()) as *const u8), ((b"_sde_kms_post_open\0".as_ptr()) as *const u8), (3915 as i32)) };
        return;
    }
    if (!(((*(dev)).mode_config).poll_enabled)) {
        return;
    }
    mutex_lock((((&raw mut ((*(dev)).mode_config).mutex)) as *mut mutex));
    drm_connector_list_iter_begin(dev, (((&raw mut (conn_iter))) as *mut drm_connector_list_iter));
    '__kf_loop_1: while !({ let __v: *mut drm_connector = drm_connector_list_iter_next((((&raw mut (conn_iter))) as *mut drm_connector_list_iter)); connector = __v; __v }).is_null() {
        if (!(((((((*(connector)).polled) as i32)) & ((1 as i32)))) != 0)) {
            continue '__kf_loop_1;
        }
        sde_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
        if (((*(sde_conn)).ops).post_open).is_some() {
            ((((*(sde_conn)).ops).post_open).unwrap_unchecked())((((&raw mut (*(sde_conn)).base)) as *mut drm_connector), (*(sde_conn)).display);
        }
    }
    drm_connector_list_iter_end((((&raw mut (conn_iter))) as *mut drm_connector_list_iter));
    mutex_unlock((((&raw mut ((*(dev)).mode_config).mutex)) as *mut mutex));
}

// source line 3940
unsafe extern "C" fn _sde_kms_update_planes_for_cont_splash(mut sde_kms: *mut sde_kms, mut splash_display: *mut sde_splash_display, mut crtc: *mut drm_crtc) -> i32 {
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut plane: *mut drm_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_plane);
    let mut splash: *mut sde_splash_mem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_splash_mem);
    let mut demura: *mut sde_splash_mem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_splash_mem);
    let mut pstate: *mut sde_plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane_state);
    let mut pipe_info: *mut sde_sspp_index_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_sspp_index_info);
    let mut pipe_id: u32 = 0 as u32;
    let mut is_virtual: bool = false;
    let mut i: i32 = 0 as i32;
    if (((((!(!(sde_kms).is_null()))) || ((!(!(splash_display).is_null()))))) || ((!(!(crtc).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid input args\n\0".as_ptr()) as *const u8), ((b"_sde_kms_update_planes_for_cont_splash\0".as_ptr()) as *const u8), (3955 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    r#priv = (((*((*(sde_kms)).dev)).dev_private) as *mut msm_drm_private);
    pipe_info = (((&raw mut (*(splash_display)).pipe_info)) as *mut sde_sspp_index_info);
    splash = (*(splash_display)).splash;
    demura = (*(splash_display)).demura;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(r#priv)).num_planes))) { break '__kf_loop_1; }
            plane = (*((((&raw mut (*(r#priv)).planes)) as *mut *mut drm_plane)).wrapping_offset((i) as isize));
            pipe_id = sde_plane_pipe(plane);
            is_virtual = is_sde_plane_virtual(plane);
            if (((((((is_virtual) as i32)) != 0) && ((((generic_test_bit(((pipe_id) as u64), (((((&raw mut (*(pipe_info)).virt_pipes)) as *mut u64)) as *const u64))) as i32)) != 0))) || ((((!(is_virtual))) && ((((generic_test_bit(((pipe_id) as u64), (((((&raw mut (*(pipe_info)).pipes)) as *mut u64)) as *const u64))) as i32)) != 0)))) {
                if ((!(splash).is_null()) && ((sde_plane_validate_src_addr(plane, (*(splash)).splash_buf_base, (*(splash)).splash_buf_size)) != 0)) {
                    if (((!(!(demura).is_null()))) || ((sde_plane_validate_src_addr(plane, (*(demura)).splash_buf_base, (*(demura)).splash_buf_size)) != 0)) {
                        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid adr on pipe:%d crtc:%d\n\0".as_ptr()) as *const u8), ((b"_sde_kms_update_planes_for_cont_splash\0".as_ptr()) as *const u8), (3979 as i32), pipe_id, (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
                        continue '__kf_loop_1;
                    }
                }
                (*((*(plane)).state)).crtc = crtc;
                { let __lp = ((&raw mut (*((*(crtc)).state)).plane_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | (drm_plane_mask(((plane) as *const drm_plane)))); *__lp = __nv; __nv };
                pstate = { {
}
((((((((*(plane)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane_state) };
                (*(pstate)).cont_splash_populated = ((1 as i32)) != 0;
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"set crtc:%d for plane:%d rect:%d\n\0".as_ptr()) as *const u8), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(plane).is_null() { ((*(plane)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((is_virtual) as i32));
                    } else {
                        (0 as i32);
                    }
                }
            }
        }
    }
    return (0 as i32);
}

// source line 3996
unsafe extern "C" fn sde_kms_inform_cont_splash_res_disable(mut kms: *mut msm_kms, mut dsi_display: *mut dsi_display) -> i32 {
    let mut display: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut encoder: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    let mut info: msm_display_info = core::mem::zeroed::<msm_display_info>();
    let mut dev: *mut drm_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_device);
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut conn_iter: drm_connector_list_iter = core::mem::zeroed::<drm_connector_list_iter>();
    let mut connector: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut sde_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut rc: i32 = (0 as i32);
    sde_kms = { {
}
(((((((kms) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_kms) };
    dev = (*(sde_kms)).dev;
    display = ((dsi_display) as *mut core::ffi::c_void);
    if !(dsi_display).is_null() {
        if !(((*((*(dsi_display)).bridge)).base).encoder).is_null() {
            encoder = ((*((*(dsi_display)).bridge)).base).encoder;
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"encoder name = %s\n\0".as_ptr()) as *const u8), (*(encoder)).name);
                } else {
                    (0 as i32);
                }
            }
        }
        memset((((((&raw mut (info))) as *mut msm_display_info)) as *mut core::ffi::c_void), (0 as i32), (152u64));
        rc = dsi_display_get_info((core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector), (((&raw mut (info))) as *mut msm_display_info), display);
        if (rc) != 0 {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]%s: dsi get_info failed: %d\n\0".as_ptr()) as *const u8), ((b"sde_kms_inform_cont_splash_res_disable\0".as_ptr()) as *const u8), (4021 as i32), ((b"sde_kms_inform_cont_splash_res_disable\0".as_ptr()) as *const u8), rc) };
            encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
        }
    }
    drm_connector_list_iter_begin(dev, (((&raw mut (conn_iter))) as *mut drm_connector_list_iter));
    '__kf_loop_1: while !({ let __v: *mut drm_connector = drm_connector_list_iter_next((((&raw mut (conn_iter))) as *mut drm_connector_list_iter)); connector = __v; __v }).is_null() {
        let mut c_encoder: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
        {
            c_encoder = { {
}
((((((((*((((&raw mut ((*((*(connector)).dev)).mode_config).encoder_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) };
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut drm_encoder = { {
}
(((((((((*(c_encoder)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) }; c_encoder = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(c_encoder)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*(connector)).dev)).mode_config).encoder_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                if (!(((((*(connector)).possible_encoders) & (drm_encoder_mask(((c_encoder) as *const drm_encoder))))) != 0)) {
                } else {
                    break '__kf_loop_2;
                }
            }
        }
        if (!(!(c_encoder).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]c_encoder not found\n\0".as_ptr()) as *const u8), ((b"sde_kms_inform_cont_splash_res_disable\0".as_ptr()) as *const u8), (4034 as i32)) };
            return ((22 as i32)).wrapping_neg();
        }
        sde_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
        if ((!(sde_conn).is_null()) && ((((*(sde_conn)).ops).cont_splash_res_disable).is_some())) {
            if (((!(!(dsi_display).is_null()))) || ((!(!(encoder).is_null())))) {
                ((((*(sde_conn)).ops).cont_splash_res_disable).unwrap_unchecked())((*(sde_conn)).display);
            } else {
                if ((((*(c_encoder)).base).id) == (((*(encoder)).base).id)) {
                    ((((*(sde_conn)).ops).cont_splash_res_disable).unwrap_unchecked())((*(sde_conn)).display);
                    break '__kf_loop_1;
                }
            }
        }
    }
    drm_connector_list_iter_end((((&raw mut (conn_iter))) as *mut drm_connector_list_iter));
    return (0 as i32);
}

// source line 4065
unsafe extern "C" fn sde_kms_vm_trusted_cont_splash_res_init(mut sde_kms: *mut sde_kms) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut display: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut dsi_display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut encoder: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    if (!(!(sde_kms).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if (!(sde_in_trusted_vm(((sde_kms) as *const sde_kms)))) {
        return (0 as i32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(sde_kms)).dsi_display_count))) { break '__kf_loop_1; }
            display = (*((*(sde_kms)).dsi_displays).wrapping_offset((i) as isize));
            dsi_display = ((display) as *mut dsi_display);
            if (!(!(((*((*(dsi_display)).bridge)).base).encoder).is_null())) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]no encoder on dsi display:%d\0".as_ptr()) as *const u8), ((b"sde_kms_vm_trusted_cont_splash_res_init\0".as_ptr()) as *const u8), (4083 as i32), i) };
                return ((22 as i32)).wrapping_neg();
            }
            encoder = ((*((*(dsi_display)).bridge)).base).encoder;
            (*(encoder)).possible_crtcs = (((((1 as i32)) << ((i) as u32))) as u32);
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"dsi-display:%d encoder id[%d]=%d name=%s crtcs=%x\n\0".as_ptr()) as *const u8), i, (*(encoder)).index, ((*(encoder)).base).id, (*(encoder)).name, (*(encoder)).possible_crtcs);
                } else {
                    (0 as i32);
                }
            }
        }
    }
    return (0 as i32);
}

// source line 4099
unsafe extern "C" fn _sde_kms_get_splash_mode(mut sde_kms: *mut sde_kms, mut connector: *mut drm_connector, mut state: *mut drm_atomic_commit) -> *mut drm_display_mode {
    let mut mode: *mut drm_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_display_mode);
    let mut cur_mode: *mut drm_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_display_mode);
    let mut crtc: *mut drm_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    let mut new_cstate: *mut drm_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc_state);
    let mut old_cstate: *mut drm_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc_state);
    let mut i: u32 = (0 as u32);
    if ((((*(sde_kms)).splash_data).r#type) == ((0 as u32))) {
        {
            mode = { {
}
((((((((*((((&raw mut (*(connector)).modes)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_display_mode) };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut drm_display_mode = { {
}
(((((((((*(mode)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_display_mode) }; mode = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(mode)).head)) as *mut list_head)) as *const list_head), (((((&raw mut (*(connector)).modes)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                if ((((((*(mode)).r#type) as i32)) & ((8 as i32)))) != 0 {
                    cur_mode = mode;
                    break '__kf_loop_1;
                }
            }
        }
    } else {
        if !(state).is_null() {
            {
                i = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (((((*((*(state)).dev)).mode_config).num_crtc) as u32)))) { break '__kf_loop_2; }
                    if (!(((!(((*((*(state)).crtcs).wrapping_offset((i) as isize))).ptr).is_null()) && (({ { { { { { { let __v: *mut drm_crtc = ((*((*(state)).crtcs).wrapping_offset((i) as isize))).ptr; crtc = __v; __v }; crtc }; { let __v: *mut drm_crtc_state = ((*((*(state)).crtcs).wrapping_offset((i) as isize))).old_state; old_cstate = __v; __v } }; old_cstate }; { let __v: *mut drm_crtc_state = ((*((*(state)).crtcs).wrapping_offset((i) as isize))).new_state; new_cstate = __v; __v } }; new_cstate }; (1 as i32) }) != 0)))) {
                    } else {
                        if (((!((*(new_cstate)).active))) && ((!((*(old_cstate)).active)))) {
                            continue '__kf_loop_2;
                        }
                        {
                            mode = { {
}
((((((((*((((&raw mut (*(connector)).modes)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_display_mode) };
                            let mut __kf_first_3: bool = true;
                            '__kf_loop_3: loop {
                                if __kf_first_3 { __kf_first_3 = false; } else { { let __v: *mut drm_display_mode = { {
}
(((((((((*(mode)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_display_mode) }; mode = __v; __v }; }
                                if !((!((list_is_head((((((&raw mut (*(mode)).head)) as *mut list_head)) as *const list_head), (((((&raw mut (*(connector)).modes)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_3; }
                                if drm_mode_equal((((((&raw mut (*(new_cstate)).mode)) as *mut drm_display_mode)) as *const drm_display_mode), ((mode) as *const drm_display_mode)) {
                                    cur_mode = mode;
                                    break '__kf_loop_3;
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    return cur_mode;
}

// source line 4135
unsafe extern "C" fn sde_kms_cont_splash_config(mut kms: *mut msm_kms, mut state: *mut drm_atomic_commit) -> i32 {
    let mut display: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut dsi_display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut info: msm_display_info = core::mem::zeroed::<msm_display_info>();
    let mut encoder: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    let mut crtc: *mut drm_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    let mut drm_mode: *mut drm_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_display_mode);
    let mut dev: *mut drm_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_device);
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut conn_iter: drm_connector_list_iter = core::mem::zeroed::<drm_connector_list_iter>();
    let mut connector: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut sde_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut splash_display: *mut sde_splash_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_splash_display);
    if (!(!(kms).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid kms\n\0".as_ptr()) as *const u8), ((b"sde_kms_cont_splash_config\0".as_ptr()) as *const u8), (4154 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    sde_kms = { {
}
(((((((kms) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_kms) };
    dev = (*(sde_kms)).dev;
    if (!(!(dev).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid device\n\0".as_ptr()) as *const u8), ((b"sde_kms_cont_splash_config\0".as_ptr()) as *const u8), (4161 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    rc = sde_kms_vm_trusted_cont_splash_res_init(sde_kms);
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed vm cont splash resource init, rc=%d\0".as_ptr()) as *const u8), ((b"sde_kms_cont_splash_config\0".as_ptr()) as *const u8), (4167 as i32), rc) };
        return ((22 as i32)).wrapping_neg();
    }
    if ((((((((*(sde_kms)).splash_data).r#type) == ((0 as u32)))) && ((!((((*(sde_kms)).splash_data).num_splash_regions) != 0))))) || ((!((((*(sde_kms)).splash_data).num_splash_displays) != 0)))) {
        { {
}
_printk(((b"\x016[drm] cont_splash feature not enabled\n\0".as_ptr()) as *const u8)) };
        sde_kms_inform_cont_splash_res_disable(kms, (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display));
        return rc;
    }
    { {
}
_printk(((b"\x016[drm] cont_splash enabled in %d of %d display(s)\n\0".as_ptr()) as *const u8), ((*(sde_kms)).splash_data).num_splash_displays, (*(sde_kms)).dsi_display_count) };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((i) < ((*(sde_kms)).dsi_display_count))) { break '__kf_loop_1; }
            let mut cstate: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
            let mut conn_state: *mut sde_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector_state);
            display = (*((*(sde_kms)).dsi_displays).wrapping_offset((i) as isize));
            dsi_display = ((display) as *mut dsi_display);
            splash_display = (((((((&raw mut ((*(sde_kms)).splash_data).splash_display)) as *mut sde_splash_display)).wrapping_offset((i) as isize))) as *mut sde_splash_display);
            if (!((*(splash_display)).cont_splash_enabled)) {
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"display->name = %s splash not enabled\n\0".as_ptr()) as *const u8), (*(dsi_display)).name);
                    } else {
                        (0 as i32);
                    }
                }
                sde_kms_inform_cont_splash_res_disable(kms, dsi_display);
                continue '__kf_loop_1;
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"display->name = %s\n\0".as_ptr()) as *const u8), (*(dsi_display)).name);
                } else {
                    (0 as i32);
                }
            }
            if !(((*((*(dsi_display)).bridge)).base).encoder).is_null() {
                encoder = ((*((*(dsi_display)).bridge)).base).encoder;
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"encoder name = %s\n\0".as_ptr()) as *const u8), (*(encoder)).name);
                    } else {
                        (0 as i32);
                    }
                }
            }
            memset((((((&raw mut (info))) as *mut msm_display_info)) as *mut core::ffi::c_void), (0 as i32), (152u64));
            rc = dsi_display_get_info((core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector), (((&raw mut (info))) as *mut msm_display_info), display);
            if (rc) != 0 {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]dsi get_info %d failed\n\0".as_ptr()) as *const u8), ((b"sde_kms_cont_splash_config\0".as_ptr()) as *const u8), (4209 as i32), i) };
                encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
                continue '__kf_loop_1;
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"info.is_connected = %s, info.display_type = %d\n\0".as_ptr()) as *const u8), (if ((((info).is_connected) as i32)) != 0 { ((b"true\0".as_ptr()) as *mut u8) } else { ((b"false\0".as_ptr()) as *mut u8) }), (info).display_type);
                } else {
                    (0 as i32);
                }
            }
            if (!(!(encoder).is_null())) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]encoder not initialized\n\0".as_ptr()) as *const u8), ((b"sde_kms_cont_splash_config\0".as_ptr()) as *const u8), (4218 as i32)) };
                return ((22 as i32)).wrapping_neg();
            }
            r#priv = (((*((*(sde_kms)).dev)).dev_private) as *mut msm_drm_private);
            (*(encoder)).crtc = (*((((&raw mut (*(r#priv)).crtcs)) as *mut *mut drm_crtc)).wrapping_offset((i) as isize));
            crtc = (*(encoder)).crtc;
            (*(splash_display)).encoder = encoder;
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"for dsi-display:%d crtc id[%d]:%d enc id[%d]:%d\n\0".as_ptr()) as *const u8), i, (*(crtc)).index, ((*(crtc)).base).id, (*(encoder)).index, ((*(encoder)).base).id);
                } else {
                    (0 as i32);
                }
            }
            mutex_lock((((&raw mut ((*(dev)).mode_config).mutex)) as *mut mutex));
            drm_connector_list_iter_begin(dev, (((&raw mut (conn_iter))) as *mut drm_connector_list_iter));
            '__kf_loop_2: while !({ let __v: *mut drm_connector = drm_connector_list_iter_next((((&raw mut (conn_iter))) as *mut drm_connector_list_iter)); connector = __v; __v }).is_null() {
                let mut c_encoder: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
                {
                    c_encoder = { {
}
((((((((*((((&raw mut ((*((*(connector)).dev)).mode_config).encoder_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) };
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __v: *mut drm_encoder = { {
}
(((((((((*(c_encoder)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) }; c_encoder = __v; __v }; }
                        if !((!((list_is_head((((((&raw mut (*(c_encoder)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*(connector)).dev)).mode_config).encoder_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_3; }
                        if (!(((((*(connector)).possible_encoders) & (drm_encoder_mask(((c_encoder) as *const drm_encoder))))) != 0)) {
                        } else {
                            break '__kf_loop_3;
                        }
                    }
                }
                if (!(!(c_encoder).is_null())) {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]c_encoder not found\n\0".as_ptr()) as *const u8), ((b"sde_kms_cont_splash_config\0".as_ptr()) as *const u8), (4239 as i32)) };
                    mutex_unlock((((&raw mut ((*(dev)).mode_config).mutex)) as *mut mutex));
                    return ((22 as i32)).wrapping_neg();
                }
                if ((((*(c_encoder)).base).id) == (((*(encoder)).base).id)) {
                    break '__kf_loop_2;
                }
            }
            drm_connector_list_iter_end((((&raw mut (conn_iter))) as *mut drm_connector_list_iter));
            if (!(!(connector).is_null())) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]connector not initialized\n\0".as_ptr()) as *const u8), ((b"sde_kms_cont_splash_config\0".as_ptr()) as *const u8), (4256 as i32)) };
                mutex_unlock((((&raw mut ((*(dev)).mode_config).mutex)) as *mut mutex));
                return ((22 as i32)).wrapping_neg();
            }
            mutex_unlock((((&raw mut ((*(dev)).mode_config).mutex)) as *mut mutex));
            (*((*(crtc)).state)).encoder_mask = drm_encoder_mask(((encoder) as *const drm_encoder));
            (*((*(crtc)).state)).connector_mask = drm_connector_mask(((connector) as *const drm_connector));
            (*((*(connector)).state)).crtc = crtc;
            drm_mode = _sde_kms_get_splash_mode(sde_kms, connector, state);
            if (!(!(drm_mode).is_null())) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]drm_mode not found; handoff_type:%d\n\0".as_ptr()) as *const u8), ((b"sde_kms_cont_splash_config\0".as_ptr()) as *const u8), (4269 as i32), ((*(sde_kms)).splash_data).r#type) };
                return ((22 as i32)).wrapping_neg();
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"drm_mode->name:%s, type:0x%x, flags:0x%x, handoff_type:%d\n\0".as_ptr()) as *const u8), (((&raw mut (*(drm_mode)).name)) as *mut u8), (((*(drm_mode)).r#type) as i32), (*(drm_mode)).flags, ((*(sde_kms)).splash_data).r#type);
                } else {
                    (0 as i32);
                }
            }
            (*((*(crtc)).state)).active = ((1 as i32)) != 0;
            rc = drm_atomic_set_mode_for_crtc((*(crtc)).state, ((drm_mode) as *const drm_display_mode));
            if (rc) != 0 {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]Failed: set mode for crtc. rc = %d\n\0".as_ptr()) as *const u8), ((b"sde_kms_cont_splash_config\0".as_ptr()) as *const u8), (4281 as i32), rc) };
                return rc;
            }
            drm_mode_copy((((&raw mut (*((*(crtc)).state)).adjusted_mode)) as *mut drm_display_mode), ((drm_mode) as *const drm_display_mode));
            drm_mode_copy((((&raw mut (*(crtc)).mode)) as *mut drm_display_mode), ((drm_mode) as *const drm_display_mode));
            cstate = { {
}
((((((((*(crtc)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
            (*(cstate)).cont_splash_populated = ((1 as i32)) != 0;
            sde_encoder_update_caps_for_cont_splash(encoder, splash_display, ((1 as i32)) != 0);
            sde_crtc_update_cont_splash_settings(crtc);
            sde_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
            if ((!(sde_conn).is_null()) && ((((*(sde_conn)).ops).cont_splash_config).is_some())) {
                ((((*(sde_conn)).ops).cont_splash_config).unwrap_unchecked())((*(sde_conn)).display);
            }
            conn_state = { {
}
((((((((*(connector)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) };
            (*(conn_state)).cont_splash_populated = ((1 as i32)) != 0;
            rc = _sde_kms_update_planes_for_cont_splash(sde_kms, splash_display, crtc);
            if (rc) != 0 {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]Failed: updating plane status rc=%d\n\0".as_ptr()) as *const u8), ((b"sde_kms_cont_splash_config\0".as_ptr()) as *const u8), (4305 as i32), rc) };
                return rc;
            }
        }
    }
    return rc;
}

// source line 4313
unsafe extern "C" fn sde_kms_check_for_splash(mut kms: *mut msm_kms) -> bool {
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    if (!(!(kms).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid kms\n\0".as_ptr()) as *const u8), ((b"sde_kms_check_for_splash\0".as_ptr()) as *const u8), (4318 as i32)) };
        return ((0 as i32)) != 0;
    }
    sde_kms = { {
}
(((((((kms) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_kms) };
    return ((if ((((*(sde_kms)).splash_data).num_splash_displays) == ((0 as u32))) { (0 as i32) } else { (1 as i32) })) != 0;
}

// source line 4326
unsafe extern "C" fn sde_kms_get_mixer_count(mut kms: *const msm_kms, mut mode: *const drm_display_mode, mut res: *const msm_resource_caps_info, mut num_lm: *mut u32) -> i32 {
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut mode_clock_hz: i64 = 0 as i64;
    let mut max_mdp_clock_hz: i64 = 0 as i64;
    let mut max_lm_width: i64 = 0 as i64;
    let mut hdisplay_fp: i64 = 0 as i64;
    let mut htotal_fp: i64 = 0 as i64;
    let mut vtotal_fp: i64 = 0 as i64;
    let mut vrefresh_fp: i64 = 0 as i64;
    let mut mdp_fudge_factor: i64 = 0 as i64;
    let mut num_lm_fp: i64 = 0 as i64;
    let mut lm_clk_fp: i64 = 0 as i64;
    let mut lm_width_fp: i64 = 0 as i64;
    let mut rc: i32 = 0 as i32;
    '__lbl_error: {
        mode_clock_hz = (0 as i64);
        max_mdp_clock_hz = (0 as i64);
        max_lm_width = (0 as i64);
        hdisplay_fp = (0 as i64);
        htotal_fp = (0 as i64);
        vtotal_fp = (0 as i64);
        vrefresh_fp = (0 as i64);
        mdp_fudge_factor = (0 as i64);
        num_lm_fp = (0 as i64);
        lm_clk_fp = (0 as i64);
        lm_width_fp = (0 as i64);
        rc = (0 as i32);
        if (!(!(num_lm).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid num_lm pointer\n\0".as_ptr()) as *const u8), ((b"sde_kms_get_mixer_count\0".as_ptr()) as *const u8), (4345 as i32)) };
            return ((22 as i32)).wrapping_neg();
        }
        (*(num_lm)) = (((1 as i32)) as u32);
        if (((((!(!(kms).is_null()))) || ((!(!(mode).is_null()))))) || ((!(!(res).is_null())))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid input args\n\0".as_ptr()) as *const u8), ((b"sde_kms_get_mixer_count\0".as_ptr()) as *const u8), (4352 as i32)) };
            return ((22 as i32)).wrapping_neg();
        }
        sde_kms = { {
}
(((((((kms) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_kms) };
        max_mdp_clock_hz = drm_int2fixp(((((*(sde_kms)).perf).max_core_clk_rate) as i32));
        max_lm_width = drm_int2fixp((((*(res)).max_mixer_width) as i32));
        hdisplay_fp = drm_int2fixp((((*(mode)).hdisplay) as i32));
        htotal_fp = drm_int2fixp((((*(mode)).htotal) as i32));
        vtotal_fp = drm_int2fixp((((*(mode)).vtotal) as i32));
        vrefresh_fp = drm_int2fixp(drm_mode_vrefresh(mode));
        mdp_fudge_factor = drm_fixp_from_fraction((((105 as i32)) as i64), (((100 as i32)) as i64));
        mode_clock_hz = drm_fixp_mul(htotal_fp, vtotal_fp);
        mode_clock_hz = drm_fixp_mul(mode_clock_hz, vrefresh_fp);
        mode_clock_hz = drm_fixp_mul(mode_clock_hz, mdp_fudge_factor);
        if ((((mode_clock_hz) > (max_mdp_clock_hz))) || (((hdisplay_fp) > (max_lm_width)))) {
            (*(num_lm)) = (0 as u32);
            '__kf_loop_1: loop {
                '__kf_dw_1: {
                    { let __lp = (num_lm) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((2 as i32)) as u32)); *__lp = __nv; __nv };
                    num_lm_fp = drm_int2fixp((((*(num_lm))) as i32));
                    lm_clk_fp = drm_fixp_div(mode_clock_hz, num_lm_fp);
                    lm_width_fp = drm_fixp_div(hdisplay_fp, num_lm_fp);
                    if (((*(num_lm))) > ((((4 as i32)) as u32))) {
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_error;
                    }
                }
                if !(((((lm_clk_fp) > (max_mdp_clock_hz))) || (((lm_width_fp) > (max_lm_width))))) { break '__kf_loop_1; }
            }
            mode_clock_hz = lm_clk_fp;
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[%s] h=%d v=%d fps=%d lm=%d mode_clk=%u max_clk=%llu\n\0".as_ptr()) as *const u8), (((&raw const (*(mode)).name)) as *const u8), (((*(mode)).htotal) as i32), (((*(mode)).vtotal) as i32), drm_mode_vrefresh(mode), (*(num_lm)), drm_fixp2int(mode_clock_hz), ((*(sde_kms)).perf).max_core_clk_rate);
            } else {
                (0 as i32);
            }
        }
        return (0 as i32);
    } // label: error
    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]required mode clk exceeds max mdp clk\n\0".as_ptr()) as *const u8), ((b"sde_kms_get_mixer_count\0".as_ptr()) as *const u8), (4397 as i32)) };
    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error][%s] h=%d v=%d fps=%d lm=%d mode_clk=%u max_clk=%llu\n\0".as_ptr()) as *const u8), ((b"sde_kms_get_mixer_count\0".as_ptr()) as *const u8), (4401 as i32), (((&raw const (*(mode)).name)) as *const u8), (((*(mode)).htotal) as i32), (((*(mode)).vtotal) as i32), drm_mode_vrefresh(mode), (*(num_lm)), drm_fixp2int(mode_clock_hz), ((*(sde_kms)).perf).max_core_clk_rate) };
    return rc;
    0 as i32
}

// source line 4405
unsafe extern "C" fn sde_kms_get_dsc_count(mut kms: *const msm_kms, mut hdisplay: u32, mut num_dsc: *mut u32) -> i32 {
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut max_dsc_width: u32 = 0 as u32;
    if (!(!(num_dsc).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid num_dsc pointer\n\0".as_ptr()) as *const u8), ((b"sde_kms_get_dsc_count\0".as_ptr()) as *const u8), (4412 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    (*(num_dsc)) = (0 as u32);
    if (((!(!(kms).is_null()))) || ((!((hdisplay) != 0)))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid input args\n\0".as_ptr()) as *const u8), ((b"sde_kms_get_dsc_count\0".as_ptr()) as *const u8), (4418 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    sde_kms = { {
}
(((((((kms) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_kms) };
    max_dsc_width = (*((*(sde_kms)).catalog)).max_dsc_width;
    (*(num_dsc)) = { let __a: u32 = ((((hdisplay).wrapping_add(max_dsc_width))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = max_dsc_width; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"h=%d, max_dsc_width=%d, num_dsc=%d\n\0".as_ptr()) as *const u8), hdisplay, max_dsc_width, (*(num_dsc)));
        } else {
            (0 as i32);
        }
    }
    return (0 as i32);
}

// source line 4433
unsafe extern "C" fn sde_kms_in_trusted_vm(mut kms: *const msm_kms) -> bool {
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    if (!(!(kms).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid kms\n\0".as_ptr()) as *const u8), ((b"sde_kms_in_trusted_vm\0".as_ptr()) as *const u8), (4438 as i32)) };
        return ((0 as i32)) != 0;
    }
    sde_kms = { {
}
(((((((kms) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_kms) };
    return sde_in_trusted_vm(((sde_kms) as *const sde_kms));
}

// source line 4447
unsafe extern "C" fn _sde_kms_null_commit(mut dev: *mut drm_device, mut enc: *mut drm_encoder) -> i32 {
    let mut ctx: drm_modeset_acquire_ctx = core::mem::zeroed::<drm_modeset_acquire_ctx>();
    let mut state: *mut drm_atomic_commit = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_atomic_commit);
    let mut retry_cnt: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut __ret_warn_on: i32 = 0 as i32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_atomic_commit);
                retry_cnt = (0 as i32);
                ret = (0 as i32);
                drm_modeset_acquire_init((((&raw mut (ctx))) as *mut drm_modeset_acquire_ctx), (0 as u32));
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: retry
            1 => {
                ret = drm_modeset_lock_all_ctx(dev, (((&raw mut (ctx))) as *mut drm_modeset_acquire_ctx));
                if ((((ret) == (((35 as i32)).wrapping_neg()))) && (((retry_cnt) < ((20 as i32))))) {
                    drm_modeset_backoff((((&raw mut (ctx))) as *mut drm_modeset_acquire_ctx));
                    { let __old = retry_cnt; let __nv = (__old).wrapping_add(1); retry_cnt = __nv; __old };
                    udelay((((500 as i32)) as u64));
                    __kforge_lbl = 1; continue '__kforge_sm;
                } else {
                    if ({ let mut __ret_warn_on: i32 = (((!((!((ret) != 0))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_drm_c0_sde_kms_19();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
                        __kforge_lbl = 2; continue '__kforge_sm;
                    }
                }
                state = drm_atomic_commit_alloc(dev);
                if (!(!(state).is_null())) {
                    __drm_err(((b"failed to allocate atomic state, %d\n\0".as_ptr()) as *const u8), ret);
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                (*(state)).acquire_ctx = (((&raw mut (ctx))) as *mut drm_modeset_acquire_ctx);
                ret = sde_kms_set_crtc_for_conn(dev, enc, state);
                if (ret) != 0 {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                ret = drm_atomic_commit(state);
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]Error %d doing the atomic commit\n\0".as_ptr()) as *const u8), ((b"_sde_kms_null_commit\0".as_ptr()) as *const u8), (4482 as i32), ret) };
                }
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: end
            2 => {
                if !(state).is_null() {
                    drm_atomic_commit_put(state);
                }
                drm_modeset_drop_locks((((&raw mut (ctx))) as *mut drm_modeset_acquire_ctx));
                drm_modeset_acquire_fini((((&raw mut (ctx))) as *mut drm_modeset_acquire_ctx));
                return ret;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 4495
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_kms_display_early_wakeup(mut dev: *mut drm_device, mut connector_id: i32) {
    let mut conn_iter: drm_connector_list_iter = core::mem::zeroed::<drm_connector_list_iter>();
    let mut conn: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut drm_enc: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    drm_connector_list_iter_begin(dev, (((&raw mut (conn_iter))) as *mut drm_connector_list_iter));
    '__kf_loop_1: while !({ let __v: *mut drm_connector = drm_connector_list_iter_next((((&raw mut (conn_iter))) as *mut drm_connector_list_iter)); conn = __v; __v }).is_null() {
        if ((((((connector_id) as u32)) != ((4294967295 as u32)))) && (((((connector_id) as u32)) != (((*(conn)).base).id)))) {
            continue '__kf_loop_1;
        }
        if ((!((*(conn)).state).is_null()) && (!((*((*(conn)).state)).best_encoder).is_null())) {
            drm_enc = (*((*(conn)).state)).best_encoder;
        } else {
            drm_enc = (*(conn)).encoder;
        }
        if !(drm_enc).is_null() {
            sde_encoder_early_wakeup(drm_enc);
        }
    }
    drm_connector_list_iter_end((((&raw mut (conn_iter))) as *mut drm_connector_list_iter));
}

// source line 4521
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_kms_display_early_ept_hint(mut dev: *mut drm_device, mut connector_id: i32, mut frame_interval: u64, mut ept_ns: u64) {
    let mut conn_iter: drm_connector_list_iter = core::mem::zeroed::<drm_connector_list_iter>();
    let mut conn: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut drm_enc: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    trace_tracing_mark_write((((66 as i32)) as u8), ((get_current()) as *const task_struct), ((b"early_ept_hint\0".as_ptr()) as *const u8), (0 as i32));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_kms_display_early_ept_hint\0".as_ptr()) as *const u8), (4530 as i32), ((-1i128) as i32), connector_id, frame_interval, ept_ns, ((ept_ns) >> (((32 as i32)) as u32)), (3235823343 as u32));
    drm_connector_list_iter_begin(dev, (((&raw mut (conn_iter))) as *mut drm_connector_list_iter));
    '__kf_loop_1: while !({ let __v: *mut drm_connector = drm_connector_list_iter_next((((&raw mut (conn_iter))) as *mut drm_connector_list_iter)); conn = __v; __v }).is_null() {
        if ((((((connector_id) as u32)) != ((4294967295 as u32)))) && (((((connector_id) as u32)) != (((*(conn)).base).id)))) {
            continue '__kf_loop_1;
        }
        c_conn = { {
}
(((((((conn) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
        if (((!(!(c_conn).is_null()))) || ((((*(c_conn)).connector_type) != ((16 as i32))))) {
            continue '__kf_loop_1;
        }
        if ((!((*(conn)).state).is_null()) && (!((*((*(conn)).state)).best_encoder).is_null())) {
            drm_enc = (*((*(conn)).state)).best_encoder;
        } else {
            drm_enc = (*(conn)).encoder;
        }
        sde_encoder_early_ept_hint(drm_enc, frame_interval, ept_ns);
    }
    drm_connector_list_iter_end((((&raw mut (conn_iter))) as *mut drm_connector_list_iter));
    trace_tracing_mark_write((((69 as i32)) as u8), ((get_current()) as *const task_struct), ((b"early_ept_hint\0".as_ptr()) as *const u8), (0 as i32));
}

// source line 4556
unsafe extern "C" fn sde_kms_trigger_null_flush(mut kms: *mut msm_kms) -> i32 {
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut splash_display: *mut sde_splash_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_splash_display);
    let mut crtc: *mut drm_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    if (!(!(kms).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid kms\n\0".as_ptr()) as *const u8), ((b"sde_kms_trigger_null_flush\0".as_ptr()) as *const u8), (4564 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    sde_kms = { {
}
(((((((kms) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_kms) };
    if (!((((*(sde_kms)).splash_data).num_splash_displays) != 0)) {
        return (0 as i32);
    }
    if (((((*(sde_kms)).dsi_display_count) as u32)) == (((*(sde_kms)).splash_data).num_splash_displays)) {
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            splash_display = (((((((&raw mut ((*(sde_kms)).splash_data).splash_display)) as *mut sde_splash_display)).wrapping_offset((i) as isize))) as *mut sde_splash_display);
            if ((((((*(splash_display)).cont_splash_enabled) as i32)) != 0) && (!((*(splash_display)).encoder).is_null())) {
                crtc = (*((*(splash_display)).encoder)).crtc;
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"triggering null commit on enc:%d\n\0".as_ptr()) as *const u8), (if !((*(splash_display)).encoder).is_null() { ((*((*(splash_display)).encoder)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
                    } else {
                        (0 as i32);
                    }
                }
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_kms_trigger_null_flush\0".as_ptr()) as *const u8), (4589 as i32), ((-1i128) as i32), (if !((*(splash_display)).encoder).is_null() { ((*((*(splash_display)).encoder)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (4369 as i32), (3235823343 as u32));
                rc = _sde_kms_null_commit((*(sde_kms)).dev, (*(splash_display)).encoder);
                if (((!((rc) != 0))) && (!(crtc).is_null())) {
                    sde_kms_cancel_delayed_work(crtc);
                }
                if (rc) != 0 {
                    __drm_err(((b"null flush commit failure during lastclose\n\0".as_ptr()) as *const u8));
                }
            }
        }
    }
    return (0 as i32);
}

// source line 4602
unsafe extern "C" fn _sde_kms_pm_suspend_idle_helper(mut sde_kms: *mut sde_kms, mut dev: *mut device) {
    let mut ret: i32 = 0 as i32;
    let mut crtc_id: i32 = (0 as i32);
    let mut ddev: *mut drm_device = ((dev_get_drvdata(((dev) as *const device))) as *mut drm_device);
    let mut conn: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut conn_iter: drm_connector_list_iter = core::mem::zeroed::<drm_connector_list_iter>();
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut r#priv: *mut msm_drm_private = (((*((*(sde_kms)).dev)).dev_private) as *mut msm_drm_private);
    drm_connector_list_iter_begin(ddev, (((&raw mut (conn_iter))) as *mut drm_connector_list_iter));
    '__kf_loop_1: while !({ let __v: *mut drm_connector = drm_connector_list_iter_next((((&raw mut (conn_iter))) as *mut drm_connector_list_iter)); conn = __v; __v }).is_null() {
        let mut lp: u64 = 0 as u64;
        if ((!(conn).is_null()) && (!((*(conn)).encoder).is_null())) {
            sde_enc = { {
}
((((((((*(conn)).encoder) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
        }
        lp = sde_connector_get_lp(conn);
        if ((lp) != ((((2 as i32)) as u64))) {
            continue '__kf_loop_1;
        }
        if sde_encoder_in_clone_mode((*(conn)).encoder) {
            continue '__kf_loop_1;
        }
        crtc_id = ((drm_crtc_index((((*((*(conn)).state)).crtc) as *const drm_crtc))) as i32);
        if !(((*((((&raw mut (*(r#priv)).disp_thread)) as *mut msm_drm_thread)).wrapping_offset((crtc_id) as isize))).thread).is_null() {
            kthread_flush_worker((((&raw mut ((*((((&raw mut (*(r#priv)).disp_thread)) as *mut msm_drm_thread)).wrapping_offset((crtc_id) as isize))).worker)) as *mut kthread_worker));
        }
        ret = sde_encoder_wait_for_event((*(conn)).encoder, (((1 as i32)) as u32));
        if (((ret) != 0) && (((ret) != (((11 as i32)).wrapping_neg())))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error][conn: %d] wait for commit done returned %d\n\0".as_ptr()) as *const u8), ((b"_sde_kms_pm_suspend_idle_helper\0".as_ptr()) as *const u8), (4636 as i32), ((*(conn)).base).id, ret) };
        } else {
            if (!((ret) != 0)) {
                if !(((*((((&raw mut (*(r#priv)).event_thread)) as *mut msm_drm_thread)).wrapping_offset((crtc_id) as isize))).thread).is_null() {
                    kthread_flush_worker((((&raw mut ((*((((&raw mut (*(r#priv)).event_thread)) as *mut msm_drm_thread)).wrapping_offset((crtc_id) as isize))).worker)) as *mut kthread_worker));
                }
                if !(sde_enc).is_null() {
                    kthread_mod_delayed_work((((&raw mut ((*((((&raw mut (*(r#priv)).disp_thread)) as *mut msm_drm_thread)).wrapping_offset((crtc_id) as isize))).worker)) as *mut kthread_worker), (((&raw mut (*(sde_enc)).delayed_off_work)) as *mut kthread_delayed_work), (0 as u64));
                } else {
                    sde_encoder_idle_request((*(conn)).encoder);
                }
            }
        }
    }
    drm_connector_list_iter_end((((&raw mut (conn_iter))) as *mut drm_connector_list_iter));
    msm_atomic_flush_display_threads(r#priv);
}

// source line 4653
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_kms_get_msm_mode(mut conn_state: *mut drm_connector_state) -> *mut msm_display_mode {
    let mut sde_conn_state: *mut sde_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector_state);
    if (!(!(conn_state).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_display_mode);
    }
    sde_conn_state = { {
}
(((((((conn_state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) };
    return (((&raw mut (*(sde_conn_state)).msm_mode)) as *mut msm_display_mode);
}

// source line 4664
unsafe extern "C" fn sde_kms_pm_suspend(mut dev: *mut device) -> i32 {
    let mut ddev: *mut drm_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_device);
    let mut ctx: drm_modeset_acquire_ctx = core::mem::zeroed::<drm_modeset_acquire_ctx>();
    let mut conn: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut enc: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    let mut conn_iter: drm_connector_list_iter = core::mem::zeroed::<drm_connector_list_iter>();
    let mut state: *mut drm_atomic_commit = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_atomic_commit);
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut ret: i32 = 0 as i32;
    let mut num_crtcs: i32 = 0 as i32;
    let mut crtc_state: *mut drm_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc_state);
    let mut lp: u64 = 0 as u64;
    let mut display_mode_active: bool = false;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_atomic_commit);
                ret = (0 as i32);
                num_crtcs = (0 as i32);
                if (!(!(dev).is_null())) {
                    return ((22 as i32)).wrapping_neg();
                }
                ddev = ((dev_get_drvdata(((dev) as *const device))) as *mut drm_device);
                if (((!(!(ddev).is_null()))) || ((!(!((if ((!(ddev).is_null()) && (!((*(ddev)).dev_private).is_null())) { (*((((*(ddev)).dev_private) as *mut msm_drm_private))).kms } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_kms) })).is_null())))) {
                    return ((22 as i32)).wrapping_neg();
                }
                sde_kms = { {
}
((((((((if ((!(ddev).is_null()) && (!((*(ddev)).dev_private).is_null())) { (*((((*(ddev)).dev_private) as *mut msm_drm_private))).kms } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_kms) })) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_kms) };
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_kms_pm_suspend\0".as_ptr()) as *const u8), (4683 as i32), ((-1i128) as i32), (0 as i32), (3235823343 as u32));
                drm_kms_helper_poll_disable(ddev);
                {
                    enc = { {
}
((((((((*((((&raw mut ((*(ddev)).mode_config).encoder_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) };
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut drm_encoder = { {
}
(((((((((*(enc)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) }; enc = __v; __v }; }
                        if !((!((list_is_head((((((&raw mut (*(enc)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*(ddev)).mode_config).encoder_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                        if (((sde_encoder_in_cont_splash(enc)) != 0) && (!((*(enc)).crtc).is_null())) {
                            {
                                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"skip PM suspend, splash is enabled on enc:%d\n\0".as_ptr()) as *const u8), (if !(enc).is_null() { ((*(enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
                                } else {
                                    (0 as i32);
                                }
                            }
                            sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_kms_pm_suspend\0".as_ptr()) as *const u8), (4696 as i32), ((-1i128) as i32), (if !(enc).is_null() { ((*(enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (8738 as i32), (3235823343 as u32));
                            return ((22 as i32)).wrapping_neg();
                        }
                    }
                }
                drm_modeset_acquire_init((((&raw mut (ctx))) as *mut drm_modeset_acquire_ctx), (0 as u32));
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: retry
            1 => {
                ret = drm_modeset_lock_all_ctx(ddev, (((&raw mut (ctx))) as *mut drm_modeset_acquire_ctx));
                if (ret) != 0 {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                if !((*(sde_kms)).suspend_state).is_null() {
                    drm_atomic_commit_put((*(sde_kms)).suspend_state);
                }
                (*(sde_kms)).suspend_state = drm_atomic_helper_duplicate_state(ddev, (((&raw mut (ctx))) as *mut drm_modeset_acquire_ctx));
                if IS_ERR_OR_NULL((((*(sde_kms)).suspend_state) as *const core::ffi::c_void)) {
                    ret = ((__kforge_ptr_err((((*(sde_kms)).suspend_state) as *const core::ffi::c_void))) as i32);
                    __drm_err(((b"failed to back up suspend state, %d\n\0".as_ptr()) as *const u8), ret);
                    (*(sde_kms)).suspend_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_atomic_commit);
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                state = drm_atomic_commit_alloc(ddev);
                if (!(!(state).is_null())) {
                    ret = ((12 as i32)).wrapping_neg();
                    __drm_err(((b"failed to allocate crtc disable state, %d\n\0".as_ptr()) as *const u8), ret);
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                (*(state)).acquire_ctx = (((&raw mut (ctx))) as *mut drm_modeset_acquire_ctx);
                drm_connector_list_iter_begin(ddev, (((&raw mut (conn_iter))) as *mut drm_connector_list_iter));
                '__kf_loop_2: while !({ let __v: *mut drm_connector = drm_connector_list_iter_next((((&raw mut (conn_iter))) as *mut drm_connector_list_iter)); conn = __v; __v }).is_null() {
                    if (((((((!(!((*(conn)).state).is_null()))) || ((!(!((*((*(conn)).state)).crtc).is_null()))))) || ((((*(conn)).dpms) != ((0 as i32)))))) || ((((sde_encoder_in_clone_mode((*(conn)).encoder)) as i32)) != 0)) {
                        continue '__kf_loop_2;
                    }
                    display_mode_active = (((((sde_encoder_check_curr_mode((*(conn)).encoder, (((1 as i32)) as u32))) as i32)) != 0) && ((!(sde_encoder_in_video_psr((*(conn)).encoder)))));
                    lp = sde_connector_get_lp(conn);
                    if ((((lp) == ((((1 as i32)) as u64)))) && ((!(display_mode_active)))) {
                        ret = sde_connector_set_property_for_commit(conn, state, (((32 as i32)) as u32), (((2 as i32)) as u64));
                        if (ret) != 0 {
                            __drm_err(((b"failed to set lp2 for conn %d\n\0".as_ptr()) as *const u8), ((*(conn)).base).id);
                            drm_connector_list_iter_end((((&raw mut (conn_iter))) as *mut drm_connector_list_iter));
                            __kforge_lbl = 2; continue '__kforge_sm;
                        }
                    }
                    if ((((lp) != ((((2 as i32)) as u64)))) || ((((display_mode_active) as i32)) != 0)) {
                        crtc_state = drm_atomic_get_crtc_state(state, (*((*(conn)).state)).crtc);
                        if IS_ERR_OR_NULL(((crtc_state) as *const core::ffi::c_void)) {
                            __drm_err(((b"failed to get crtc %d state\n\0".as_ptr()) as *const u8), ((*((*((*(conn)).state)).crtc)).base).id);
                            drm_connector_list_iter_end((((&raw mut (conn_iter))) as *mut drm_connector_list_iter));
                            ret = ((22 as i32)).wrapping_neg();
                            __kforge_lbl = 2; continue '__kforge_sm;
                        }
                        if ((((lp) != ((((1 as i32)) as u64)))) || ((((display_mode_active) as i32)) != 0)) {
                            (*(crtc_state)).active = ((0 as i32)) != 0;
                        }
                        { let __old = num_crtcs; let __nv = (__old).wrapping_add(1); num_crtcs = __nv; __nv };
                    }
                }
                drm_connector_list_iter_end((((&raw mut (conn_iter))) as *mut drm_connector_list_iter));
                if ((num_crtcs) == ((0 as i32))) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"all crtcs are already in the off state\n\0".as_ptr()) as *const u8));
                    (*(sde_kms)).suspend_block = ((1 as i32)) != 0;
                    _sde_kms_pm_suspend_idle_helper(sde_kms, dev);
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                ret = drm_atomic_commit(state);
                if ((ret) < ((0 as i32))) {
                    __drm_err(((b"failed to disable crtcs, %d\n\0".as_ptr()) as *const u8), ret);
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                (*(sde_kms)).suspend_block = ((1 as i32)) != 0;
                _sde_kms_pm_suspend_idle_helper(sde_kms, dev);
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: unlock
            2 => {
                if !(state).is_null() {
                    drm_atomic_commit_put(state);
                    state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_atomic_commit);
                }
                if ((ret) == (((35 as i32)).wrapping_neg())) {
                    drm_modeset_backoff((((&raw mut (ctx))) as *mut drm_modeset_acquire_ctx));
                    __kforge_lbl = 1; continue '__kforge_sm;
                }
                if (((((ret) != 0) || ((!((num_crtcs) != 0))))) && (!((*(sde_kms)).suspend_state).is_null())) {
                    drm_atomic_commit_put((*(sde_kms)).suspend_state);
                    (*(sde_kms)).suspend_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_atomic_commit);
                }
                drm_modeset_drop_locks((((&raw mut (ctx))) as *mut drm_modeset_acquire_ctx));
                drm_modeset_acquire_fini((((&raw mut (ctx))) as *mut drm_modeset_acquire_ctx));
                pm_runtime_put_sync(dev);
                pm_runtime_get_noresume(dev);
                if (*(sde_kms)).pm_suspend_clk_dump {
                    _sde_kms_dump_clks_state(sde_kms);
                }
                return ret;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 4829
unsafe extern "C" fn sde_kms_pm_resume(mut dev: *mut device) -> i32 {
    let mut ddev: *mut drm_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_device);
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut enc: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    let mut ctx: drm_modeset_acquire_ctx = core::mem::zeroed::<drm_modeset_acquire_ctx>();
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut __ret_warn_on: i32 = 0 as i32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                if (!(!(dev).is_null())) {
                    return ((22 as i32)).wrapping_neg();
                }
                ddev = ((dev_get_drvdata(((dev) as *const device))) as *mut drm_device);
                if (((!(!(ddev).is_null()))) || ((!(!((if ((!(ddev).is_null()) && (!((*(ddev)).dev_private).is_null())) { (*((((*(ddev)).dev_private) as *mut msm_drm_private))).kms } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_kms) })).is_null())))) {
                    return ((22 as i32)).wrapping_neg();
                }
                sde_kms = { {
}
((((((((if ((!(ddev).is_null()) && (!((*(ddev)).dev_private).is_null())) { (*((((*(ddev)).dev_private) as *mut msm_drm_private))).kms } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_kms) })) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_kms) };
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_kms_pm_resume\0".as_ptr()) as *const u8), (4846 as i32), ((-1i128) as i32), (((((*(sde_kms)).suspend_state) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_atomic_commit)))) as i32), (3235823343 as u32));
                {
                    enc = { {
}
((((((((*((((&raw mut ((*(ddev)).mode_config).encoder_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) };
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut drm_encoder = { {
}
(((((((((*(enc)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) }; enc = __v; __v }; }
                        if !((!((list_is_head((((((&raw mut (*(enc)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*(ddev)).mode_config).encoder_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                        if (((sde_encoder_in_cont_splash(enc)) != 0) && (!((*(enc)).crtc).is_null())) {
                            {
                                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"skip PM resume entry splash is enabled on enc:%d\n\0".as_ptr()) as *const u8), (if !(enc).is_null() { ((*(enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
                                } else {
                                    (0 as i32);
                                }
                            }
                            sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_kms_pm_resume\0".as_ptr()) as *const u8), (4851 as i32), ((-1i128) as i32), (if !(enc).is_null() { ((*(enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (8738 as i32), (3235823343 as u32));
                            return ((22 as i32)).wrapping_neg();
                        }
                    }
                }
                if !((*(sde_kms)).suspend_state).is_null() {
                    drm_mode_config_reset(ddev);
                }
                drm_modeset_acquire_init((((&raw mut (ctx))) as *mut drm_modeset_acquire_ctx), (0 as u32));
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: retry
            1 => {
                ret = drm_modeset_lock_all_ctx(ddev, (((&raw mut (ctx))) as *mut drm_modeset_acquire_ctx));
                if ((ret) == (((35 as i32)).wrapping_neg())) {
                    drm_modeset_backoff((((&raw mut (ctx))) as *mut drm_modeset_acquire_ctx));
                    __kforge_lbl = 1; continue '__kforge_sm;
                } else {
                    if ({ let mut __ret_warn_on: i32 = (((!((!((ret) != 0))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_drm_c0_sde_kms_20();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
                        __kforge_lbl = 2; continue '__kforge_sm;
                    }
                }
                (*(sde_kms)).suspend_block = ((0 as i32)) != 0;
                if !((*(sde_kms)).suspend_state).is_null() {
                    (*((*(sde_kms)).suspend_state)).acquire_ctx = (((&raw mut (ctx))) as *mut drm_modeset_acquire_ctx);
                    {
                        i = (0 as i32);
                        let mut __kf_first_2: bool = true;
                        '__kf_loop_2: loop {
                            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((i) < ((5 as i32)))) { break '__kf_loop_2; }
                            ret = drm_atomic_helper_commit_duplicated_state((*(sde_kms)).suspend_state, (((&raw mut (ctx))) as *mut drm_modeset_acquire_ctx));
                            if ((ret) != (((35 as i32)).wrapping_neg())) {
                                break '__kf_loop_2;
                            }
                            drm_modeset_backoff((((&raw mut (ctx))) as *mut drm_modeset_acquire_ctx));
                        }
                    }
                    if ((ret) < ((0 as i32))) {
                        __drm_err(((b"failed to restore state, %d\n\0".as_ptr()) as *const u8), ret);
                    }
                    drm_atomic_commit_put((*(sde_kms)).suspend_state);
                    (*(sde_kms)).suspend_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_atomic_commit);
                }
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: end
            2 => {
                drm_modeset_drop_locks((((&raw mut (ctx))) as *mut drm_modeset_acquire_ctx));
                drm_modeset_acquire_fini((((&raw mut (ctx))) as *mut drm_modeset_acquire_ctx));
                drm_kms_helper_poll_enable(ddev);
                return (0 as i32);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 4938
unsafe extern "C" fn _sde_kms_mmu_destroy(mut sde_kms: *mut sde_kms) -> i32 {
    let mut i: i32 = 0 as i32;
    {
        i = (((3 as u64)) as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
            if !(((i) >= ((0 as i32)))) { break '__kf_loop_1; }
            if (!(!((*((((&raw mut (*(sde_kms)).aspace)) as *mut *mut msm_gem_address_space)).wrapping_offset((i) as isize))).is_null())) {
                continue '__kf_loop_1;
            }
            msm_gem_address_space_put((*((((&raw mut (*(sde_kms)).aspace)) as *mut *mut msm_gem_address_space)).wrapping_offset((i) as isize)));
            (*((((&raw mut (*(sde_kms)).aspace)) as *mut *mut msm_gem_address_space)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_gem_address_space);
        }
    }
    return (0 as i32);
}

// source line 4953
unsafe extern "C" fn _sde_kms_mmu_init(mut sde_kms: *mut sde_kms) -> i32 {
    let mut mmu: *mut msm_mmu = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_mmu);
    let mut res: *mut resource = (core::ptr::null_mut::<core::ffi::c_void>() as *mut resource);
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut aspace: *mut msm_gem_address_space = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_gem_address_space);
    '__lbl_fail: {
        '__lbl_enable_trans_fail: {
            if (((((!(!(sde_kms).is_null()))) || ((!(!((*(sde_kms)).dev).is_null()))))) || ((!(!((*((*(sde_kms)).dev)).dev).is_null())))) {
                return ((22 as i32)).wrapping_neg();
            }
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
                    mmu = msm_smmu_new((*((*(sde_kms)).dev)).dev, ((i) as u32));
                    if __kforge_is_err(((mmu) as *const core::ffi::c_void)) {
                        ret = ((__kforge_ptr_err(((mmu) as *const core::ffi::c_void))) as i32);
                        {
                            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"failed to init iommu id %d: rc:%d\n\0".as_ptr()) as *const u8), i, ret);
                            } else {
                                (0 as i32);
                            }
                        }
                        continue '__kf_loop_1;
                    }
                    aspace = msm_gem_smmu_address_space_create((*(sde_kms)).dev, mmu, ((b"sde\0".as_ptr()) as *const u8));
                    if __kforge_is_err(((aspace) as *const core::ffi::c_void)) {
                        ret = ((__kforge_ptr_err(((aspace) as *const core::ffi::c_void))) as i32);
                        (((*((*(mmu)).funcs)).destroy).unwrap_unchecked())(mmu);
                        break '__lbl_fail;
                    }
                    (*((((&raw mut (*(sde_kms)).aspace)) as *mut *mut msm_gem_address_space)).wrapping_offset((i) as isize)) = aspace;
                    (*(aspace)).domain_attached = ((1 as i32)) != 0;
                    if ((((i) == ((0 as i32)))) && ((((*(sde_kms)).splash_data).num_splash_regions) != 0)) {
                        ret = _sde_kms_map_all_splash_regions(sde_kms);
                        if (ret) != 0 {
                            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to map ret:%d\n\0".as_ptr()) as *const u8), ((b"_sde_kms_mmu_init\0".as_ptr()) as *const u8), (4994 as i32), ret) };
                            break '__lbl_enable_trans_fail;
                        }
                    }
                    if ((((i) == ((0 as i32)))) && (((*((*(sde_kms)).catalog)).hw_fence_rev) != 0)) {
                        pdev = { {
}
((((((((*((*(sde_kms)).dev)).dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
                        res = platform_get_resource_byname(pdev, (((512 as i32)) as u32), ((b"ipcc_reg\0".as_ptr()) as *const u8));
                        if (!(!(res).is_null())) {
                            {
                                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"failed to get resource ipcc_reg, cannot map ipcc\n\0".as_ptr()) as *const u8));
                                } else {
                                    (0 as i32);
                                }
                            }
                            (*((*(sde_kms)).catalog)).hw_fence_rev = (0 as u32);
                        } else {
                            (*(sde_kms)).ipcc_base_addr = (*(res)).start;
                            ret = _sde_kms_one2one_mem_map_ipcc_reg(sde_kms, ((resource_size(((res) as *const resource))) as u32), (((((*(res)).start).wrapping_add((((((((262144 as i32)) as u32)).wrapping_mul((*((*(sde_kms)).catalog)).ipcc_protocol_id))) as u64)))).wrapping_add((((((((4096 as i32)) as u32)).wrapping_mul((*((*(sde_kms)).catalog)).ipcc_client_phys_id))) as u64))));
                            if (ret) != 0 {
                                (*((*(sde_kms)).catalog)).hw_fence_rev = (0 as u32);
                            }
                        }
                    }
                    ret = (((*((*(mmu)).funcs)).enable_smmu_translations).unwrap_unchecked())(mmu);
                    if (ret) != 0 {
                        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to enable_s1_translations ret:%d\n\0".as_ptr()) as *const u8), ((b"_sde_kms_mmu_init\0".as_ptr()) as *const u8), (5026 as i32), ret) };
                        break '__lbl_enable_trans_fail;
                    }
                }
            }
            ((*(sde_kms)).base).aspace = (*((((&raw mut (*(sde_kms)).aspace)) as *mut *mut msm_gem_address_space)).wrapping_offset(((0 as i32)) as isize));
            return (0 as i32);
        } // label: enable_trans_fail
        _sde_kms_unmap_all_splash_regions(sde_kms);
    } // label: fail
    _sde_kms_mmu_destroy(sde_kms);
    return ret;
    0 as i32
}

// source line 5052
unsafe extern "C" fn sde_kms_init_rot_sid_hw(mut sde_kms: *mut sde_kms) {
    if (((((!(!(sde_kms).is_null()))) || ((!(!((*(sde_kms)).hw_sid).is_null()))))) || ((((sde_in_trusted_vm(((sde_kms) as *const sde_kms))) as i32)) != 0)) {
        return;
    }
    sde_hw_set_rotator_sid((*(sde_kms)).hw_sid);
}

// source line 5060
unsafe extern "C" fn sde_kms_init_hw_fences(mut sde_kms: *mut sde_kms) {
    if (((!(!(sde_kms).is_null()))) || ((!(!((*(sde_kms)).hw_mdp).is_null())))) {
        return;
    }
    if (((*((*(sde_kms)).hw_mdp)).ops).setup_hw_fences).is_some() {
        ((((*((*(sde_kms)).hw_mdp)).ops).setup_hw_fences).unwrap_unchecked())((*(sde_kms)).hw_mdp, (*((*(sde_kms)).catalog)).ipcc_protocol_id, (*((*(sde_kms)).catalog)).ipcc_client_phys_id, (*(sde_kms)).ipcc_base_addr);
    }
}

// source line 5071
unsafe extern "C" fn sde_kms_init_shared_hw(mut sde_kms: *mut sde_kms) {
    if (((((!(!(sde_kms).is_null()))) || ((!(!((*(sde_kms)).hw_mdp).is_null()))))) || ((!(!((*(sde_kms)).catalog).is_null())))) {
        return;
    }
    if (((*((*(sde_kms)).hw_mdp)).ops).reset_ubwc).is_some() {
        ((((*((*(sde_kms)).hw_mdp)).ops).reset_ubwc).unwrap_unchecked())((*(sde_kms)).hw_mdp, (*(sde_kms)).catalog);
    }
}

// source line 5081
unsafe extern "C" fn sde_kms_reset_cesta_resource(mut sde_kms: *mut sde_kms) {
    if (((!(!((*(sde_kms)).hw_ctl_0).is_null()))) || ((!(!((*(sde_kms)).catalog).is_null())))) {
        return;
    }
    if (((*((*(sde_kms)).hw_ctl_0)).ops).reset_cesta_reserve).is_some() {
        ((((*((*(sde_kms)).hw_ctl_0)).ops).reset_cesta_reserve).unwrap_unchecked())((*(sde_kms)).hw_ctl_0, (*((*(sde_kms)).catalog)).ctl_count);
    }
}

// source line 5091
unsafe extern "C" fn _sde_kms_set_lutdma_vbif_remap(mut sde_kms: *mut sde_kms) {
    let mut qos_params: sde_vbif_set_qos_params = core::mem::zeroed::<sde_vbif_set_qos_params>();
    let mut catalog: *mut sde_mdss_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_mdss_cfg);
    if (!(!((*(sde_kms)).catalog).is_null())) {
        return;
    }
    catalog = (*(sde_kms)).catalog;
    memset((((((&raw mut (qos_params))) as *mut sde_vbif_set_qos_params)) as *mut core::ffi::c_void), (0 as i32), (20u64));
    (qos_params).vbif_idx = ((*(catalog)).dma_cfg).vbif_idx;
    (qos_params).xin_id = ((*(catalog)).dma_cfg).xin_id;
    (qos_params).clk_ctrl = ((*(catalog)).dma_cfg).clk_ctrl;
    (qos_params).client_type = (((3 as i32)) as u32);
    sde_vbif_set_qos_remap(sde_kms, (((&raw mut (qos_params))) as *mut sde_vbif_set_qos_params));
}

// source line 5110
unsafe extern "C" fn _sde_kms_active_override(mut sde_kms: *mut sde_kms, mut enable: bool) -> i32 {
    let mut uidle: *mut sde_hw_uidle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_uidle);
    if (!(!(sde_kms).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid kms\n\0".as_ptr()) as *const u8), ((b"_sde_kms_active_override\0".as_ptr()) as *const u8), (5115 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    uidle = (*(sde_kms)).hw_uidle;
    if ((!(uidle).is_null()) && ((((*(uidle)).ops).active_override_enable).is_some())) {
        ((((*(uidle)).ops).active_override_enable).unwrap_unchecked())(uidle, enable);
    }
    return (0 as i32);
}

// source line 5127
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_kms_cpu_vote_for_irq(mut sde_kms: *mut sde_kms, mut enable: bool) {
    let mut r#priv: *mut msm_drm_private = (((*((*(sde_kms)).dev)).dev_private) as *mut msm_drm_private);
    mutex_lock((((&raw mut ((*(r#priv)).phandle).phandle_lock)) as *mut mutex));
    if (((((enable) as i32)) != 0) && (((atomic_inc_return((((&raw mut (*(sde_kms)).irq_vote_count)) as *mut atomic_t))) == ((1 as i32))))) {
        _sde_kms_update_pm_qos_irq_request(sde_kms, (((((&raw mut (*(sde_kms)).irq_cpu_mask)) as *mut cpumask)) as *const cpumask));
    } else {
        if (((!(enable))) && (((atomic_dec_return((((&raw mut (*(sde_kms)).irq_vote_count)) as *mut atomic_t))) == ((0 as i32))))) {
            _sde_kms_remove_pm_qos_irq_request(sde_kms, (((((&raw mut (*(sde_kms)).irq_cpu_mask)) as *mut cpumask)) as *const cpumask));
        }
    }
    mutex_unlock((((&raw mut ((*(r#priv)).phandle).phandle_lock)) as *mut mutex));
}

// source line 5141
unsafe extern "C" fn sde_kms_irq_affinity_notify(mut affinity_notify: *mut irq_affinity_notify, mut mask: *const cpumask) {
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut sde_kms: *mut sde_kms = { {
}
(((((((affinity_notify) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((5864 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_kms) };
    if (((((!(!(sde_kms).is_null()))) || ((!(!((*(sde_kms)).dev).is_null()))))) || ((!(!((*((*(sde_kms)).dev)).dev_private).is_null())))) {
        return;
    }
    r#priv = (((*((*(sde_kms)).dev)).dev_private) as *mut msm_drm_private);
    mutex_lock((((&raw mut ((*(r#priv)).phandle).phandle_lock)) as *mut mutex));
    _sde_kms_remove_pm_qos_irq_request(sde_kms, (((((&raw mut (*(sde_kms)).irq_cpu_mask)) as *mut cpumask)) as *const cpumask));
    if (atomic_read((((((&raw mut (*(sde_kms)).irq_vote_count)) as *mut atomic_t)) as *const atomic_t))) != 0 {
        _sde_kms_update_pm_qos_irq_request(sde_kms, mask);
    }
    mutex_unlock((((&raw mut ((*(r#priv)).phandle).phandle_lock)) as *mut mutex));
}

// source line 5165
unsafe extern "C" fn sde_kms_irq_affinity_release(mut r#ref: *mut kref) {
}

// source line 5167
unsafe extern "C" fn sde_kms_handle_power_event(mut event_type: u32, mut usr: *mut core::ffi::c_void) {
    let mut sde_kms: *mut sde_kms = ((usr) as *mut sde_kms);
    let mut msm_kms: *mut msm_kms = (((&raw mut (*(sde_kms)).base)) as *mut msm_kms);
    if (!(!(sde_kms).is_null())) {
        return;
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"event_type:%d\n\0".as_ptr()) as *const u8), event_type);
        } else {
            (0 as i32);
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_kms_handle_power_event\0".as_ptr()) as *const u8), (5177 as i32), (4 as i32), event_type, (3235823343 as u32));
    if ((event_type) == ((((8 as i32)) as u32))) {
        sde_irq_update(msm_kms, ((1 as i32)) != 0);
        (*(sde_kms)).first_kickoff = ((1 as i32)) != 0;
        sde_kms_init_rot_sid_hw(sde_kms);
        sde_kms_init_hw_fences(sde_kms);
        if (((((*(sde_kms)).splash_data).num_splash_displays) != 0) || ((((sde_in_trusted_vm(((sde_kms) as *const sde_kms))) as i32)) != 0)) {
            return;
        }
        sde_vbif_init_memtypes(sde_kms);
        sde_kms_init_shared_hw(sde_kms);
        _sde_kms_set_lutdma_vbif_remap(sde_kms);
        sde_kms_reset_cesta_resource(sde_kms);
    } else {
        if ((event_type) == ((((1 as i32)) as u32))) {
            sde_irq_update(msm_kms, ((0 as i32)) != 0);
            (*(sde_kms)).first_kickoff = ((0 as i32)) != 0;
            if sde_in_trusted_vm(((sde_kms) as *const sde_kms)) {
                return;
            }
            _sde_kms_active_override(sde_kms, ((1 as i32)) != 0);
            sde_vbif_axi_halt_request(sde_kms);
        }
    }
}

// source line 5210
unsafe extern "C" fn sde_kms_pd_enable(mut genpd: *mut generic_pm_domain) -> i32 {
    let mut sde_kms: *mut sde_kms = { {
}
(((((((genpd) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((136 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_kms) };
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"\n\0".as_ptr()) as *const u8));
        } else {
            (0 as i32);
        }
    }
    rc = pm_runtime_resume_and_get((*((*(sde_kms)).dev)).dev);
    rc = (if ((rc) > ((0 as i32))) { (0 as i32) } else { rc });
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_kms_pd_enable\0".as_ptr()) as *const u8), (5220 as i32), ((-1i128) as i32), rc, (*(genpd)).device_count, (3235823343 as u32));
    return rc;
}

// source line 5225
unsafe extern "C" fn sde_kms_pd_disable(mut genpd: *mut generic_pm_domain) -> i32 {
    let mut sde_kms: *mut sde_kms = { {
}
(((((((genpd) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((136 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_kms) };
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"\n\0".as_ptr()) as *const u8));
        } else {
            (0 as i32);
        }
    }
    pm_runtime_put_sync((*((*(sde_kms)).dev)).dev);
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_kms_pd_disable\0".as_ptr()) as *const u8), (5233 as i32), ((-1i128) as i32), (*(genpd)).device_count, (3235823343 as u32));
    return (0 as i32);
}

// source line 5238
unsafe extern "C" fn _sde_kms_get_demura_plane_data(mut data: *mut sde_splash_data) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut ret: i32 = (0 as i32);
    let mut count: i32 = (0 as i32);
    let mut parent: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut r: resource = core::mem::zeroed::<resource>();
    let mut node_name: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut mem: *mut sde_splash_mem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_splash_mem);
    let mut splash_display: *mut sde_splash_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_splash_display);
    if (!(((*(data)).num_splash_displays) != 0)) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"no splash displays. skipping\n\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        return (0 as i32);
    }
    parent = of_find_node_by_path(((b"/reserved-memory\0".as_ptr()) as *const u8));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(data)).num_splash_displays))) { break '__kf_loop_1; }
            splash_display = (((((((&raw mut (*(data)).splash_display)) as *mut sde_splash_display)).wrapping_offset((i) as isize))) as *mut sde_splash_display);
            snprintf((((((((&raw mut (node_name))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), (((32 as i32)) as u64), ((b"demura_region_%d\0".as_ptr()) as *const u8), i);
            (*(splash_display)).demura = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_splash_mem);
            node = of_find_node_by_name(parent, (((((&raw mut (node_name))) as *mut u8)) as *const u8));
            if (!(!(node).is_null())) {
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"no Demura node %s! disp count: %d\n\0".as_ptr()) as *const u8), (((&raw mut (node_name))) as *mut u8), (*(data)).num_splash_displays);
                    } else {
                        (0 as i32);
                    }
                }
                continue '__kf_loop_1;
            } else {
                if (of_address_to_resource(node, (0 as i32), (((&raw mut (r))) as *mut resource))) != 0 {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid data for:%s\n\0".as_ptr()) as *const u8), ((b"_sde_kms_get_demura_plane_data\0".as_ptr()) as *const u8), (5272 as i32), (((&raw mut (node_name))) as *mut u8)) };
                    ret = ((22 as i32)).wrapping_neg();
                    break '__kf_loop_1;
                }
            }
            mem = (((((((&raw mut (*(data)).demura_mem)) as *mut sde_splash_mem)).wrapping_offset((i) as isize))) as *mut sde_splash_mem);
            (*(mem)).splash_buf_base = (r).start;
            (*(mem)).splash_buf_size = (((((((r).end).wrapping_sub((r).start))).wrapping_add((((1 as i32)) as u64)))) as u32);
            if (((!(((*(mem)).splash_buf_base) != 0))) && ((!(((*(mem)).splash_buf_size) != 0)))) {
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"dummy splash mem for disp %d. Skipping\n\0".as_ptr()) as *const u8), ((i).wrapping_add((1 as i32))));
                    } else {
                        (0 as i32);
                    }
                }
                continue '__kf_loop_1;
            } else {
                if (((!(((*(mem)).splash_buf_base) != 0))) || ((!(((*(mem)).splash_buf_size) != 0)))) {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]mem for disp %d invalid: add:%lx size:%u\n\0".as_ptr()) as *const u8), ((b"_sde_kms_get_demura_plane_data\0".as_ptr()) as *const u8), (5289 as i32), ((i).wrapping_add((1 as i32))), (*(mem)).splash_buf_base, (*(mem)).splash_buf_size) };
                    continue '__kf_loop_1;
                }
            }
            (*(mem)).ref_cnt = (0 as u32);
            (*(splash_display)).demura = mem;
            { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"demura mem for disp:%d add:%lx size:%u\n\0".as_ptr()) as *const u8), ((i).wrapping_add((1 as i32))), (*(mem)).splash_buf_base, (*(mem)).splash_buf_size);
                } else {
                    (0 as i32);
                }
            }
        }
    }
    if (((!((ret) != 0))) && ((!((count) != 0)))) {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"no demura regions for cont. splash found!\n\0".as_ptr()) as *const u8));
        } else {
            (0 as i32);
        }
    }
    return ret;
}

// source line 5308
unsafe extern "C" fn _sde_kms_get_splash_data(mut dev: *mut drm_device, mut data: *mut sde_splash_data) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut ret: i32 = (0 as i32);
    let mut parent: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut node1: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut r: resource = core::mem::zeroed::<resource>();
    let mut r1: resource = core::mem::zeroed::<resource>();
    let mut node_name: *const u8 = ((b"splash_region\0".as_ptr()) as *const u8);
    let mut mem: *mut sde_splash_mem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_splash_mem);
    let mut share_splash_mem: bool = ((0 as i32)) != 0;
    let mut num_displays: i32 = 0 as i32;
    let mut num_regions: i32 = 0 as i32;
    let mut splash_display: *mut sde_splash_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_splash_display);
    if !(of_find_node_with_property((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node), ((b"qcom,sde-emulated-env\0".as_ptr()) as *const u8))).is_null() {
        return (0 as i32);
    }
    if (!(!(data).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    memset(((data) as *mut core::ffi::c_void), (0 as i32), (336u64));
    parent = of_find_node_by_path(((b"/reserved-memory\0".as_ptr()) as *const u8));
    if (!(!(parent).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to find reserved-memory node\n\0".as_ptr()) as *const u8), ((b"_sde_kms_get_splash_data\0".as_ptr()) as *const u8), (5330 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    node = of_find_node_by_name(parent, node_name);
    if (!(!(node).is_null())) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"failed to find node %s\n\0".as_ptr()) as *const u8), node_name);
            } else {
                (0 as i32);
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    node1 = of_find_node_by_name((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node), ((b"disp_rdump_region\0".as_ptr()) as *const u8));
    if (!(!(node1).is_null())) {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"failed to find disp ramdump memory reservation\n\0".as_ptr()) as *const u8));
        } else {
            (0 as i32);
        }
    }
    num_displays = dsi_display_get_num_of_displays(dev);
    num_regions = { let __a: i32 = of_property_count_u64_elems(((node) as *const device_node), ((b"reg\0".as_ptr()) as *const u8)); let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    (*(data)).num_splash_displays = ((num_displays) as u32);
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"splash mem num_regions:%d\n\0".as_ptr()) as *const u8), num_regions);
        } else {
            (0 as i32);
        }
    }
    if ((num_displays) > (num_regions)) {
        share_splash_mem = ((1 as i32)) != 0;
        { {
}
_printk(((b"\x016[drm:%s:%d] :%d displays share same splash buf\n\0".as_ptr()) as *const u8), ((b"_sde_kms_get_splash_data\0".as_ptr()) as *const u8), (5359 as i32), num_displays) };
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (num_displays))) { break '__kf_loop_1; }
            splash_display = (((((((&raw mut (*(data)).splash_display)) as *mut sde_splash_display)).wrapping_offset((i) as isize))) as *mut sde_splash_display);
            if (((!((i) != 0))) || ((!(share_splash_mem)))) {
                if (of_address_to_resource(node, i, (((&raw mut (r))) as *mut resource))) != 0 {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid data for:%s\n\0".as_ptr()) as *const u8), ((b"_sde_kms_get_splash_data\0".as_ptr()) as *const u8), (5366 as i32), node_name) };
                    return ((22 as i32)).wrapping_neg();
                }
                mem = (((((((&raw mut (*(data)).splash_mem)) as *mut sde_splash_mem)).wrapping_offset((i) as isize))) as *mut sde_splash_mem);
                if (((!(!(node1).is_null()))) || ((of_address_to_resource(node1, i, (((&raw mut (r1))) as *mut resource))) != 0)) {
                    {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"failed to find ramdump memory\n\0".as_ptr()) as *const u8));
                        } else {
                            (0 as i32);
                        }
                    }
                    (*(mem)).ramdump_base = (0 as u64);
                    (*(mem)).ramdump_size = (0 as u32);
                } else {
                    (*(mem)).ramdump_base = (r1).start;
                    (*(mem)).ramdump_size = (((((((r1).end).wrapping_sub((r1).start))).wrapping_add((((1 as i32)) as u64)))) as u32);
                }
                (*(mem)).splash_buf_base = (r).start;
                (*(mem)).splash_buf_size = (((((((r).end).wrapping_sub((r).start))).wrapping_add((((1 as i32)) as u64)))) as u32);
                (*(mem)).ref_cnt = (0 as u32);
                (*(splash_display)).splash = mem;
                { let __lp = ((&raw mut (*(data)).num_splash_regions)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            } else {
                ((*((((&raw mut (*(data)).splash_display)) as *mut sde_splash_display)).wrapping_offset((i) as isize))).splash = (((((((&raw mut (*(data)).splash_mem)) as *mut sde_splash_mem)).wrapping_offset(((0 as i32)) as isize))) as *mut sde_splash_mem);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"splash mem for disp:%d add:%lx size:%x\n\0".as_ptr()) as *const u8), ((i).wrapping_add((1 as i32))), (*((*(splash_display)).splash)).splash_buf_base, (*((*(splash_display)).splash)).splash_buf_size);
                } else {
                    (0 as i32);
                }
            }
        }
    }
    (*(data)).r#type = (0 as u32);
    ret = _sde_kms_get_demura_plane_data(data);
    return ret;
}

// source line 5399
unsafe extern "C" fn _sde_kms_hw_init_ioremap(mut sde_kms: *mut sde_kms, mut platformdev: *mut platform_device) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut mdp_addr: u64 = 0 as u64;
    '__lbl_error: {
        rc = ((22 as i32)).wrapping_neg();
        (*(sde_kms)).mmio = msm_ioremap(platformdev, ((b"mdp_phys\0".as_ptr()) as *const u8), ((b"mdp_phys\0".as_ptr()) as *const u8));
        if __kforge_is_err((((*(sde_kms)).mmio) as *const core::ffi::c_void)) {
            rc = ((__kforge_ptr_err((((*(sde_kms)).mmio) as *const core::ffi::c_void))) as i32);
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]mdp register memory map failed: %d\n\0".as_ptr()) as *const u8), ((b"_sde_kms_hw_init_ioremap\0".as_ptr()) as *const u8), (5407 as i32), rc) };
            (*(sde_kms)).mmio = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            break '__lbl_error;
        }
        { {
}
_printk(((b"\x016[drm] mapped mdp address space @%pK\n\0".as_ptr()) as *const u8), (*(sde_kms)).mmio) };
        (*(sde_kms)).mmio_len = msm_iomap_size(platformdev, ((b"mdp_phys\0".as_ptr()) as *const u8));
        rc = sde_dbg_reg_register_base(((b"sde\0".as_ptr()) as *const u8), (*(sde_kms)).mmio, (*(sde_kms)).mmio_len, msm_get_phys_addr(platformdev, ((b"mdp_phys\0".as_ptr()) as *const u8)), (1 as u64));
        if (rc) != 0 {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]dbg base register kms failed: %d\n\0".as_ptr()) as *const u8), ((b"_sde_kms_hw_init_ioremap\0".as_ptr()) as *const u8), (5419 as i32), rc) };
        }
        (*((((&raw mut (*(sde_kms)).vbif)) as *mut *mut core::ffi::c_void)).wrapping_offset(((0 as i32)) as isize)) = msm_ioremap(platformdev, ((b"vbif_phys\0".as_ptr()) as *const u8), ((b"vbif_phys\0".as_ptr()) as *const u8));
        if __kforge_is_err((((*((((&raw mut (*(sde_kms)).vbif)) as *mut *mut core::ffi::c_void)).wrapping_offset(((0 as i32)) as isize))) as *const core::ffi::c_void)) {
            rc = ((__kforge_ptr_err((((*((((&raw mut (*(sde_kms)).vbif)) as *mut *mut core::ffi::c_void)).wrapping_offset(((0 as i32)) as isize))) as *const core::ffi::c_void))) as i32);
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]vbif register memory map failed: %d\n\0".as_ptr()) as *const u8), ((b"_sde_kms_hw_init_ioremap\0".as_ptr()) as *const u8), (5424 as i32), rc) };
            (*((((&raw mut (*(sde_kms)).vbif)) as *mut *mut core::ffi::c_void)).wrapping_offset(((0 as i32)) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            break '__lbl_error;
        }
        (*((((&raw mut (*(sde_kms)).vbif_len)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)) = msm_iomap_size(platformdev, ((b"vbif_phys\0".as_ptr()) as *const u8));
        rc = sde_dbg_reg_register_base(((b"vbif_rt\0".as_ptr()) as *const u8), (*((((&raw mut (*(sde_kms)).vbif)) as *mut *mut core::ffi::c_void)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (*(sde_kms)).vbif_len)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)), msm_get_phys_addr(platformdev, ((b"vbif_phys\0".as_ptr()) as *const u8)), (16 as u64));
        if (rc) != 0 {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]dbg base register vbif_rt failed: %d\n\0".as_ptr()) as *const u8), ((b"_sde_kms_hw_init_ioremap\0".as_ptr()) as *const u8), (5434 as i32), rc) };
        }
        (*((((&raw mut (*(sde_kms)).vbif)) as *mut *mut core::ffi::c_void)).wrapping_offset(((1 as i32)) as isize)) = msm_ioremap(platformdev, ((b"vbif_nrt_phys\0".as_ptr()) as *const u8), ((b"vbif_nrt_phys\0".as_ptr()) as *const u8));
        if __kforge_is_err((((*((((&raw mut (*(sde_kms)).vbif)) as *mut *mut core::ffi::c_void)).wrapping_offset(((1 as i32)) as isize))) as *const core::ffi::c_void)) {
            (*((((&raw mut (*(sde_kms)).vbif)) as *mut *mut core::ffi::c_void)).wrapping_offset(((1 as i32)) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"VBIF NRT is not defined\0".as_ptr()) as *const u8));
                } else {
                    (0 as i32);
                }
            }
        } else {
            (*((((&raw mut (*(sde_kms)).vbif_len)) as *mut u64)).wrapping_offset(((1 as i32)) as isize)) = msm_iomap_size(platformdev, ((b"vbif_nrt_phys\0".as_ptr()) as *const u8));
        }
        (*(sde_kms)).reg_dma = msm_ioremap(platformdev, ((b"regdma_phys\0".as_ptr()) as *const u8), ((b"regdma_phys\0".as_ptr()) as *const u8));
        if __kforge_is_err((((*(sde_kms)).reg_dma) as *const core::ffi::c_void)) {
            (*(sde_kms)).reg_dma = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"REG_DMA is not defined\0".as_ptr()) as *const u8));
                } else {
                    (0 as i32);
                }
            }
        } else {
            mdp_addr = msm_get_phys_addr(platformdev, ((b"mdp_phys\0".as_ptr()) as *const u8));
            (*(sde_kms)).reg_dma_len = msm_iomap_size(platformdev, ((b"regdma_phys\0".as_ptr()) as *const u8));
            (*(sde_kms)).reg_dma_off = ((msm_get_phys_addr(platformdev, ((b"regdma_phys\0".as_ptr()) as *const u8))).wrapping_sub(mdp_addr));
            rc = sde_dbg_reg_register_base(((b"reg_dma\0".as_ptr()) as *const u8), (*(sde_kms)).reg_dma, (*(sde_kms)).reg_dma_len, msm_get_phys_addr(platformdev, ((b"regdma_phys\0".as_ptr()) as *const u8)), (8 as u64));
            if (rc) != 0 {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]dbg base register reg_dma failed: %d\n\0".as_ptr()) as *const u8), ((b"_sde_kms_hw_init_ioremap\0".as_ptr()) as *const u8), (5457 as i32), rc) };
            }
        }
        (*(sde_kms)).sid = msm_ioremap(platformdev, ((b"sid_phys\0".as_ptr()) as *const u8), ((b"sid_phys\0".as_ptr()) as *const u8));
        if __kforge_is_err((((*(sde_kms)).sid) as *const core::ffi::c_void)) {
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"sid register is not defined: %d\n\0".as_ptr()) as *const u8), rc);
                } else {
                    (0 as i32);
                }
            }
            (*(sde_kms)).sid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        } else {
            (*(sde_kms)).sid_len = msm_iomap_size(platformdev, ((b"sid_phys\0".as_ptr()) as *const u8));
            rc = sde_dbg_reg_register_base(((b"sid\0".as_ptr()) as *const u8), (*(sde_kms)).sid, (*(sde_kms)).sid_len, msm_get_phys_addr(platformdev, ((b"sid_phys\0".as_ptr()) as *const u8)), (4 as u64));
            if (rc) != 0 {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]dbg base register sid failed: %d\n\0".as_ptr()) as *const u8), ((b"_sde_kms_hw_init_ioremap\0".as_ptr()) as *const u8), (5471 as i32), rc) };
            }
        }
        (*(sde_kms)).sw_fuse = msm_ioremap(platformdev, ((b"swfuse_phys\0".as_ptr()) as *const u8), ((b"swfuse_phys\0".as_ptr()) as *const u8));
        if __kforge_is_err((((*(sde_kms)).sw_fuse) as *const core::ffi::c_void)) {
            (*(sde_kms)).sw_fuse = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"sw_fuse is not defined\0".as_ptr()) as *const u8));
                } else {
                    (0 as i32);
                }
            }
        } else {
            (*(sde_kms)).sw_fuse_len = msm_iomap_size(platformdev, ((b"swfuse_phys\0".as_ptr()) as *const u8));
            rc = sde_dbg_reg_register_base(((b"sw_fuse\0".as_ptr()) as *const u8), (*(sde_kms)).sw_fuse, (*(sde_kms)).sw_fuse_len, msm_get_phys_addr(platformdev, ((b"swfuse_phys\0".as_ptr()) as *const u8)), (64 as u64));
            if (rc) != 0 {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]dbg base register sw_fuse failed: %d\n\0".as_ptr()) as *const u8), ((b"_sde_kms_hw_init_ioremap\0".as_ptr()) as *const u8), (5487 as i32), rc) };
            }
        }
    } // label: error
    return rc;
    0 as i32
}

// source line 5493
unsafe extern "C" fn _sde_kms_hw_init_power_helper(mut dev: *mut drm_device, mut sde_kms: *mut sde_kms) -> i32 {
    let mut rc: i32 = (0 as i32);
    if !(of_find_property((((*((*(dev)).dev)).of_node) as *const device_node), ((b"#power-domain-cells\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))).is_null() {
        ((*(sde_kms)).genpd).name = (((*(dev)).unique) as *const u8);
        ((*(sde_kms)).genpd).power_off = Some(sde_kms_pd_disable);
        ((*(sde_kms)).genpd).power_on = Some(sde_kms_pd_enable);
        rc = pm_genpd_init((((&raw mut (*(sde_kms)).genpd)) as *mut generic_pm_domain), (core::ptr::null_mut::<core::ffi::c_void>() as *mut dev_power_governor), ((1 as i32)) != 0);
        if ((rc) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to init genpd provider %s: %d\n\0".as_ptr()) as *const u8), ((b"_sde_kms_hw_init_power_helper\0".as_ptr()) as *const u8), (5506 as i32), ((*(sde_kms)).genpd).name, rc) };
            return rc;
        }
        rc = of_genpd_add_provider_simple((*((*(dev)).dev)).of_node, (((&raw mut (*(sde_kms)).genpd)) as *mut generic_pm_domain));
        if ((rc) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to add genpd provider %s: %d\n\0".as_ptr()) as *const u8), ((b"_sde_kms_hw_init_power_helper\0".as_ptr()) as *const u8), (5514 as i32), ((*(sde_kms)).genpd).name, rc) };
            pm_genpd_remove((((&raw mut (*(sde_kms)).genpd)) as *mut generic_pm_domain));
            return rc;
        }
        (*(sde_kms)).genpd_init = ((1 as i32)) != 0;
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"added genpd provider %s\n\0".as_ptr()) as *const u8), ((*(sde_kms)).genpd).name);
            } else {
                (0 as i32);
            }
        }
    }
    return rc;
}

// source line 5526
unsafe extern "C" fn _sde_kms_hw_init_blocks(mut sde_kms: *mut sde_kms, mut dev: *mut drm_device, mut r#priv: *mut msm_drm_private) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut display: *mut sde_splash_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_splash_display);
    let mut ret: i32 = 0 as i32;
    let mut display_count: i32 = 0 as i32;
    let mut vbif_idx: u32 = 0 as u32;
    '__lbl_power_error: {
        '__lbl_perf_err: {
            '__lbl_hw_intr_init_err: {
                '__lbl_drm_obj_init_err: {
                    '__lbl_genpd_err: {
                        rc = ((22 as i32)).wrapping_neg();
                        (*(sde_kms)).catalog = sde_hw_catalog_init(dev);
                        if IS_ERR_OR_NULL((((*(sde_kms)).catalog) as *const core::ffi::c_void)) {
                            rc = ((__kforge_ptr_err((((*(sde_kms)).catalog) as *const core::ffi::c_void))) as i32);
                            if (!(!((*(sde_kms)).catalog).is_null())) {
                                rc = ((22 as i32)).wrapping_neg();
                            }
                            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]catalog init failed: %d\n\0".as_ptr()) as *const u8), ((b"_sde_kms_hw_init_blocks\0".as_ptr()) as *const u8), (5537 as i32), rc) };
                            (*(sde_kms)).catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_mdss_cfg);
                            break '__lbl_power_error;
                        }
                        (*(sde_kms)).core_rev = (*((*(sde_kms)).catalog)).hw_rev;
                        { {
}
_printk(((b"\x016[drm:%s:%d] sde hardware revision:0x%x\n\0".as_ptr()) as *const u8), ((b"_sde_kms_hw_init_blocks\0".as_ptr()) as *const u8), (5543 as i32), (*(sde_kms)).core_rev) };
                        rc = _sde_kms_hw_init_power_helper(dev, sde_kms);
                        if (rc) != 0 {
                            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]_sde_kms_hw_init_power_helper failed: %d\n\0".as_ptr()) as *const u8), ((b"_sde_kms_hw_init_blocks\0".as_ptr()) as *const u8), (5548 as i32), rc) };
                            break '__lbl_genpd_err;
                        }
                        rc = _sde_kms_mmu_init(sde_kms);
                        if (rc) != 0 {
                            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]sde_kms_mmu_init failed: %d\n\0".as_ptr()) as *const u8), ((b"_sde_kms_hw_init_blocks\0".as_ptr()) as *const u8), (5554 as i32), rc) };
                            break '__lbl_power_error;
                        }
                        ((*((*(sde_kms)).catalog)).dma_cfg).base_off = (((*(sde_kms)).reg_dma_off) as u32);
                        rc = sde_reg_dma_init((*(sde_kms)).reg_dma, (*(sde_kms)).catalog, (*(sde_kms)).dev);
                        if (rc) != 0 {
                            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed: reg dma init failed\n\0".as_ptr()) as *const u8), ((b"_sde_kms_hw_init_blocks\0".as_ptr()) as *const u8), (5563 as i32)) };
                            break '__lbl_power_error;
                        }
                        sde_dbg_init_dbg_buses((*(sde_kms)).core_rev);
                        rc = sde_rm_init((((&raw mut (*(sde_kms)).rm)) as *mut sde_rm));
                        if (rc) != 0 {
                            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]rm init failed: %d\n\0".as_ptr()) as *const u8), ((b"_sde_kms_hw_init_blocks\0".as_ptr()) as *const u8), (5571 as i32), rc) };
                            break '__lbl_power_error;
                        }
                        (*(sde_kms)).rm_init = ((1 as i32)) != 0;
                        (*(sde_kms)).hw_intr = sde_hw_intr_init((*(sde_kms)).mmio, (*(sde_kms)).catalog);
                        if IS_ERR_OR_NULL((((*(sde_kms)).hw_intr) as *const core::ffi::c_void)) {
                            rc = ((__kforge_ptr_err((((*(sde_kms)).hw_intr) as *const core::ffi::c_void))) as i32);
                            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]hw_intr init failed: %d\n\0".as_ptr()) as *const u8), ((b"_sde_kms_hw_init_blocks\0".as_ptr()) as *const u8), (5580 as i32), rc) };
                            (*(sde_kms)).hw_intr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_intr);
                            break '__lbl_hw_intr_init_err;
                        }
                        if (((*(sde_kms)).splash_data).num_splash_regions) != 0 {
                            display_count = ((((*(sde_kms)).splash_data).num_splash_displays) as i32);
                            ret = sde_rm_cont_splash_res_init(r#priv, (((&raw mut (*(sde_kms)).rm)) as *mut sde_rm), (((&raw mut (*(sde_kms)).splash_data)) as *mut sde_splash_data), (*(sde_kms)).catalog);
                            {
                                i = (0 as i32);
                                let mut __kf_first_1: bool = true;
                                '__kf_loop_1: loop {
                                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                    if !(((i) < (display_count))) { break '__kf_loop_1; }
                                    display = (((((((&raw mut ((*(sde_kms)).splash_data).splash_display)) as *mut sde_splash_display)).wrapping_offset((i) as isize))) as *mut sde_splash_display);
                                    if (((!((*(display)).cont_splash_enabled))) || ((ret) != 0)) {
                                        _sde_kms_free_splash_display_data(sde_kms, display);
                                    }
                                }
                            }
                        }
                        (*(sde_kms)).hw_mdp = sde_rm_get_mdp((((&raw mut (*(sde_kms)).rm)) as *mut sde_rm));
                        if IS_ERR_OR_NULL((((*(sde_kms)).hw_mdp) as *const core::ffi::c_void)) {
                            rc = ((__kforge_ptr_err((((*(sde_kms)).hw_mdp) as *const core::ffi::c_void))) as i32);
                            if (!(!((*(sde_kms)).hw_mdp).is_null())) {
                                rc = ((22 as i32)).wrapping_neg();
                            }
                            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to get hw_mdp: %d\n\0".as_ptr()) as *const u8), ((b"_sde_kms_hw_init_blocks\0".as_ptr()) as *const u8), (5615 as i32), rc) };
                            (*(sde_kms)).hw_mdp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_mdp);
                            break '__lbl_power_error;
                        }
                        {
                            i = (0 as i32);
                            let mut __kf_first_2: bool = true;
                            '__kf_loop_2: loop {
                                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                if !(((((i) as u32)) < ((*((*(sde_kms)).catalog)).vbif_count))) { break '__kf_loop_2; }
                                vbif_idx = ((*((((&raw mut (*((*(sde_kms)).catalog)).vbif)) as *mut sde_vbif_cfg)).wrapping_offset((i) as isize))).id;
                                (*((((&raw mut (*(sde_kms)).hw_vbif)) as *mut *mut sde_hw_vbif)).wrapping_offset((i) as isize)) = sde_hw_vbif_init(vbif_idx, (*((((&raw mut (*(sde_kms)).vbif)) as *mut *mut core::ffi::c_void)).wrapping_offset((vbif_idx) as isize)), (((*(sde_kms)).catalog) as *const sde_mdss_cfg));
                                if IS_ERR_OR_NULL((((*((((&raw mut (*(sde_kms)).hw_vbif)) as *mut *mut sde_hw_vbif)).wrapping_offset((vbif_idx) as isize))) as *const core::ffi::c_void)) {
                                    rc = ((__kforge_ptr_err((((*((((&raw mut (*(sde_kms)).hw_vbif)) as *mut *mut sde_hw_vbif)).wrapping_offset((vbif_idx) as isize))) as *const core::ffi::c_void))) as i32);
                                    if (!(!((*((((&raw mut (*(sde_kms)).hw_vbif)) as *mut *mut sde_hw_vbif)).wrapping_offset((vbif_idx) as isize))).is_null())) {
                                        rc = ((22 as i32)).wrapping_neg();
                                    }
                                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to init vbif %d: %d\n\0".as_ptr()) as *const u8), ((b"_sde_kms_hw_init_blocks\0".as_ptr()) as *const u8), (5629 as i32), vbif_idx, rc) };
                                    (*((((&raw mut (*(sde_kms)).hw_vbif)) as *mut *mut sde_hw_vbif)).wrapping_offset((vbif_idx) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_vbif);
                                    break '__lbl_power_error;
                                }
                            }
                        }
                        if (((*((*(sde_kms)).catalog)).uidle_cfg).base) != 0 {
                            (*(sde_kms)).hw_uidle = sde_hw_uidle_init((((1 as i32)) as u32), (*(sde_kms)).mmio, (*(sde_kms)).mmio_len, (*(sde_kms)).catalog);
                            if IS_ERR_OR_NULL((((*(sde_kms)).hw_uidle) as *const core::ffi::c_void)) {
                                rc = ((__kforge_ptr_err((((*(sde_kms)).hw_uidle) as *const core::ffi::c_void))) as i32);
                                if (!(!((*(sde_kms)).hw_uidle).is_null())) {
                                    rc = ((22 as i32)).wrapping_neg();
                                }
                                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to init uidle rc:%d\n\0".as_ptr()) as *const u8), ((b"_sde_kms_hw_init_blocks\0".as_ptr()) as *const u8), (5643 as i32), rc) };
                                (*(sde_kms)).hw_uidle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_uidle);
                                rc = (0 as i32);
                            }
                        } else {
                            (*(sde_kms)).hw_uidle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_uidle);
                        }
                        if !((*(sde_kms)).sid).is_null() {
                            (*(sde_kms)).hw_sid = sde_hw_sid_init((*(sde_kms)).sid, (((*(sde_kms)).sid_len) as u32), (((*(sde_kms)).catalog) as *const sde_mdss_cfg));
                            if IS_ERR_OR_NULL((((*(sde_kms)).hw_sid) as *const core::ffi::c_void)) {
                                rc = ((__kforge_ptr_err((((*(sde_kms)).hw_sid) as *const core::ffi::c_void))) as i32);
                                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to init sid %d\n\0".as_ptr()) as *const u8), ((b"_sde_kms_hw_init_blocks\0".as_ptr()) as *const u8), (5656 as i32), rc) };
                                (*(sde_kms)).hw_sid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_sid);
                                break '__lbl_power_error;
                            }
                        }
                        rc = sde_core_perf_init((((&raw mut (*(sde_kms)).perf)) as *mut sde_core_perf), dev, (*(sde_kms)).catalog, (((&raw mut (*(r#priv)).phandle)) as *mut sde_power_handle), ((b"core_clk\0".as_ptr()) as *mut u8));
                        if (rc) != 0 {
                            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to init perf %d\n\0".as_ptr()) as *const u8), ((b"_sde_kms_hw_init_blocks\0".as_ptr()) as *const u8), (5665 as i32), rc) };
                            break '__lbl_perf_err;
                        }
                        if !((*(sde_kms)).sw_fuse).is_null() {
                            (*(sde_kms)).hw_sw_fuse = sde_hw_sw_fuse_init((*(sde_kms)).sw_fuse, (((*(sde_kms)).sw_fuse_len) as u32), (((*(sde_kms)).catalog) as *const sde_mdss_cfg));
                            if __kforge_is_err((((*(sde_kms)).hw_sw_fuse) as *const core::ffi::c_void)) {
                                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to init sw_fuse %ld\n\0".as_ptr()) as *const u8), ((b"_sde_kms_hw_init_blocks\0".as_ptr()) as *const u8), (5674 as i32), __kforge_ptr_err((((*(sde_kms)).hw_sw_fuse) as *const core::ffi::c_void))) };
                                (*(sde_kms)).hw_sw_fuse = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_sw_fuse);
                            }
                        } else {
                            (*(sde_kms)).hw_sw_fuse = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_sw_fuse);
                        }
                        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((23 as i32)) as u64), (((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((23 as i32)) as u64), (((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                            (*(dev)).vblank_disable_immediate = ((1 as i32)) != 0;
                        }
                        rc = _sde_kms_drm_obj_init(sde_kms);
                        if (rc) != 0 {
                            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]modeset init failed: %d\n\0".as_ptr()) as *const u8), ((b"_sde_kms_hw_init_blocks\0".as_ptr()) as *const u8), (5694 as i32), rc) };
                            break '__lbl_drm_obj_init_err;
                        }
                        if (!(((*(r#priv)).phandle).hw_fence_enable)) {
                            {
                                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"power vote failed, disabling hw-fencing\n\0".as_ptr()) as *const u8));
                                } else {
                                    (0 as i32);
                                }
                            }
                            (*((*(sde_kms)).catalog)).hw_fence_rev = (0 as u32);
                        }
                        return (0 as i32);
                    } // label: genpd_err
                } // label: drm_obj_init_err
                sde_core_perf_destroy((((&raw mut (*(sde_kms)).perf)) as *mut sde_core_perf));
            } // label: hw_intr_init_err
        } // label: perf_err
    } // label: power_error
    return rc;
    0 as i32
}

// source line 5714
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _sde_kms_get_tvm_inclusion_mem(mut catalog: *mut sde_mdss_cfg, mut mem_list: *mut list_head) -> i32 {
    let mut temp_head: list_head = core::mem::zeroed::<list_head>();
    let mut io_mem: *mut msm_io_mem_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_io_mem_entry);
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut res: *mut resource = (core::ptr::null_mut::<core::ffi::c_void>() as *mut resource);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_parse_fail: {
        i = (0 as i32);
        INIT_LIST_HEAD((((&raw mut (temp_head))) as *mut list_head));
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(catalog)).tvm_reg_count))) { break '__kf_loop_1; }
                res = (((((((&raw mut (*(catalog)).tvm_reg)) as *mut resource)).wrapping_offset((i) as isize))) as *mut resource);
                io_mem = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((32u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((32u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut msm_io_mem_entry);
                if (!(!(io_mem).is_null())) {
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_parse_fail;
                }
                (*(io_mem)).base = (*(res)).start;
                (*(io_mem)).size = resource_size(((res) as *const resource));
                list_add((((&raw mut (*(io_mem)).list)) as *mut list_head), (((&raw mut (temp_head))) as *mut list_head));
            }
        }
        list_splice((((((&raw mut (temp_head))) as *mut list_head)) as *const list_head), mem_list);
        return (0 as i32);
    } // label: parse_fail
    msm_dss_clean_io_mem((((&raw mut (temp_head))) as *mut list_head));
    return rc;
    0 as i32
}

// source line 5747
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_kms_get_io_resources(mut sde_kms: *mut sde_kms, mut io_res: *mut msm_io_res) -> i32 {
    let mut pdev: *mut platform_device = { {
}
((((((((*((*(sde_kms)).dev)).dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
    let mut rc: i32 = (0 as i32);
    rc = msm_dss_get_io_mem(pdev, (((&raw mut (*(io_res)).mem)) as *mut list_head));
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to get io mem for KMS, rc = %d\n\0".as_ptr()) as *const u8), ((b"sde_kms_get_io_resources\0".as_ptr()) as *const u8), (5754 as i32), rc) };
        return rc;
    }
    rc = msm_dss_get_pmic_io_mem(pdev, (((&raw mut (*(io_res)).mem)) as *mut list_head));
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to get io mem for pmic, rc:%d\n\0".as_ptr()) as *const u8), ((b"sde_kms_get_io_resources\0".as_ptr()) as *const u8), (5760 as i32), rc) };
        return rc;
    }
    rc = msm_dss_get_io_irq(pdev, (((&raw mut (*(io_res)).irq)) as *mut list_head), (0 as u32));
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to get io irq for KMS\0".as_ptr()) as *const u8), ((b"sde_kms_get_io_resources\0".as_ptr()) as *const u8), (5766 as i32)) };
        return rc;
    }
    rc = _sde_kms_get_tvm_inclusion_mem((*(sde_kms)).catalog, (((&raw mut (*(io_res)).mem)) as *mut list_head));
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to get tvm inclusion mem ranges\0".as_ptr()) as *const u8), ((b"sde_kms_get_io_resources\0".as_ptr()) as *const u8), (5772 as i32)) };
        return rc;
    }
    return rc;
}

// source line 5780
unsafe extern "C" fn sde_kms_hw_init(mut kms: *mut msm_kms) -> i32 {
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut dev: *mut drm_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_device);
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut platformdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut perf_cfg: sde_cesta_perf_cfg = core::mem::zeroed::<sde_cesta_perf_cfg>();
    let mut irq_num: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_end: {
        '__lbl_error: {
            perf_cfg = { let mut __init: sde_cesta_perf_cfg = core::mem::zeroed();
__init.min_bw_kbps = (0 as u64);
__init };
            rc = ((22 as i32)).wrapping_neg();
            if (!(!(kms).is_null())) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid kms\n\0".as_ptr()) as *const u8), ((b"sde_kms_hw_init\0".as_ptr()) as *const u8), (5790 as i32)) };
                break '__lbl_end;
            }
            sde_kms = { {
}
(((((((kms) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_kms) };
            dev = (*(sde_kms)).dev;
            if (((!(!(dev).is_null()))) || ((!(!((*(dev)).dev).is_null())))) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid device\n\0".as_ptr()) as *const u8), ((b"sde_kms_hw_init\0".as_ptr()) as *const u8), (5797 as i32)) };
                break '__lbl_end;
            }
            platformdev = { {
}
((((((((*(dev)).dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
            r#priv = (((*(dev)).dev_private) as *mut msm_drm_private);
            if (!(!(r#priv).is_null())) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid private data\n\0".as_ptr()) as *const u8), ((b"sde_kms_hw_init\0".as_ptr()) as *const u8), (5804 as i32)) };
                break '__lbl_end;
            }
            rc = _sde_kms_hw_init_ioremap(sde_kms, platformdev);
            if (rc) != 0 {
                break '__lbl_error;
            }
            rc = _sde_kms_get_splash_data(dev, (((&raw mut (*(sde_kms)).splash_data)) as *mut sde_splash_data));
            if (rc) != 0 {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"sde splash data fetch failed: %d\n\0".as_ptr()) as *const u8), rc);
                } else {
                    (0 as i32);
                }
            }
            rc = _sde_kms_hw_init_blocks(sde_kms, dev, r#priv);
            if (rc) != 0 {
                break '__lbl_error;
            }
            ((*(dev)).mode_config).min_width = (*((*(sde_kms)).catalog)).min_display_width;
            ((*(dev)).mode_config).min_height = (*((*(sde_kms)).catalog)).min_display_height;
            ((*(dev)).mode_config).max_width = (*((*(sde_kms)).catalog)).max_display_width;
            ((*(dev)).mode_config).max_height = (*((*(sde_kms)).catalog)).max_display_height;
            {
                __mutex_init((((&raw mut (*(sde_kms)).secure_transition_lock)) as *mut mutex), ((b"&sde_kms->secure_transition_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
            }
            atomic_set((((&raw mut (*(sde_kms)).detach_sec_cb)) as *mut atomic_t), (0 as i32));
            atomic_set((((&raw mut (*(sde_kms)).detach_all_cb)) as *mut atomic_t), (0 as i32));
            atomic_set((((&raw mut (*(sde_kms)).irq_vote_count)) as *mut atomic_t), (0 as i32));
            ((*(sde_kms)).affinity_notify).notify = Some(sde_kms_irq_affinity_notify);
            ((*(sde_kms)).affinity_notify).release = Some(sde_kms_irq_affinity_release);
            irq_num = platform_get_irq({ {
}
((((((((*((*(sde_kms)).dev)).dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) }, (0 as u32));
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"Registering for notification of irq_num: %d\n\0".as_ptr()) as *const u8), irq_num);
                } else {
                    (0 as i32);
                }
            }
            irq_set_affinity_notifier(((irq_num) as u32), (((&raw mut (*(sde_kms)).affinity_notify)) as *mut irq_affinity_notify));
            (perf_cfg).min_bw_kbps = ((((*((*(sde_kms)).catalog)).perf).max_bw_low) as u64);
            (perf_cfg).max_bw_kbps = ((((*((*(sde_kms)).catalog)).perf).max_bw_high) as u64);
            (perf_cfg).max_core_clk_rate = ((*(sde_kms)).perf).max_core_clk_rate;
            (perf_cfg).num_ddr_channels = ((*((*(sde_kms)).catalog)).perf).num_ddr_channels;
            (perf_cfg).dram_efficiency = ((*((*(sde_kms)).catalog)).perf).dram_efficiency;
            sde_cesta_update_perf_config((((*((*(dev)).primary)).index) as u32), (((&raw mut (perf_cfg))) as *mut sde_cesta_perf_cfg));
            if sde_in_trusted_vm(((sde_kms) as *const sde_kms)) {
                rc = sde_vm_trusted_init(sde_kms);
                sde_dbg_set_hw_ownership_status(((0 as i32)) != 0);
            } else {
                rc = sde_vm_primary_init(sde_kms);
                sde_dbg_set_hw_ownership_status(((1 as i32)) != 0);
            }
            if (rc) != 0 {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to initialize VM ops, rc: %d\n\0".as_ptr()) as *const u8), ((b"sde_kms_hw_init\0".as_ptr()) as *const u8), (5861 as i32), rc) };
                break '__lbl_error;
            }
            return (0 as i32);
        } // label: error
        _sde_kms_hw_destroy(sde_kms, platformdev);
    } // label: end
    return rc;
    0 as i32
}

// source line 5872
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_kms_init(mut dev: *mut drm_device) -> *mut msm_kms {
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    if (((!(!(dev).is_null()))) || ((!(!((*(dev)).dev_private).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]drm device node invalid\n\0".as_ptr()) as *const u8), ((b"sde_kms_init\0".as_ptr()) as *const u8), (5878 as i32)) };
        return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut msm_kms);
    }
    r#priv = (((*(dev)).dev_private) as *mut msm_drm_private);
    sde_kms = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((5976u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((5976u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut sde_kms);
    if (!(!(sde_kms).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to allocate sde kms\n\0".as_ptr()) as *const u8), ((b"sde_kms_init\0".as_ptr()) as *const u8), (5886 as i32)) };
        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut msm_kms);
    }
    msm_kms_init((((&raw mut (*(sde_kms)).base)) as *mut msm_kms), (((&raw const (kms_funcs))) as *const msm_kms_funcs));
    (*(sde_kms)).dev = dev;
    return (((&raw mut (*(sde_kms)).base)) as *mut msm_kms);
}

// source line 5896
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_kms_vm_trusted_resource_deinit(mut sde_kms: *mut sde_kms) {
    let mut display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut handoff_display: *mut sde_splash_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_splash_display);
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(sde_kms)).dsi_display_count))) { break '__kf_loop_1; }
            handoff_display = (((((((&raw mut ((*(sde_kms)).splash_data).splash_display)) as *mut sde_splash_display)).wrapping_offset((i) as isize))) as *mut sde_splash_display);
            display = (((*((*(sde_kms)).dsi_displays).wrapping_offset((i) as isize))) as *mut dsi_display);
            if (*(handoff_display)).cont_splash_enabled {
                _sde_kms_free_splash_display_data(sde_kms, handoff_display);
            }
            dsi_display_set_active_state(display, ((0 as i32)) != 0);
        }
    }
    memset((((((&raw mut (*(sde_kms)).splash_data)) as *mut sde_splash_data)) as *mut core::ffi::c_void), (0 as i32), (336u64));
}

// source line 5915
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_kms_vm_trusted_resource_init(mut sde_kms: *mut sde_kms, mut state: *mut drm_atomic_commit) -> i32 {
    let mut dev: *mut drm_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_device);
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut handoff_display: *mut sde_splash_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_splash_display);
    let mut display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    '__lbl_error: {
        if (((((!(!(sde_kms).is_null()))) || ((!(!((*(sde_kms)).dev).is_null()))))) || ((!(!((*((*(sde_kms)).dev)).dev_private).is_null())))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid params\n\0".as_ptr()) as *const u8), ((b"sde_kms_vm_trusted_resource_init\0".as_ptr()) as *const u8), (5925 as i32)) };
            return ((22 as i32)).wrapping_neg();
        }
        dev = (*(sde_kms)).dev;
        r#priv = (((*(dev)).dev_private) as *mut msm_drm_private);
        ((*(sde_kms)).splash_data).r#type = (((1 as i32)) as u32);
        ((*(sde_kms)).splash_data).num_splash_displays = (((*(sde_kms)).dsi_display_count) as u32);
        ret = sde_rm_cont_splash_res_init(r#priv, (((&raw mut (*(sde_kms)).rm)) as *mut sde_rm), (((&raw mut (*(sde_kms)).splash_data)) as *mut sde_splash_data), (*(sde_kms)).catalog);
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid cont splash init, ret:%d\n\0".as_ptr()) as *const u8), ((b"sde_kms_vm_trusted_resource_init\0".as_ptr()) as *const u8), (5937 as i32), ret) };
            return ((22 as i32)).wrapping_neg();
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(sde_kms)).dsi_display_count))) { break '__kf_loop_1; }
                handoff_display = (((((((&raw mut ((*(sde_kms)).splash_data).splash_display)) as *mut sde_splash_display)).wrapping_offset((i) as isize))) as *mut sde_splash_display);
                display = (((*((*(sde_kms)).dsi_displays).wrapping_offset((i) as isize))) as *mut dsi_display);
                if (((!((*(handoff_display)).cont_splash_enabled))) || ((ret) != 0)) {
                    _sde_kms_free_splash_display_data(sde_kms, handoff_display);
                } else {
                    dsi_display_set_active_state(display, ((1 as i32)) != 0);
                }
            }
        }
        if ((((*(sde_kms)).splash_data).num_splash_displays) != ((((1 as i32)) as u32))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]no. of displays not supported:%d\n\0".as_ptr()) as *const u8), ((b"sde_kms_vm_trusted_resource_init\0".as_ptr()) as *const u8), (5953 as i32), ((*(sde_kms)).splash_data).num_splash_displays) };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        ret = sde_kms_cont_splash_config((((&raw mut (*(sde_kms)).base)) as *mut msm_kms), state);
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]error in setting handoff configs\n\0".as_ptr()) as *const u8), ((b"sde_kms_vm_trusted_resource_init\0".as_ptr()) as *const u8), (5960 as i32)) };
            break '__lbl_error;
        }
        ret = pm_runtime_resume_and_get((*((*(sde_kms)).dev)).dev);
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to enable power resource %d\n\0".as_ptr()) as *const u8), ((b"sde_kms_vm_trusted_resource_init\0".as_ptr()) as *const u8), (5970 as i32), ret) };
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_kms_vm_trusted_resource_init\0".as_ptr()) as *const u8), (5971 as i32), ((-1i128) as i32), ret, (60333 as i32), (3235823343 as u32));
            break '__lbl_error;
        }
        return (0 as i32);
    } // label: error
    return ret;
    0 as i32
}

// source line 5981
unsafe extern "C" fn _sde_kms_register_events(mut kms: *mut msm_kms, mut obj: *mut drm_mode_object, mut event: u32, mut en: bool) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut crtc: *mut drm_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    let mut conn: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    if (((!(!(kms).is_null()))) || ((!(!(obj).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid argument kms %pK obj %pK\n\0".as_ptr()) as *const u8), ((b"_sde_kms_register_events\0".as_ptr()) as *const u8), (5990 as i32), kms, obj) };
        return ((22 as i32)).wrapping_neg();
    }
    sde_kms = { {
}
(((((((kms) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_kms) };
    sde_vm_lock(sde_kms);
    if (!(sde_vm_owns_hw(sde_kms))) {
        sde_vm_unlock(sde_kms);
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"HW is owned by other VM\n\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        return ((13 as i32)).wrapping_neg();
    }
    match (((*(obj)).r#type) as i128) {
        3435973836 => '__kf_sw_1: {
            crtc = { {
}
(((((((obj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((88 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_crtc) };
            ret = sde_crtc_register_custom_event(sde_kms, crtc, event, en);
            break '__kf_sw_1;
        },
        3233857728 => '__kf_sw_1: {
            conn = { {
}
(((((((obj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_connector) };
            ret = sde_connector_register_custom_event(sde_kms, conn, event, en);
            break '__kf_sw_1;
        },
        _ => {}
    }
    sde_vm_unlock(sde_kms);
    return ret;
}

// source line 6020
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_kms_handle_recovery(mut encoder: *mut drm_encoder) -> i32 {
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_kms_handle_recovery\0".as_ptr()) as *const u8), (6022 as i32), ((-1i128) as i32), (if !(encoder).is_null() { ((*(encoder)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (3 as i32), (3235823343 as u32));
    return sde_encoder_wait_for_event(encoder, (((3 as i32)) as u32));
}

// source line 6026
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_kms_add_data_to_minidump_va(mut sde_kms: *mut sde_kms) {
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut cstate: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    let mut sde_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut conn_state: *mut sde_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector_state);
    let mut i: u32 = 0 as u32;
    r#priv = (((*((*(sde_kms)).dev)).dev_private) as *mut msm_drm_private);
    sde_mini_dump_add_va_region(((b"sde_kms\0".as_ptr()) as *const u8), (((5976u64)) as u32), ((sde_kms) as *mut core::ffi::c_void));
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(r#priv)).num_crtcs))) { break '__kf_loop_1; }
            sde_crtc = { {
}
((((((((*((((&raw mut (*(r#priv)).crtcs)) as *mut *mut drm_crtc)).wrapping_offset((i) as isize))) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
            cstate = { {
}
((((((((*((*((((&raw mut (*(r#priv)).crtcs)) as *mut *mut drm_crtc)).wrapping_offset((i) as isize)))).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
            sde_mini_dump_add_va_region(((b"sde_crtc\0".as_ptr()) as *const u8), (((7400u64)) as u32), ((sde_crtc) as *mut core::ffi::c_void));
            sde_mini_dump_add_va_region(((b"crtc_state\0".as_ptr()) as *const u8), (((6824u64)) as u32), ((cstate) as *mut core::ffi::c_void));
        }
    }
    {
        i = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(r#priv)).num_planes))) { break '__kf_loop_2; }
            sde_plane_add_data_to_minidump_va((*((((&raw mut (*(r#priv)).planes)) as *mut *mut drm_plane)).wrapping_offset((i) as isize)));
        }
    }
    {
        i = (0 as u32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(r#priv)).num_encoders))) { break '__kf_loop_3; }
            sde_encoder_add_data_to_minidump_va((*((((&raw mut (*(r#priv)).encoders)) as *mut *mut drm_encoder)).wrapping_offset((i) as isize)));
        }
    }
    {
        i = (0 as u32);
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(r#priv)).num_connectors))) { break '__kf_loop_4; }
            sde_conn = { {
}
((((((((*((((&raw mut (*(r#priv)).connectors)) as *mut *mut drm_connector)).wrapping_offset((i) as isize))) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
            conn_state = { {
}
((((((((*((*((((&raw mut (*(r#priv)).connectors)) as *mut *mut drm_connector)).wrapping_offset((i) as isize)))).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) };
            sde_mini_dump_add_va_region(((b"sde_conn\0".as_ptr()) as *const u8), (((4664u64)) as u32), ((sde_conn) as *mut core::ffi::c_void));
            sde_mini_dump_add_va_region(((b"conn_state\0".as_ptr()) as *const u8), (((4000u64)) as u32), ((conn_state) as *mut core::ffi::c_void));
        }
    }
}

