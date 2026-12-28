// ===========================================================================
// LAYER 1: Module Core Logic — sipa_parameter
// Source: qcom/opensource/audio-kernel/asoc/codecs/sia91xx/sipa_parameter.c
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
    pub static mut g_fw_name: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    pub static mut sipa_parameters: *mut __sipa_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __sipa_param);
    pub static mut sipa_fw_loaded: u32 = (0 as u32);
    pub static mut sipa_fw_load_lock: mutex = unsafe { core::mem::zeroed() };
}
pub use __globals::g_fw_name;
use __globals::sipa_parameters;
use __globals::sipa_fw_loaded;
use __globals::sipa_fw_load_lock;

// source line 44
unsafe extern "C" fn sipa_fw_load_retry(mut si_pa: *mut sipa_dev_s) {
    { let __lp = ((&raw mut (*(si_pa)).fw_load_count)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    if (((((*(si_pa)).fw_load_count) as i32)) < ((15 as i32))) {
        queue_delayed_work((*(si_pa)).sipa_wq, (((&raw mut (*(si_pa)).fw_load_work)) as *mut delayed_work), msecs_to_jiffies((((2000 as i32)) as u32)));
    } else {
        { {
}
_printk(((b"\x013[  err][%s] %s: load retries failed !\n\0".as_ptr()) as *const u8), ((b"sipa_param \0".as_ptr()) as *mut u8), ((b"sipa_fw_load_retry\0".as_ptr()) as *const u8)) };
        (*(si_pa)).fw_load_count = (0 as u8);
    }
}

// source line 192
unsafe extern "C" fn sipa_fw_load_work_delay(mut work: *mut work_struct) {
    let mut ret: i32 = 0 as i32;
    let mut sz: u32 = 0 as u32;
    let mut param: *const __sipa_param_fw = (core::ptr::null_mut::<core::ffi::c_void>() as *const __sipa_param_fw);
    let mut si_pa: *mut sipa_dev_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sipa_dev_s);
    let mut cont: *const firmware = (core::ptr::null_mut::<core::ffi::c_void>() as *const firmware);
    let mut dest: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_load_error: {
        '__lbl_pending_actions: {
            ret = (0 as i32);
            sz = (0 as u32);
            param = (core::ptr::null_mut::<core::ffi::c_void>() as *const __sipa_param_fw);
            si_pa = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((240 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sipa_dev_s) };
            cont = (core::ptr::null_mut::<core::ffi::c_void>() as *const firmware);
            (0 as i32);
            if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut sipa_dev_s)) == (si_pa)) {
                { {
}
_printk(((b"\x013[  err][%s] %s: NULL == si_pa \n\0".as_ptr()) as *const u8), ((b"sipa_param \0".as_ptr()) as *mut u8), ((b"sipa_fw_load_work_delay\0".as_ptr()) as *const u8)) };
                return;
            }
            mutex_lock((((&raw mut (sipa_fw_load_lock))) as *mut mutex));
            if (((((((1 as i32)) as u32)) == (sipa_fw_loaded))) || ((((core::ptr::null_mut::<core::ffi::c_void>() as *mut __sipa_param)) != (sipa_parameters)))) {
                break '__lbl_pending_actions;
            }
            ret = request_firmware((((&raw mut (cont))) as *mut *const firmware), ((g_fw_name) as *const u8), (((&raw mut (*((*(si_pa)).pdev)).dev)) as *mut device));
            if (ret) != 0 {
                (0 as i32);
                mutex_unlock((((&raw mut (sipa_fw_load_lock))) as *mut mutex));
                sipa_fw_load_retry(si_pa);
                return;
            }
            sz = (((188u64)) as u32);
            if ((((sz) as u64)) > ((*(cont)).size)) {
                { {
}
_printk(((b"\x013[  err][%s] %s: sizeof(SIPA_PARAM_FW)(%u) > cont->size(%lu) \n\0".as_ptr()) as *const u8), ((b"sipa_param \0".as_ptr()) as *mut u8), ((b"sipa_fw_load_work_delay\0".as_ptr()) as *const u8), sz, (*(cont)).size) };
                break '__lbl_load_error;
            }
            param = (((((*(cont)).data) as *mut __sipa_param_fw)) as *const __sipa_param_fw);
            { let __old = sz; let __nv = __old.wrapping_add(core::ptr::read_unaligned(((&raw const (*(param)).data_size)) as *const u32)); sz = __nv; __nv };
            if ((((sz) as u64)) > ((*(cont)).size)) {
                { {
}
_printk(((b"\x013[  err][%s] %s: sz(%u) > cont->size(%lu) \n\0".as_ptr()) as *const u8), ((b"sipa_param \0".as_ptr()) as *mut u8), ((b"sipa_fw_load_work_delay\0".as_ptr()) as *const u8), sz, (*(cont)).size) };
                break '__lbl_load_error;
            } else {
                if ((((sz) as u64)) < ((*(cont)).size)) {
                    { {
}
_printk(((b"\x014[ warn][%s] %s: sz(%u) < cont->size(%lu) \n\0".as_ptr()) as *const u8), ((b"sipa_param \0".as_ptr()) as *mut u8), ((b"sipa_fw_load_work_delay\0".as_ptr()) as *const u8), sz, (*(cont)).size) };
                }
            }
            if (((((65541 as i32)) as u32)) != (core::ptr::read_unaligned(((&raw const (*(param)).version)) as *const u32))) {
                { {
}
_printk(((b"\x013[  err][%s] %s: SIPA_FW_VER(0x%08x) != param->version(0x%08x) \n\0".as_ptr()) as *const u8), ((b"sipa_param \0".as_ptr()) as *mut u8), ((b"sipa_fw_load_work_delay\0".as_ptr()) as *const u8), (65541 as i32), core::ptr::read_unaligned(((&raw const (*(param)).version)) as *const u32)) };
                break '__lbl_load_error;
            }
            if ((core::ptr::read_unaligned(((&raw const (*(param)).crc)) as *const u32)) != (crc32((((((&raw const (*(param)).version)) as *const u32)) as *mut u8), ((((((sz) as u64)).wrapping_sub((4u64)))) as u32)))) {
                { {
}
_printk(((b"\x013[  err][%s] %s: param crc(0x%x) check failed! \n\0".as_ptr()) as *const u8), ((b"sipa_param \0".as_ptr()) as *mut u8), ((b"sipa_fw_load_work_delay\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw const (*(param)).crc)) as *const u32)) };
                break '__lbl_load_error;
            }
            sipa_parameters = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((136u64)).wrapping_add(((sz) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((136u64)).wrapping_add(((sz) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut __sipa_param);
            if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut __sipa_param)) == (sipa_parameters)) {
                { {
}
_printk(((b"\x013[  err][%s] %s: kmalloc failed \n\0".as_ptr()) as *const u8), ((b"sipa_param \0".as_ptr()) as *mut u8), ((b"sipa_fw_load_work_delay\0".as_ptr()) as *const u8)) };
                break '__lbl_load_error;
            }
            dest = (((((&raw mut (*(sipa_parameters)).fw)) as *mut __sipa_param_fw)) as *mut core::ffi::c_void);
            memcpy(dest, (((*(cont)).data) as *const core::ffi::c_void), ((sz) as u64));
            release_firmware(cont);
            sipa_fw_loaded = (((1 as i32)) as u32);
        } // label: pending_actions
        mutex_unlock((((&raw mut (sipa_fw_load_lock))) as *mut mutex));
        sipa_pending_actions(si_pa);
        (0 as i32);
        return;
    } // label: load_error
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut __sipa_param)) != (sipa_parameters)) {
        kfree(((sipa_parameters) as *const core::ffi::c_void));
        sipa_parameters = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __sipa_param);
    }
    sipa_fw_loaded = (0 as u32);
    mutex_unlock((((&raw mut (sipa_fw_load_lock))) as *mut mutex));
    release_firmware(cont);
}

// source line 287
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sipa_param_load_fw(mut dev: *mut device, mut fwname: *mut u8) {
    let mut si_pa: *mut sipa_dev_s = ((dev_get_drvdata(((dev) as *const device))) as *mut sipa_dev_s);
    static mut load_lock_init_flag: bool = ((0 as i32)) != 0;
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut sipa_dev_s)) == (si_pa)) {
        { {
}
_printk(((b"\x013[  err][%s] %s: NULL == si_pa \n\0".as_ptr()) as *const u8), ((b"sipa_param \0".as_ptr()) as *mut u8), ((b"sipa_param_load_fw\0".as_ptr()) as *const u8)) };
        return;
    }
    if (((0 as i32)) == (((load_lock_init_flag) as i32))) {
        {
            static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
            __mutex_init((((&raw mut (sipa_fw_load_lock))) as *mut mutex), ((b"&sipa_fw_load_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
        }
        load_lock_init_flag = ((1 as i32)) != 0;
    }
    g_fw_name = fwname;
    {
        {
            static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
            {
                __init_work((((&raw mut (*((((&raw mut (*(si_pa)).fw_load_work)) as *mut delayed_work))).work)) as *mut work_struct), (0 as i32));
                (*((((&raw mut (*((((&raw mut (*(si_pa)).fw_load_work)) as *mut delayed_work))).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*((((&raw mut (*(si_pa)).fw_load_work)) as *mut delayed_work))).work)) as *mut work_struct))).entry)) as *mut list_head));
                (*((((&raw mut (*((((&raw mut (*(si_pa)).fw_load_work)) as *mut delayed_work))).work)) as *mut work_struct))).func = Some(sipa_fw_load_work_delay);
            }
        }
        timer_init_key((((&raw mut (*((((&raw mut (*(si_pa)).fw_load_work)) as *mut delayed_work))).timer)) as *mut timer_list), Some(delayed_work_timer_fn), (((2097152 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
    }
    queue_delayed_work((*(si_pa)).sipa_wq, (((&raw mut (*(si_pa)).fw_load_work)) as *mut delayed_work), msecs_to_jiffies((((2000 as i32)) as u32)));
}

// source line 314
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sipa_param_release() {
    sipa_fw_loaded = (0 as u32);
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut __sipa_param)) != (sipa_parameters)) {
        kfree(((sipa_parameters) as *const core::ffi::c_void));
        sipa_parameters = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __sipa_param);
    }
}

// source line 324
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sipa_param_read_chip_cfg(mut ch: u32, mut chip_type: u32, mut cfg: *mut __sipa_chip_cfg) -> *mut core::ffi::c_void {
    let mut i: i32 = 0 as i32;
    let mut chip_cfg_list: *const __sipa_param_list = (core::ptr::null_mut::<core::ffi::c_void>() as *const __sipa_param_list);
    let mut chips_cfg: *mut __sipa_chip_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __sipa_chip_cfg);
    if (((((((1 as i32)) as u32)) != (sipa_fw_loaded))) || ((((core::ptr::null_mut::<core::ffi::c_void>() as *mut __sipa_param)) == (sipa_parameters)))) {
        { {
}
_printk(((b"\x014[ warn][%s] %s: firmware unload \n\0".as_ptr()) as *const u8), ((b"sipa_param \0".as_ptr()) as *mut u8), ((b"sipa_param_read_chip_cfg\0".as_ptr()) as *const u8)) };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    if ((ch) >= ((((4 as i32)) as u32))) {
        { {
}
_printk(((b"\x013[  err][%s] %s: ch(%u) >= SIPA_CHANNEL_NUM(%u) \n\0".as_ptr()) as *const u8), ((b"sipa_param \0".as_ptr()) as *mut u8), ((b"sipa_param_read_chip_cfg\0".as_ptr()) as *const u8), ch, (4 as i32)) };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    if (((((1 as i32)) as u32)) != ((*((((&raw mut (*(((&raw mut (*(sipa_parameters)).fw)) as *mut __sipa_param_fw)).ch_en)) as *mut u32)).wrapping_offset((ch) as isize)))) {
        { {
}
_printk(((b"\x013[  err][%s] %s: 1 != sipa_parameters.fw.ch_en[%u](%u) \n\0".as_ptr()) as *const u8), ((b"sipa_param \0".as_ptr()) as *mut u8), ((b"sipa_param_read_chip_cfg\0".as_ptr()) as *const u8), ch, (*((((&raw mut (*(((&raw mut (*(sipa_parameters)).fw)) as *mut __sipa_param_fw)).ch_en)) as *mut u32)).wrapping_offset((ch) as isize))) };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut __sipa_chip_cfg)) == (cfg)) {
        { {
}
_printk(((b"\x013[  err][%s] %s: NULL == cfg \n\0".as_ptr()) as *const u8), ((b"sipa_param \0".as_ptr()) as *mut u8), ((b"sipa_param_read_chip_cfg\0".as_ptr()) as *const u8)) };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    chip_cfg_list = (((((((((&raw mut (*(((&raw mut (*(sipa_parameters)).fw)) as *mut __sipa_param_fw)).chip_cfg)) as *mut __sipa_param_list)).wrapping_offset((ch) as isize))) as *mut __sipa_param_list)) as *const __sipa_param_list);
    if ((((core::ptr::read_unaligned(((&raw const (*(chip_cfg_list)).node_size)) as *const u32)) as u64)) != ((192u64))) {
        { {
}
_printk(((b"\x013[  err][%s] %s: node_size(%d) != sizeof(SIPA_CHIP_CFG)(%lu)\0".as_ptr()) as *const u8), ((b"sipa_param \0".as_ptr()) as *mut u8), ((b"sipa_param_read_chip_cfg\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw const (*(chip_cfg_list)).node_size)) as *const u32), (192u64)) };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    chips_cfg = ((((((&raw mut (*(((&raw mut (*(sipa_parameters)).fw)) as *mut __sipa_param_fw)).data)) as *mut u8)).wrapping_offset((core::ptr::read_unaligned(((&raw const (*(chip_cfg_list)).offset)) as *const u32)) as isize)) as *mut __sipa_chip_cfg);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (core::ptr::read_unaligned(((&raw const (*(chip_cfg_list)).num)) as *const u32)))) { break '__kf_loop_1; }
            if ((chip_type) == (core::ptr::read_unaligned(((&raw mut ((*(chips_cfg).wrapping_offset((i) as isize))).chip_type)) as *const u32))) {
                memcpy(((cfg) as *mut core::ffi::c_void), ((((((chips_cfg).wrapping_offset((i) as isize))) as *mut __sipa_chip_cfg)) as *const core::ffi::c_void), (192u64));
                break '__kf_loop_1;
            }
        }
    }
    if ((((i) as u32)) >= (core::ptr::read_unaligned(((&raw const (*(chip_cfg_list)).num)) as *const u32))) {
        { {
}
_printk(((b"\x013[  err][%s] %s: chip_type(%u) mismatch chip_cfg_list->num = %d version = %x\n\0".as_ptr()) as *const u8), ((b"sipa_param \0".as_ptr()) as *mut u8), ((b"sipa_param_read_chip_cfg\0".as_ptr()) as *const u8), chip_type, core::ptr::read_unaligned(((&raw const (*(chip_cfg_list)).num)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(sipa_parameters)).fw)) as *mut __sipa_param_fw)).version)) as *const u32)) };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    return (((((&raw mut (*(((&raw mut (*(sipa_parameters)).fw)) as *mut __sipa_param_fw)).data)) as *mut u8)) as *mut core::ffi::c_void);
}

// source line 381
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sipa_param_read_extra_cfg(mut ch: u32, mut cfg: *mut __sipa_extra_cfg) -> i32 {
    if (((((((1 as i32)) as u32)) != (sipa_fw_loaded))) || ((((core::ptr::null_mut::<core::ffi::c_void>() as *mut __sipa_param)) == (sipa_parameters)))) {
        { {
}
_printk(((b"\x013[  err][%s] %s: firmware unload \n\0".as_ptr()) as *const u8), ((b"sipa_param \0".as_ptr()) as *mut u8), ((b"sipa_param_read_extra_cfg\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if ((ch) >= ((((4 as i32)) as u32))) {
        { {
}
_printk(((b"\x013[  err][%s] %s: ch(%u) >= SIPA_CHANNEL_NUM(%u) \n\0".as_ptr()) as *const u8), ((b"sipa_param \0".as_ptr()) as *mut u8), ((b"sipa_param_read_extra_cfg\0".as_ptr()) as *const u8), ch, (4 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((1 as i32)) as u32)) != ((*((((&raw mut (*(((&raw mut (*(sipa_parameters)).fw)) as *mut __sipa_param_fw)).ch_en)) as *mut u32)).wrapping_offset((ch) as isize)))) {
        { {
}
_printk(((b"\x013[  err][%s] %s: 1 != sipa_parameters.fw.ch_en[%u](%u) \n\0".as_ptr()) as *const u8), ((b"sipa_param \0".as_ptr()) as *mut u8), ((b"sipa_param_read_extra_cfg\0".as_ptr()) as *const u8), ch, (*((((&raw mut (*(((&raw mut (*(sipa_parameters)).fw)) as *mut __sipa_param_fw)).ch_en)) as *mut u32)).wrapping_offset((ch) as isize))) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut __sipa_extra_cfg)) == (cfg)) {
        { {
}
_printk(((b"\x013[  err][%s] %s: NULL == cfg \n\0".as_ptr()) as *const u8), ((b"sipa_param \0".as_ptr()) as *mut u8), ((b"sipa_param_read_extra_cfg\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    memcpy(((cfg) as *mut core::ffi::c_void), (((((((((&raw mut (*(((&raw mut (*(sipa_parameters)).fw)) as *mut __sipa_param_fw)).extra_cfg)) as *mut __sipa_extra_cfg)).wrapping_offset((ch) as isize))) as *mut __sipa_extra_cfg)) as *const core::ffi::c_void), (28u64));
    return (0 as i32);
}

// source line 411
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sipa_param_instance() -> *const __sipa_param {
    if (((((1 as i32)) as u32)) != (sipa_fw_loaded)) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *const __sipa_param);
    }
    return ((sipa_parameters) as *const __sipa_param);
}

// source line 419
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sipa_param_is_loaded() -> bool {
    if (((((((1 as i32)) as u32)) == (sipa_fw_loaded))) && ((((core::ptr::null_mut::<core::ffi::c_void>() as *mut __sipa_param)) != (sipa_parameters)))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

