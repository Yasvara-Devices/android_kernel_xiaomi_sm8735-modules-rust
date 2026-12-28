// ===========================================================================
// LAYER 1: Module Core Logic — sipa_tuning_misc
// Source: qcom/opensource/audio-kernel/asoc/codecs/sia91xx/sipa_tuning_misc.c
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
    pub static mut g_sipa_turning: *mut sipa_turning_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sipa_turning_t);
    #[unsafe(no_mangle)]
    pub static mut sipa_cmd_dev: miscdevice = unsafe { { let mut __init: miscdevice = core::mem::zeroed();
__init.minor = (255 as i32);
__init.name = ((b"sipa_cmd\0".as_ptr()) as *const u8);
__init.fops = (((((&raw mut (sipa_turning_cmd_fops))) as *mut file_operations)) as *const file_operations);
__init } };
    #[unsafe(no_mangle)]
    pub static mut sipa_tool_dev: miscdevice = unsafe { { let mut __init: miscdevice = core::mem::zeroed();
__init.minor = (255 as i32);
__init.name = ((b"sipa_tool\0".as_ptr()) as *const u8);
__init.fops = (((((&raw mut (sipa_turning_tool_fops))) as *mut file_operations)) as *const file_operations);
__init } };
}
pub use __globals::g_sipa_turning;
pub use __globals::sipa_cmd_dev;
pub use __globals::sipa_tool_dev;

core::arch::global_asm!(".globl init_module\n.set init_module, sipa_tuning_if_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, sipa_tuning_if_exit");

// source line 49
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn sipa_tuning_if_init() -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut r#priv: *mut sipa_turning_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sipa_turning_t);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__1: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__2: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__3: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__4: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__5: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__6: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__7: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_err1: {
        '__lbl_err2: {
            ret = (0 as i32);
            r#priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sipa_turning_t);
            { {
}
_printk(((b"\x016[ info] %s: run\n\0".as_ptr()) as *const u8), ((b"sipa_tuning_if_init\0".as_ptr()) as *const u8)) };
            r#priv = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((41504u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((41504u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut sipa_turning_t);
            if ((r#priv) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sipa_turning_t))) {
                { {
}
_printk(((b"\x013[  err] %s: kmalloc failed \n\0".as_ptr()) as *const u8), ((b"sipa_tuning_if_init\0".as_ptr()) as *const u8)) };
                return ((14 as i32)).wrapping_neg();
            }
            {
                __init_waitqueue_head((((&raw mut ((*(r#priv)).toolup).wq)) as *mut wait_queue_head), ((b"&priv->toolup.wq\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
            }
            {
                __init_waitqueue_head((((&raw mut ((*(r#priv)).tooldown).wq)) as *mut wait_queue_head), ((b"&priv->tooldown.wq\0".as_ptr()) as *const u8), (((&raw mut (__key__1))) as *mut lock_class_key));
            }
            {
                __init_waitqueue_head((((&raw mut ((*(r#priv)).cmdup).wq)) as *mut wait_queue_head), ((b"&priv->cmdup.wq\0".as_ptr()) as *const u8), (((&raw mut (__key__2))) as *mut lock_class_key));
            }
            {
                __init_waitqueue_head((((&raw mut ((*(r#priv)).cmddown).wq)) as *mut wait_queue_head), ((b"&priv->cmddown.wq\0".as_ptr()) as *const u8), (((&raw mut (__key__3))) as *mut lock_class_key));
            }
            {
                __mutex_init((((&raw mut ((*(r#priv)).toolup).lock)) as *mut mutex), ((b"&priv->toolup.lock\0".as_ptr()) as *const u8), (((&raw mut (__key__4))) as *mut lock_class_key));
            }
            {
                __mutex_init((((&raw mut ((*(r#priv)).tooldown).lock)) as *mut mutex), ((b"&priv->tooldown.lock\0".as_ptr()) as *const u8), (((&raw mut (__key__5))) as *mut lock_class_key));
            }
            {
                __mutex_init((((&raw mut ((*(r#priv)).cmdup).lock)) as *mut mutex), ((b"&priv->cmdup.lock\0".as_ptr()) as *const u8), (((&raw mut (__key__6))) as *mut lock_class_key));
            }
            {
                __mutex_init((((&raw mut ((*(r#priv)).cmddown).lock)) as *mut mutex), ((b"&priv->cmddown.lock\0".as_ptr()) as *const u8), (((&raw mut (__key__7))) as *mut lock_class_key));
            }
            ret = misc_register((((&raw mut (sipa_cmd_dev))) as *mut miscdevice));
            if (ret) != 0 {
                { {
}
_printk(((b"\x013[  err] %s: err\n\0".as_ptr()) as *const u8), ((b"sipa_tuning_if_init\0".as_ptr()) as *const u8)) };
                break '__lbl_err1;
            }
            ret = misc_register((((&raw mut (sipa_tool_dev))) as *mut miscdevice));
            if (ret) != 0 {
                { {
}
_printk(((b"\x013[  err] %s: err\n\0".as_ptr()) as *const u8), ((b"sipa_tuning_if_init\0".as_ptr()) as *const u8)) };
                break '__lbl_err2;
            }
            g_sipa_turning = r#priv;
            { {
}
_printk(((b"\x016[ info] %s: success\n\0".as_ptr()) as *const u8), ((b"sipa_tuning_if_init\0".as_ptr()) as *const u8)) };
            return (0 as i32);
        } // label: err2
        misc_deregister((((&raw mut (sipa_cmd_dev))) as *mut miscdevice));
    } // label: err1
    if !(r#priv).is_null() {
        kfree(((r#priv) as *const core::ffi::c_void));
        r#priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sipa_turning_t);
    }
    return ret;
    0 as i32
}

// source line 96
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn sipa_tuning_if_exit() {
    { {
}
_printk(((b"\x016[ info] %s: run\n\0".as_ptr()) as *const u8), ((b"sipa_tuning_if_exit\0".as_ptr()) as *const u8)) };
    if !(g_sipa_turning).is_null() {
        mutex_destroy((((&raw mut ((*(g_sipa_turning)).toolup).lock)) as *mut mutex));
        mutex_destroy((((&raw mut ((*(g_sipa_turning)).tooldown).lock)) as *mut mutex));
        mutex_destroy((((&raw mut ((*(g_sipa_turning)).cmdup).lock)) as *mut mutex));
        mutex_destroy((((&raw mut ((*(g_sipa_turning)).cmddown).lock)) as *mut mutex));
        kfree(((g_sipa_turning) as *const core::ffi::c_void));
        g_sipa_turning = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sipa_turning_t);
    }
    misc_deregister((((&raw mut (sipa_cmd_dev))) as *mut miscdevice));
    misc_deregister((((&raw mut (sipa_tool_dev))) as *mut miscdevice));
}

