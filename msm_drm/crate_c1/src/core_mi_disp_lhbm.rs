// ===========================================================================
// LAYER 1: Module Core Logic — mi_disp_lhbm
// Source: qcom/opensource/display-drivers/msm/mi_disp/mi_disp_lhbm.c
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
    pub static mut g_lhbm_fod: [*mut disp_lhbm_fod; 2] = [(core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_lhbm_fod); 2];
}
use __globals::g_lhbm_fod;

// source line 33
#[unsafe(no_mangle)]
pub unsafe extern "C" fn is_local_hbm(mut disp_id: i32) -> bool {
    let mut display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    if (is_support_disp_id(((disp_id) as u32))) != 0 {
        if ((disp_id) == ((0 as i32))) {
            display = mi_get_primary_dsi_display();
        } else {
            display = mi_get_secondary_dsi_display();
        }
        if ((!(display).is_null()) && (!((*(display)).panel).is_null())) {
            return ((*((*(display)).panel)).mi_cfg).local_hbm_enabled;
        } else {
            return ((0 as i32)) != 0;
        }
    } else {
        { {
}
_printk(((b"\x013mi-disp-lhbm:[%s:%d] unknown display id\n\0".as_ptr()) as *const u8), ((b"is_local_hbm\0".as_ptr()) as *const u8), (48 as i32)) };
        return ((0 as i32)) != 0;
    }
    false
}

// source line 53
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_disp_lhbm_fod_enabled(mut panel: *mut dsi_panel) -> bool {
    return ((if !(panel).is_null() { ((((*(panel)).mi_cfg).local_hbm_enabled) as i32) } else { (0 as i32) })) != 0;
}

// source line 58
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_disp_lhbm_fod_thread_create(mut df: *mut disp_feature, mut disp_id: i32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut lhbm_fod: *mut disp_lhbm_fod = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_lhbm_fod);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut __k: *mut task_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut task_struct);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_error: {
        ret = (0 as i32);
        display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
        lhbm_fod = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_lhbm_fod);
        if (((!(!(df).is_null()))) || ((!((is_support_disp_id(((disp_id) as u32))) != 0)))) {
            { {
}
_printk(((b"\x013mi-disp-lhbm:[%s:%d] invalid params\n\0".as_ptr()) as *const u8), ((b"mi_disp_lhbm_fod_thread_create\0".as_ptr()) as *const u8), (65 as i32)) };
            return ((22 as i32)).wrapping_neg();
        }
        if (((!(!(((*((((&raw mut (*(df)).d_display)) as *mut disp_display)).wrapping_offset((disp_id) as isize))).display).is_null()))) || (((((*((((&raw mut (*(df)).d_display)) as *mut disp_display)).wrapping_offset((disp_id) as isize))).intf_type) != ((0 as i32))))) {
            { {
}
_printk(((b"\x013mi-disp-lhbm:[%s:%d] unsupported display(%s intf)\n\0".as_ptr()) as *const u8), ((b"mi_disp_lhbm_fod_thread_create\0".as_ptr()) as *const u8), (73 as i32), get_disp_intf_type_name(((*((((&raw mut (*(df)).d_display)) as *mut disp_display)).wrapping_offset((disp_id) as isize))).intf_type)) };
            return ((22 as i32)).wrapping_neg();
        }
        display = ((((*((((&raw mut (*(df)).d_display)) as *mut disp_display)).wrapping_offset((disp_id) as isize))).display) as *mut dsi_display);
        if (!(mi_disp_lhbm_fod_enabled((*(display)).panel))) {
            (0 as i32);
            return (0 as i32);
        }
        lhbm_fod = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((72u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((72u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut disp_lhbm_fod);
        if (!(!(lhbm_fod).is_null())) {
            { {
}
_printk(((b"\x013mi-disp-lhbm:[%s:%d] can not allocate buffer for disp_lhbm\n\0".as_ptr()) as *const u8), ((b"mi_disp_lhbm_fod_thread_create\0".as_ptr()) as *const u8), (86 as i32)) };
            return ((12 as i32)).wrapping_neg();
        }
        ((*((((&raw mut (*(df)).d_display)) as *mut disp_display)).wrapping_offset((disp_id) as isize))).lhbm_fod_ptr = lhbm_fod;
        (*(lhbm_fod)).display = display;
        INIT_LIST_HEAD((((&raw mut (*(lhbm_fod)).event_list)) as *mut list_head));
        {
            spinlock_check((((&raw mut (*(lhbm_fod)).spinlock)) as *mut spinlock));
            (*((((&raw mut (*(lhbm_fod)).spinlock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
        }
        atomic_set((((&raw mut (*(lhbm_fod)).allow_tx_lhbm)) as *mut atomic_t), (0 as i32));
        atomic_set((((&raw mut (*(lhbm_fod)).target_brightness)) as *mut atomic_t), (0 as i32));
        {
            __init_waitqueue_head((((&raw mut (*(lhbm_fod)).fod_pending_wq)) as *mut wait_queue_head), ((b"&lhbm_fod->fod_pending_wq\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
        }
        (*(lhbm_fod)).fod_thread = { let mut __k: *mut task_struct = kthread_create_on_node(Some(mi_disp_lhbm_fod_thread_fn), ((lhbm_fod) as *mut core::ffi::c_void), ((1 as i32)).wrapping_neg(), ((b"disp_lhbm_fod:%d\0".as_ptr()) as *mut u8), disp_id);
if (!(__kforge_is_err(((__k) as *const core::ffi::c_void)))) {
    wake_up_process(__k);
}
__k };
        if __kforge_is_err((((*(lhbm_fod)).fod_thread) as *const core::ffi::c_void)) {
            { {
}
_printk(((b"\x013mi-disp-lhbm:[%s:%d] failed to create disp_fod:%d kthread\n\0".as_ptr()) as *const u8), ((b"mi_disp_lhbm_fod_thread_create\0".as_ptr()) as *const u8), (105 as i32), disp_id) };
            ret = ((__kforge_ptr_err((((*(lhbm_fod)).fod_thread) as *const core::ffi::c_void))) as i32);
            (*(lhbm_fod)).fod_thread = (core::ptr::null_mut::<core::ffi::c_void>() as *mut task_struct);
            break '__lbl_error;
        }
        sched_set_fifo((*(lhbm_fod)).fod_thread);
        (*((((&raw mut (g_lhbm_fod))) as *mut *mut disp_lhbm_fod)).wrapping_offset((disp_id) as isize)) = lhbm_fod;
        (0 as i32);
        return ret;
    } // label: error
    kfree(((lhbm_fod) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 124
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_disp_lhbm_fod_thread_destroy(mut df: *mut disp_feature, mut disp_id: i32) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut lhbm_fod: *mut disp_lhbm_fod = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_lhbm_fod);
    if (((!(!(df).is_null()))) || ((!((is_support_disp_id(((disp_id) as u32))) != 0)))) {
        { {
}
_printk(((b"\x013mi-disp-lhbm:[%s:%d] invalid params\n\0".as_ptr()) as *const u8), ((b"mi_disp_lhbm_fod_thread_destroy\0".as_ptr()) as *const u8), (130 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    lhbm_fod = ((*((((&raw mut (*(df)).d_display)) as *mut disp_display)).wrapping_offset((disp_id) as isize))).lhbm_fod_ptr;
    if !(lhbm_fod).is_null() {
        if !((*(lhbm_fod)).fod_thread).is_null() {
            kthread_stop((*(lhbm_fod)).fod_thread);
            (*(lhbm_fod)).fod_thread = (core::ptr::null_mut::<core::ffi::c_void>() as *mut task_struct);
        }
        kfree(((lhbm_fod) as *const core::ffi::c_void));
    }
    ((*((((&raw mut (*(df)).d_display)) as *mut disp_display)).wrapping_offset((disp_id) as isize))).lhbm_fod_ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_lhbm_fod);
    (*((((&raw mut (g_lhbm_fod))) as *mut *mut disp_lhbm_fod)).wrapping_offset((disp_id) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_lhbm_fod);
    (0 as i32);
    return ret;
}

// source line 151
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_get_disp_lhbm_fod(mut disp_id: i32) -> *mut disp_lhbm_fod {
    if (is_support_disp_id(((disp_id) as u32))) != 0 {
        return (*((((&raw mut (g_lhbm_fod))) as *mut *mut disp_lhbm_fod)).wrapping_offset((disp_id) as isize));
    } else {
        { {
}
_printk(((b"\x013mi-disp-lhbm:[%s:%d] unknown display id\n\0".as_ptr()) as *const u8), ((b"mi_get_disp_lhbm_fod\0".as_ptr()) as *const u8), (156 as i32)) };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_lhbm_fod);
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_lhbm_fod)
}

// source line 161
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_disp_lhbm_fod_allow_tx_lhbm(mut display: *mut dsi_display, mut enable: bool) -> i32 {
    let mut lhbm_fod: *mut disp_lhbm_fod = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_lhbm_fod);
    if (!(!(display).is_null())) {
        { {
}
_printk(((b"\x013mi-disp-lhbm:[%s:%d] Invalid display ptr\n\0".as_ptr()) as *const u8), ((b"mi_disp_lhbm_fod_allow_tx_lhbm\0".as_ptr()) as *const u8), (166 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(mi_disp_lhbm_fod_enabled((*(display)).panel))) {
        (0 as i32);
        return (0 as i32);
    }
    lhbm_fod = mi_get_disp_lhbm_fod(mi_get_disp_id((*(display)).display_type));
    if (!(!(lhbm_fod).is_null())) {
        { {
}
_printk(((b"\x013mi-disp-lhbm:[%s:%d] Invalid lhbm_fod ptr\n\0".as_ptr()) as *const u8), ((b"mi_disp_lhbm_fod_allow_tx_lhbm\0".as_ptr()) as *const u8), (178 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(lhbm_fod)).display) == (display))) && (((atomic_read((((((&raw mut (*(lhbm_fod)).allow_tx_lhbm)) as *mut atomic_t)) as *const atomic_t))) != (((enable) as i32))))) {
        atomic_set((((&raw mut (*(lhbm_fod)).allow_tx_lhbm)) as *mut atomic_t), ((enable) as i32));
        (0 as i32);
        if enable {
            __wake_up((((&raw mut (*(lhbm_fod)).fod_pending_wq)) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            if ((((atomic_read((((((&raw mut (*(lhbm_fod)).disp_off_target_brightness)) as *mut atomic_t)) as *const atomic_t))) != ((0 as i32)))) && (((atomic_read((((((&raw mut (*(lhbm_fod)).disp_off_target_brightness)) as *mut atomic_t)) as *const atomic_t))) != ((1 as i32))))) {
                mi_disp_set_local_hbm(mi_get_disp_id((*(display)).display_type), atomic_read((((((&raw mut (*(lhbm_fod)).disp_off_target_brightness)) as *mut atomic_t)) as *const atomic_t)));
            }
            (0 as i32);
        } else {
            if ((((((atomic_read((((((&raw mut (*(lhbm_fod)).target_brightness)) as *mut atomic_t)) as *const atomic_t))) != ((0 as i32)))) && (((atomic_read((((((&raw mut (*(lhbm_fod)).target_brightness)) as *mut atomic_t)) as *const atomic_t))) != ((1 as i32)))))) && ((list_empty((((((&raw mut (*(lhbm_fod)).event_list)) as *mut list_head)) as *const list_head))) != 0)) {
                atomic_set((((&raw mut (*(lhbm_fod)).disp_off_target_brightness)) as *mut atomic_t), atomic_read((((((&raw mut (*(lhbm_fod)).target_brightness)) as *mut atomic_t)) as *const atomic_t)));
            } else {
                atomic_set((((&raw mut (*(lhbm_fod)).disp_off_target_brightness)) as *mut atomic_t), (0 as i32));
            }
            atomic_set((((&raw mut (*(lhbm_fod)).target_brightness)) as *mut atomic_t), (0 as i32));
        }
    }
    return (0 as i32);
}

// source line 227
unsafe extern "C" fn mi_disp_lhbm_fod_event_notify(mut lhbm_fod: *mut disp_lhbm_fod, mut fod_status: i32) -> i32 {
    let mut display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut disp_id: i32 = (0 as i32);
    let mut fod_ui_ready: u32 = (0 as u32);
    let mut refresh_rate: u32 = (0 as u32);
    let mut ui_ready_delay_frame: u32 = (0 as u32);
    let mut delay_us: u64 = (0 as u64);
    if (((!(!(lhbm_fod).is_null()))) || ((!(!((*(lhbm_fod)).display).is_null())))) {
        { {
}
_printk(((b"\x013mi-disp-lhbm:[%s:%d] invalid params\n\0".as_ptr()) as *const u8), ((b"mi_disp_lhbm_fod_event_notify\0".as_ptr()) as *const u8), (237 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    display = (*(lhbm_fod)).display;
    if (((!(!((*(display)).panel).is_null()))) || ((!(!((*((*(display)).panel)).cur_mode).is_null())))) {
        { {
}
_printk(((b"\x013mi-disp-lhbm:[%s:%d] invalid params\n\0".as_ptr()) as *const u8), ((b"mi_disp_lhbm_fod_event_notify\0".as_ptr()) as *const u8), (244 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    refresh_rate = ((*((*((*(display)).panel)).cur_mode)).timing).refresh_rate;
    if ((((fod_status) == ((2 as i32)))) && (((refresh_rate) == ((((30 as i32)) as u32))))) {
        fod_ui_ready = (((16 as i32)) as u32);
        mi_disp_feature_event_notify_by_type(disp_id, (((2 as i32)) as u32), (((4u64)) as u32), ((fod_ui_ready) as u64));
        return ((120 as i32)).wrapping_neg();
    }
    if ((((fod_status) == ((1 as i32)))) && (((((*((*(display)).panel)).mi_cfg).lhbm_ui_ready_delay_frame) > ((0 as u32))))) {
        ui_ready_delay_frame = ((*((*(display)).panel)).mi_cfg).lhbm_ui_ready_delay_frame;
        delay_us = (((({ let __a: u32 = (((1000000 as i32)) as u32); let __b: u32 = refresh_rate; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(ui_ready_delay_frame))) as u64);
        (0 as i32);
        usleep_range(delay_us, ((delay_us).wrapping_add((((10 as i32)) as u64))));
    }
    if ((fod_status) == ((1 as i32))) {
        if ((atomic_read((((((&raw mut (*(lhbm_fod)).target_brightness)) as *mut atomic_t)) as *const atomic_t))) == ((3 as i32))) {
            fod_ui_ready = (((12 as i32)) as u32);
        } else {
            fod_ui_ready = (((8 as i32)) as u32);
        }
    } else {
        fod_ui_ready = (0 as u32);
    }
    if (atomic_read((((((&raw mut (*(lhbm_fod)).allow_tx_lhbm)) as *mut atomic_t)) as *const atomic_t))) != 0 {
        disp_id = mi_get_disp_id((*(display)).display_type);
        mi_disp_feature_event_notify_by_type(disp_id, (((2 as i32)) as u32), (((4u64)) as u32), ((fod_ui_ready) as u64));
        (0 as i32);
    }
    return (0 as i32);
}

// source line 291
unsafe extern "C" fn mi_disp_lhbm_fod_set_disp_param(mut lhbm_fod: *mut disp_lhbm_fod, mut lhbm_value: u32) -> i32 {
    let mut panel: *mut dsi_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_panel);
    let mut mi_cfg: *mut mi_dsi_panel_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mi_dsi_panel_cfg);
    let mut ctl: disp_feature_ctl = core::mem::zeroed::<disp_feature_ctl>();
    let mut dsi_display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut rc: i32 = 0 as i32;
    '__lbl_end: {
        panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_panel);
        mi_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mi_dsi_panel_cfg);
        dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
        sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
        rc = (0 as i32);
        if (((((!(!(lhbm_fod).is_null()))) || ((!(!((*(lhbm_fod)).display).is_null()))))) || ((!(!((*((*(lhbm_fod)).display)).panel).is_null())))) {
            { {
}
_printk(((b"\x013mi-disp-lhbm:[%s:%d] invalid params\n\0".as_ptr()) as *const u8), ((b"mi_disp_lhbm_fod_set_disp_param\0".as_ptr()) as *const u8), (302 as i32)) };
            return ((22 as i32)).wrapping_neg();
        }
        dsi_display = (*(lhbm_fod)).display;
        memset((((((&raw mut (ctl))) as *mut disp_feature_ctl)) as *mut core::ffi::c_void), (0 as i32), (40u64));
        panel = (*((*(lhbm_fod)).display)).panel;
        if sde_kms_is_suspend_blocked((*(dsi_display)).drm_dev) {
            { {
}
_printk(((b"\x013mi-disp-lhbm:[%s:%d] sde_kms is suspended, skip to set disp_param\n\0".as_ptr()) as *const u8), ((b"mi_disp_lhbm_fod_set_disp_param\0".as_ptr()) as *const u8), (310 as i32)) };
            return ((16 as i32)).wrapping_neg();
        }
        sde_kms = dsi_display_get_kms(dsi_display);
        if !(sde_kms).is_null() {
            sde_vm_lock(sde_kms);
            if (!(sde_vm_owns_hw(sde_kms))) {
                { {
}
_printk(((b"\x013mi-disp-lhbm:[%s:%d] op not supported due to HW unavailablity\n\0".as_ptr()) as *const u8), ((b"mi_disp_lhbm_fod_set_disp_param\0".as_ptr()) as *const u8), (319 as i32)) };
                rc = ((95 as i32)).wrapping_neg();
                break '__lbl_end;
            }
        }
        mutex_lock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
        mi_cfg = (((&raw mut (*(panel)).mi_cfg)) as *mut mi_dsi_panel_cfg);
        match ((lhbm_value) as i128) {
            2 | 3 | 4 => '__kf_sw_1: {
                (ctl).feature_id = (((9 as i32)) as u32);
                if ((lhbm_value) == ((((4 as i32)) as u32))) {
                    (ctl).feature_val = (5 as i32);
                } else {
                    if ((lhbm_value) == ((((2 as i32)) as u32))) {
                        if (((((is_aod_and_panel_initialized(panel)) as i32)) != 0) && ((((((*(mi_cfg)).panel_state) == ((2 as i32)))) || ((((*(mi_cfg)).panel_state) == ((3 as i32))))))) {
                            (ctl).feature_val = (6 as i32);
                        } else {
                            (ctl).feature_val = (1 as i32);
                        }
                    } else {
                        if ((lhbm_value) == ((((3 as i32)) as u32))) {
                            if (((((is_aod_and_panel_initialized(panel)) as i32)) != 0) && ((((((*(mi_cfg)).panel_state) == ((2 as i32)))) || ((((*(mi_cfg)).panel_state) == ((3 as i32))))))) {
                                (ctl).feature_val = (7 as i32);
                            } else {
                                (ctl).feature_val = (4 as i32);
                            }
                        } else {
                            { {
}
_printk(((b"\x013mi-disp-lhbm:[%s:%d] invalid target_brightness = %d\n\0".as_ptr()) as *const u8), ((b"mi_disp_lhbm_fod_set_disp_param\0".as_ptr()) as *const u8), (353 as i32), atomic_read((((((&raw mut (*(lhbm_fod)).target_brightness)) as *mut atomic_t)) as *const atomic_t))) };
                        }
                    }
                }
                break '__kf_sw_1;
            },
            1 => '__kf_sw_1: {
                (ctl).feature_id = (((9 as i32)) as u32);
                if is_aod_and_panel_initialized(panel) {
                    (ctl).feature_val = (11 as i32);
                } else {
                    (ctl).feature_val = (0 as i32);
                }
                break '__kf_sw_1;
            },
            0 => '__kf_sw_1: {
                (ctl).feature_id = (((9 as i32)) as u32);
                if is_aod_and_panel_initialized(panel) {
                    (ctl).feature_val = (10 as i32);
                } else {
                    (ctl).feature_val = (0 as i32);
                }
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                break '__kf_sw_1;
            },
        }
        atomic_set((((&raw mut (*(lhbm_fod)).target_brightness)) as *mut atomic_t), ((lhbm_value) as i32));
        rc = mi_dsi_panel_set_lhbm_fod_locked(panel, (((&raw mut (ctl))) as *mut disp_feature_ctl));
        (*((((&raw mut (*(mi_cfg)).feature_val)) as *mut i32)).wrapping_offset(((9 as i32)) as isize)) = (ctl).feature_val;
        if (((((!(is_hbm_fod_on(panel)))) && ((((*(panel)).panel_mode) == ((((1 as i32)) as u32)))))) && (((((mi_get_panel_id_by_dsi_panel(panel)) == ((((7 as i32)) as u32)))) || (((mi_get_panel_id_by_dsi_panel(panel)) == ((((8 as i32)) as u32))))))) {
            dsi_panel_video_mode_post_aod_locked(panel);
        }
        mutex_unlock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
    } // label: end
    if !(sde_kms).is_null() {
        sde_vm_unlock(sde_kms);
    }
    return rc;
    0 as i32
}

// source line 396
unsafe extern "C" fn mi_disp_lhbm_fod_thread_should_wake(mut lhbm_fod: *mut disp_lhbm_fod) -> bool {
    let mut should_wake: bool = ((0 as i32)) != 0;
    let mut flags: u64 = 0 as u64;
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(lhbm_fod)).spinlock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    if (((list_empty((((((&raw mut (*(lhbm_fod)).event_list)) as *mut list_head)) as *const list_head))) != 0) || ((!((atomic_read((((((&raw mut (*(lhbm_fod)).allow_tx_lhbm)) as *mut atomic_t)) as *const atomic_t))) != 0)))) {
        should_wake = ((0 as i32)) != 0;
    } else {
        should_wake = ((1 as i32)) != 0;
    }
    spin_unlock_irqrestore((((&raw mut (*(lhbm_fod)).spinlock)) as *mut spinlock), flags);
    return should_wake;
}

// source line 414
unsafe extern "C" fn mi_disp_lhbm_fod_thread_fn(mut arg: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut lhbm_fod: *mut disp_lhbm_fod = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_lhbm_fod);
    let mut entry: *mut lhbm_setting = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lhbm_setting);
    let mut temp: *mut lhbm_setting = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lhbm_setting);
    let mut lhbm_setting_event: lhbm_setting = core::mem::zeroed::<lhbm_setting>();
    let mut flag: u64 = 0 as u64;
    let mut prev_brightness: i32 = 0 as i32;
    let mut __ret: i32 = 0 as i32;
    let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__1: i64 = 0 as i64;
    let mut __int: i64 = 0 as i64;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                rc = (0 as i32);
                lhbm_fod = ((arg) as *mut disp_lhbm_fod);
                entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lhbm_setting);
                temp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lhbm_setting);
                flag = (0 as u64);
                prev_brightness = (0 as i32);
                '__kf_loop_1: while (!(kthread_should_stop())) {
                    rc = { let mut __ret: i32 = (0 as i32);
{
    {
    }
}
if (!(mi_disp_lhbm_fod_thread_should_wake(lhbm_fod))) {
    __ret = (({ let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
let mut __ret__1: i64 = 0 as i64;
let mut __int: i64 = 0 as i64;
let mut __kforge_lbl_2: i32 = 0;
'__kforge_sm_2: loop { match __kforge_lbl_2 {
0 => {
{
}
__ret__1 = (0 as i64);
init_wait_entry((((&raw mut (__wq_entry))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_202: loop {
        __int = prepare_to_wait_event((((&raw mut (*(lhbm_fod)).fod_pending_wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (1 as i32));
        if mi_disp_lhbm_fod_thread_should_wake(lhbm_fod) {
            break '__kf_loop_202;
        }
        if ((((false) || (((1 as i32)) != 0))) && ((__int) != 0)) {
            __ret__1 = __int;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        schedule();
        if mi_disp_lhbm_fod_thread_should_wake(lhbm_fod) {
            break '__kf_loop_202;
        }
    }
}
finish_wait((((&raw mut (*(lhbm_fod)).fod_pending_wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
__kforge_lbl_2 = 1; continue '__kforge_sm_2;
}
1 => {
break '__kforge_sm_2;
}
_ => break '__kforge_sm_2,
} }
__ret__1 }) as i32);
}
__ret };
                    if (rc) != 0 {
                        (0 as i32);
                        continue '__kf_loop_1;
                    }
                    {
                        {
                            (1 as i32);
                            flag = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(lhbm_fod)).spinlock)) as *mut spinlock)));
                        }
                        {
                        }
                        {
                        }
                    }
                    entry = { {
}
((((((((*((((&raw mut (*(lhbm_fod)).event_list)) as *mut list_head))).prev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut lhbm_setting) };
                    (0 as i32);
                    memcpy((((((&raw mut (lhbm_setting_event))) as *mut lhbm_setting)) as *mut core::ffi::c_void), ((entry) as *const core::ffi::c_void), (24u64));
                    if ((((((mi_get_panel_id_by_dsi_panel((*((*(lhbm_fod)).display)).panel)) == ((((7 as i32)) as u32)))) || (((mi_get_panel_id_by_dsi_panel((*((*(lhbm_fod)).display)).panel)) == ((((8 as i32)) as u32)))))) && ((((is_aod_and_panel_initialized((*((*(lhbm_fod)).display)).panel)) as i32)) != 0)) {
                        if (((((lhbm_setting_event).lhbm_value) != ((0 as i32)))) && ((((lhbm_setting_event).lhbm_value) != ((1 as i32))))) {
                            rc = mi_disp_lhbm_fod_event_notify(lhbm_fod, (2 as i32));
                            if ((rc) == (((120 as i32)).wrapping_neg())) {
                                mi_disp_lhbm_fod_allow_tx_lhbm((*(lhbm_fod)).display, ((0 as i32)) != 0);
                                (0 as i32);
                                spin_unlock_irqrestore((((&raw mut (*(lhbm_fod)).spinlock)) as *mut spinlock), flag);
                                continue '__kf_loop_1;
                            }
                        }
                    }
                    {
                        { { let __v: *mut lhbm_setting = { {
}
((((((((*((((&raw mut (*(lhbm_fod)).event_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut lhbm_setting) }; entry = __v; __v }; { let __v: *mut lhbm_setting = { {
}
(((((((((*(entry)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut lhbm_setting) }; temp = __v; __v } };
                        let mut __kf_first_2: bool = true;
                        '__kf_loop_2: loop {
                            if __kf_first_2 { __kf_first_2 = false; } else { { { let __v: *mut lhbm_setting = temp; entry = __v; __v }; { let __v: *mut lhbm_setting = { {
}
(((((((((*(temp)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut lhbm_setting) }; temp = __v; __v } }; }
                            if !((!((list_is_head((((((&raw mut (*(entry)).link)) as *mut list_head)) as *const list_head), (((((&raw mut (*(lhbm_fod)).event_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                            (0 as i32);
                            list_del((((&raw mut (*(entry)).link)) as *mut list_head));
                            kfree(((entry) as *const core::ffi::c_void));
                        }
                    }
                    prev_brightness = atomic_read((((((&raw mut (*(lhbm_fod)).target_brightness)) as *mut atomic_t)) as *const atomic_t));
                    if ((prev_brightness) != ((lhbm_setting_event).lhbm_value)) {
                        atomic_set((((&raw mut (*(lhbm_fod)).target_brightness)) as *mut atomic_t), (lhbm_setting_event).lhbm_value);
                        spin_unlock_irqrestore((((&raw mut (*(lhbm_fod)).spinlock)) as *mut spinlock), flag);
                        if (((((lhbm_setting_event).lhbm_value) == ((0 as i32)))) || ((((lhbm_setting_event).lhbm_value) == ((1 as i32))))) {
                            mi_disp_lhbm_fod_event_notify(lhbm_fod, (0 as i32));
                        }
                        rc = mi_disp_lhbm_fod_set_disp_param(lhbm_fod, (((lhbm_setting_event).lhbm_value) as u32));
                        if (rc) != 0 {
                            { {
}
_printk(((b"\x013mi-disp-lhbm:[%s:%d] lhbm_fod failed to set_disp_param, rc = %d\n\0".as_ptr()) as *const u8), ((b"mi_disp_lhbm_fod_thread_fn\0".as_ptr()) as *const u8), (488 as i32), rc) };
                            atomic_cmpxchg((((&raw mut (*(lhbm_fod)).target_brightness)) as *mut atomic_t), (lhbm_setting_event).lhbm_value, prev_brightness);
                        } else {
                            if (((((lhbm_setting_event).lhbm_value) != ((0 as i32)))) && ((((lhbm_setting_event).lhbm_value) != ((1 as i32))))) {
                                mi_disp_lhbm_fod_event_notify(lhbm_fod, (1 as i32));
                            }
                        }
                    } else {
                        spin_unlock_irqrestore((((&raw mut (*(lhbm_fod)).spinlock)) as *mut spinlock), flag);
                        (0 as i32);
                    }
                }
                return (0 as i32);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 516
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_disp_set_local_hbm(mut disp_id: i32, mut lhbm_value: i32) -> i32 {
    let mut lhbm_fod: *mut disp_lhbm_fod = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_lhbm_fod);
    let mut lhbm_setting_event: *mut lhbm_setting = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lhbm_setting);
    let mut entry: *mut lhbm_setting = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lhbm_setting);
    let mut flags: u64 = 0 as u64;
    let mut rc: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_exit: {
        lhbm_fod = mi_get_disp_lhbm_fod(disp_id);
        lhbm_setting_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lhbm_setting);
        entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lhbm_setting);
        rc = (0 as i32);
        if (!(is_local_hbm(disp_id))) {
            (0 as i32);
            return (0 as i32);
        }
        if (!(!(lhbm_fod).is_null())) {
            { {
}
_printk(((b"\x013mi-disp-lhbm:[%s:%d] invalid lhbm_fod ptr\n\0".as_ptr()) as *const u8), ((b"mi_disp_set_local_hbm\0".as_ptr()) as *const u8), (534 as i32)) };
            return ((22 as i32)).wrapping_neg();
        }
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(lhbm_fod)).spinlock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        mi_disp_feature_event_notify_by_type(disp_id, (((14 as i32)) as u32), (((4u64)) as u32), ((lhbm_value) as u64));
        if ((((lhbm_value) == ((0 as i32)))) || (((lhbm_value) == ((1 as i32))))) {
            atomic_set((((&raw mut (*(lhbm_fod)).disp_off_target_brightness)) as *mut atomic_t), lhbm_value);
        }
        if ((((((atomic_read((((((&raw mut (*(lhbm_fod)).target_brightness)) as *mut atomic_t)) as *const atomic_t))) == ((0 as i32)))) && (((lhbm_value) == ((1 as i32)))))) && ((list_empty((((((&raw mut (*(lhbm_fod)).event_list)) as *mut list_head)) as *const list_head))) != 0)) {
            (0 as i32);
            break '__lbl_exit;
        }
        lhbm_setting_event = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((24u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((24u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut lhbm_setting);
        if (!(!(lhbm_setting_event).is_null())) {
            { {
}
_printk(((b"\x013mi-disp-lhbm:[%s:%d] failed to allocate memory for lhbm_setting_event\n\0".as_ptr()) as *const u8), ((b"mi_disp_set_local_hbm\0".as_ptr()) as *const u8), (560 as i32)) };
            rc = (12 as i32);
            break '__lbl_exit;
        }
        (*(lhbm_setting_event)).lhbm_value = lhbm_value;
        INIT_LIST_HEAD((((&raw mut (*(lhbm_setting_event)).link)) as *mut list_head));
        list_add_tail((((&raw mut (*(lhbm_setting_event)).link)) as *mut list_head), (((&raw mut (*(lhbm_fod)).event_list)) as *mut list_head));
        {
            entry = { {
}
((((((((*((((&raw mut (*(lhbm_fod)).event_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut lhbm_setting) };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut lhbm_setting = { {
}
(((((((((*(entry)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut lhbm_setting) }; entry = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(entry)).link)) as *mut list_head)) as *const list_head), (((((&raw mut (*(lhbm_fod)).event_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                (0 as i32);
            }
        }
        (0 as i32);
        __wake_up((((&raw mut (*(lhbm_fod)).fod_pending_wq)) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    } // label: exit
    spin_unlock_irqrestore((((&raw mut (*(lhbm_fod)).spinlock)) as *mut spinlock), flags);
    return rc;
    0 as i32
}

