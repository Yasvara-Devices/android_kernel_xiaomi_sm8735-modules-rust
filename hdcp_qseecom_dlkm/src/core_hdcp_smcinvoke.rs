// ===========================================================================
// LAYER 1: Module Core Logic — hdcp_smcinvoke
// Source: qcom/opensource/securemsm-kernel/hdcp/hdcp_smcinvoke.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 20
unsafe extern "C" fn hdcp1_verify_key(mut handle: *mut hdcp1_smcinvoke_handle) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (!(!(handle).is_null())) {
        { {
}
_printk(((b"\x013invalid HDCP 1.x handle\n\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(((((*(handle)).hdcp_state) & ((((1 as i32)) as u32)))) != 0)) {
        { {
}
_printk(((b"\x013%s app not loaded\n\0".as_ptr()) as *const u8), ((b"hdcp1\0".as_ptr()) as *mut u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    ret = hdcp1_verify((*(handle)).hdcp1_app_obj, (((1 as i32)) as u32));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013hdcp1_verify failed error:%d\n\0".as_ptr()) as *const u8), ret) };
    }
    return ret;
}

// source line 41
unsafe extern "C" fn hdcp1_key_set(mut handle: *mut hdcp1_smcinvoke_handle, mut aksv_msb: *mut u32, mut aksv_lsb: *mut u32) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut ksvRes: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ksvResLen: u64 = (0 as u64);
    ksvRes = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((8 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((8 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if (!(!(ksvRes).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((((aksv_msb) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u32)))) || (((aksv_lsb) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))))) {
        { {
}
_printk(((b"\x013invalid aksv\n\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!(handle).is_null())) {
        { {
}
_printk(((b"\x013invalid HDCP 1.x handle\n\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(((((*(handle)).hdcp_state) & ((((1 as i32)) as u32)))) != 0)) {
        { {
}
_printk(((b"\x013hdcp1 app not loaded\n\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    ret = hdcp1_set_key((*(handle)).hdcp1_app_obj, ((ksvRes) as *mut core::ffi::c_void), (((8 as i32)) as u64), (((&raw mut (ksvResLen))) as *mut u64));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013hdcp1_set_key failed ret=%d\n\0".as_ptr()) as *const u8), ret) };
        return ((126 as i32)).wrapping_neg();
    }
    (*(aksv_msb)) = (((((((((((((*(ksvRes).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) | ((((((*(ksvRes).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))))) | ((((((*(ksvRes).wrapping_offset(((2 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) | ((((*(ksvRes).wrapping_offset(((3 as i32)) as isize))) as i32)))) as u32);
    (*(aksv_lsb)) = (((((((((((((*(ksvRes).wrapping_offset(((4 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) | ((((((*(ksvRes).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))))) | ((((((*(ksvRes).wrapping_offset(((6 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) | ((((*(ksvRes).wrapping_offset(((7 as i32)) as isize))) as i32)))) as u32);
    ret = hdcp1_validate_aksv((*(aksv_msb)), (*(aksv_lsb)));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013aksv validation failed (%d)\n\0".as_ptr()) as *const u8), ret) };
    }
    return ret;
}

// source line 85
#[unsafe(no_mangle)]
pub unsafe extern "C" fn load_app(mut app_name: *mut u8, mut app_obj: *mut Object, mut app_controller_obj: *mut Object) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut buffer: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut shm: qtee_shm = core::mem::zeroed::<qtee_shm>();
    let mut size: u64 = 0 as u64;
    let mut client_env: Object = core::mem::zeroed::<Object>();
    let mut app_loader: Object = core::mem::zeroed::<Object>();
    '__lbl_error: {
        ret = (0 as i32);
        buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        shm = { let mut __init: qtee_shm = core::mem::zeroed();
__init.paddr = (0 as u64);
__init };
        size = (0 as u64);
        client_env = { let mut __init: Object = core::mem::zeroed();
__init.invoke = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u32, *mut ObjectArg, u32) -> i32>::None);
__init.context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init };
        app_loader = { let mut __init: Object = core::mem::zeroed();
__init.invoke = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u32, *mut ObjectArg, u32) -> i32>::None);
__init.context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init };
        buffer = firmware_request_from_smcinvoke(((app_name) as *const u8), (((&raw mut (size))) as *mut u64), (((&raw mut (shm))) as *mut qtee_shm));
        if ((buffer) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
            { {
}
_printk(((b"\x013firmware_request_from_smcinvoke failed\n\0".as_ptr()) as *const u8)) };
            return ((22 as i32)).wrapping_neg();
        }
        ret = get_client_env_object((((&raw mut (client_env))) as *mut Object));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013get_client_env_object failed :%d\n\0".as_ptr()) as *const u8), ret) };
            (client_env).invoke = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u32, *mut ObjectArg, u32) -> i32>::None);
            (client_env).context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            break '__lbl_error;
        }
        ret = IClientEnv_open(client_env, (((3 as i32)) as u32), (((&raw mut (app_loader))) as *mut Object));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013IClientEnv_open failed :%d\n\0".as_ptr()) as *const u8), ret) };
            (app_loader).invoke = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u32, *mut ObjectArg, u32) -> i32>::None);
            (app_loader).context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            break '__lbl_error;
        }
        ret = IAppLoader_loadFromBuffer(app_loader, ((buffer) as *const core::ffi::c_void), size, app_controller_obj);
        if (ret) != 0 {
            { {
}
_printk(((b"\x013IAppLoader_loadFromBuffer failed :%d\n\0".as_ptr()) as *const u8), ret) };
            (*(app_controller_obj)).invoke = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u32, *mut ObjectArg, u32) -> i32>::None);
            (*(app_controller_obj)).context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            break '__lbl_error;
        }
        ret = IAppController_getAppObject((*(app_controller_obj)), app_obj);
        if (ret) != 0 {
            { {
}
_printk(((b"\x013IAppController_getAppObject failed :%d\n\0".as_ptr()) as *const u8), ret) };
            break '__lbl_error;
        }
    } // label: error
    qtee_shmbridge_free_shm((((&raw mut (shm))) as *mut qtee_shm));
    Object_replace((((&raw mut (app_loader))) as *mut Object), { let mut __init: Object = core::mem::zeroed();
__init.invoke = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u32, *mut ObjectArg, u32) -> i32>::None);
__init.context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init });
    Object_replace((((&raw mut (client_env))) as *mut Object), { let mut __init: Object = core::mem::zeroed();
__init.invoke = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u32, *mut ObjectArg, u32) -> i32>::None);
__init.context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init });
    return ret;
    0 as i32
}

// source line 139
unsafe extern "C" fn hdcp1_app_load(mut handle: *mut hdcp1_smcinvoke_handle) -> i32 {
    let mut ret: i32 = 0 as i32;
    '__lbl_error: {
        ret = (0 as i32);
        if (!(!(handle).is_null())) {
            { {
}
_printk(((b"\x013invalid input\n\0".as_ptr()) as *const u8)) };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        if ((((*(handle)).hdcp_state) & ((((1 as i32)) as u32)))) != 0 {
            break '__lbl_error;
        }
        ret = load_app(((b"hdcp1\0".as_ptr()) as *mut u8), (((&raw mut (*(handle)).hdcp1_app_obj)) as *mut Object), (((&raw mut (*(handle)).hdcp1_appcontroller_obj)) as *mut Object));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013hdcp1 TA load failed :%d\n\0".as_ptr()) as *const u8), ret) };
            break '__lbl_error;
        }
        if ((((match (((*(handle)).hdcp1_app_obj).invoke) { Some(__f) => __f as usize, None => 0usize }) as u64)) == ((0 as u64))) {
            { {
}
_printk(((b"\x013hdcp1_app_obj is NULL\n\0".as_ptr()) as *const u8)) };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        ret = load_app(((b"ops\0".as_ptr()) as *mut u8), (((&raw mut (*(handle)).hdcp1ops_app_obj)) as *mut Object), (((&raw mut (*(handle)).hdcp1ops_appcontroller_obj)) as *mut Object));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013hdcp1ops TA load failed :%d\n\0".as_ptr()) as *const u8), ret) };
            break '__lbl_error;
        }
        if ((((match (((*(handle)).hdcp1ops_app_obj).invoke) { Some(__f) => __f as usize, None => 0usize }) as u64)) == ((0 as u64))) {
            { {
}
_printk(((b"\x013hdcp1ops_app_obj is NULL\n\0".as_ptr()) as *const u8)) };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        { let __lp = ((&raw mut (*(handle)).hdcp_state)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
    } // label: error
    return ret;
    0 as i32
}

// source line 184
unsafe extern "C" fn hdcp1_app_unload(mut handle: *mut hdcp1_smcinvoke_handle) {
    if (((!(!(handle).is_null()))) || ((!(!(((*(handle)).hdcp1_app_obj).context).is_null())))) {
        { {
}
_printk(((b"\x013invalid handle\n\0".as_ptr()) as *const u8)) };
        return;
    }
    if (!(((((*(handle)).hdcp_state) & ((((1 as i32)) as u32)))) != 0)) {
        { {
}
_printk(((b"\x014hdcp1 app not loaded\n\0".as_ptr()) as *const u8)) };
        return;
    }
    Object_replace((((&raw mut (*(handle)).hdcp1_app_obj)) as *mut Object), { let mut __init: Object = core::mem::zeroed();
__init.invoke = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u32, *mut ObjectArg, u32) -> i32>::None);
__init.context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init });
    Object_replace((((&raw mut (*(handle)).hdcp1_appcontroller_obj)) as *mut Object), { let mut __init: Object = core::mem::zeroed();
__init.invoke = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u32, *mut ObjectArg, u32) -> i32>::None);
__init.context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init });
    Object_replace((((&raw mut (*(handle)).hdcp1ops_app_obj)) as *mut Object), { let mut __init: Object = core::mem::zeroed();
__init.invoke = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u32, *mut ObjectArg, u32) -> i32>::None);
__init.context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init });
    Object_replace((((&raw mut (*(handle)).hdcp1ops_appcontroller_obj)) as *mut Object), { let mut __init: Object = core::mem::zeroed();
__init.invoke = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u32, *mut ObjectArg, u32) -> i32>::None);
__init.context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init });
    { let __lp = ((&raw mut (*(handle)).hdcp_state)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((1 as i32)))) as u32))); *__lp = __nv; __nv };
    (0 as i32);
}

// source line 205
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdcp1_init_smcinvoke() -> *mut core::ffi::c_void {
    let mut handle: *mut hdcp1_smcinvoke_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp1_smcinvoke_handle);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_error: {
        handle = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((80u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((80u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut hdcp1_smcinvoke_handle);
        if (!(!(handle).is_null())) {
            break '__lbl_error;
        }
    } // label: error
    return ((handle) as *mut core::ffi::c_void);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)
}

// source line 217
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdcp1_feature_supported_smcinvoke(mut data: *mut core::ffi::c_void) -> bool {
    let mut ret: i32 = 0 as i32;
    let mut supported: bool = false;
    let mut handle: *mut hdcp1_smcinvoke_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp1_smcinvoke_handle);
    '__lbl_error: {
        ret = (0 as i32);
        supported = ((0 as i32)) != 0;
        handle = ((data) as *mut hdcp1_smcinvoke_handle);
        if (!(!(handle).is_null())) {
            { {
}
_printk(((b"\x013invalid handle\n\0".as_ptr()) as *const u8)) };
            break '__lbl_error;
        }
        if (*(handle)).feature_supported {
            supported = ((1 as i32)) != 0;
            break '__lbl_error;
        }
        ret = hdcp1_app_load(handle);
        if (((!((ret) != 0))) && (((((*(handle)).hdcp_state) & ((((1 as i32)) as u32)))) != 0)) {
            if (!((hdcp1_verify_key(handle)) != 0)) {
                (0 as i32);
                (*(handle)).feature_supported = ((1 as i32)) != 0;
                supported = ((1 as i32)) != 0;
            }
            hdcp1_app_unload(handle);
        }
    } // label: error
    return supported;
    false
}

// source line 246
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdcp1_set_enc_smcinvoke(mut data: *mut core::ffi::c_void, mut enable: bool) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut handle: *mut hdcp1_smcinvoke_handle = ((data) as *mut hdcp1_smcinvoke_handle);
    if (((!(!(handle).is_null()))) || ((!(!(((*(handle)).hdcp1_app_obj).context).is_null())))) {
        { {
}
_printk(((b"\x013invalid HDCP 1.x handle\n\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (!((*(handle)).feature_supported)) {
        { {
}
_printk(((b"\x013HDCP 1.x not supported\n\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(((((*(handle)).hdcp_state) & ((((1 as i32)) as u32)))) != 0)) {
        { {
}
_printk(((b"\x013%s app not loaded\n\0".as_ptr()) as *const u8), ((b"hdcp1\0".as_ptr()) as *mut u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    ret = hdcp1_set_encryption((*(handle)).hdcp1_app_obj, ((enable) as u32));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013hdcp1_set_encryption failed :%d\n\0".as_ptr()) as *const u8), ret) };
    }
    return ret;
}

// source line 273
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdcp1_ops_notify_smcinvoke(mut data: *mut core::ffi::c_void, mut topo: *mut core::ffi::c_void, mut is_authenticated: bool) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut handle: *mut hdcp1_smcinvoke_handle = ((data) as *mut hdcp1_smcinvoke_handle);
    if (((!(!(handle).is_null()))) || ((!(!(((*(handle)).hdcp1ops_app_obj).context).is_null())))) {
        { {
}
_printk(((b"\x013invalid HDCP 1.x ops handle\n\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (!((*(handle)).feature_supported)) {
        { {
}
_printk(((b"\x013HDCP 1.x not supported\n\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(((((*(handle)).hdcp_state) & ((((1 as i32)) as u32)))) != 0)) {
        { {
}
_printk(((b"\x013%s app not loaded\n\0".as_ptr()) as *const u8), ((b"ops\0".as_ptr()) as *mut u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    ret = hdcp1_ops_notify_topology_change((*(handle)).hdcp1ops_app_obj);
    if (ret) != 0 {
        { {
}
_printk(((b"\x013hdcp1_ops_notify_topology_change failed, ret=%d\n\0".as_ptr()) as *const u8), ret) };
    }
    return ret;
}

// source line 300
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdcp1_start_smcinvoke(mut data: *mut core::ffi::c_void, mut aksv_msb: *mut u32, mut aksv_lsb: *mut u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut handle: *mut hdcp1_smcinvoke_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp1_smcinvoke_handle);
    '__lbl_error: {
        '__lbl_key_error: {
            ret = (0 as i32);
            handle = ((data) as *mut hdcp1_smcinvoke_handle);
            if (((!(!(aksv_msb).is_null()))) || ((!(!(aksv_lsb).is_null())))) {
                { {
}
_printk(((b"\x013invalid aksv output buffer\n\0".as_ptr()) as *const u8)) };
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_error;
            }
            if (!(!(handle).is_null())) {
                { {
}
_printk(((b"\x013invalid handle\n\0".as_ptr()) as *const u8)) };
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_error;
            }
            if (!((*(handle)).feature_supported)) {
                { {
}
_printk(((b"\x013feature not supported\n\0".as_ptr()) as *const u8)) };
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_error;
            }
            if ((((*(handle)).hdcp_state) & ((((1 as i32)) as u32)))) != 0 {
                (0 as i32);
                break '__lbl_error;
            }
            ret = hdcp1_app_load(handle);
            if (ret) != 0 {
                break '__lbl_error;
            }
            ret = hdcp1_key_set(handle, aksv_msb, aksv_lsb);
            if (ret) != 0 {
                break '__lbl_key_error;
            }
            (0 as i32);
            return ret;
        } // label: key_error
        hdcp1_app_unload(handle);
    } // label: error
    return ret;
    0 as i32
}

// source line 345
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdcp1_stop_smcinvoke(mut data: *mut core::ffi::c_void) {
    let mut hdcp1_handle: *mut hdcp1_smcinvoke_handle = ((data) as *mut hdcp1_smcinvoke_handle);
    if (!(!(hdcp1_handle).is_null())) {
        { {
}
_printk(((b"\x013invalid HDCP 1.x handle\n\0".as_ptr()) as *const u8)) };
        return;
    }
    if (!(((((*(hdcp1_handle)).hdcp_state) & ((((1 as i32)) as u32)))) != 0)) {
        { {
}
_printk(((b"\x013hdcp1 app not loaded\n\0".as_ptr()) as *const u8)) };
        return;
    }
    Object_replace((((&raw mut (*(hdcp1_handle)).hdcp1_app_obj)) as *mut Object), { let mut __init: Object = core::mem::zeroed();
__init.invoke = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u32, *mut ObjectArg, u32) -> i32>::None);
__init.context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init });
    Object_replace((((&raw mut (*(hdcp1_handle)).hdcp1_appcontroller_obj)) as *mut Object), { let mut __init: Object = core::mem::zeroed();
__init.invoke = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u32, *mut ObjectArg, u32) -> i32>::None);
__init.context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init });
    Object_replace((((&raw mut (*(hdcp1_handle)).hdcp1ops_app_obj)) as *mut Object), { let mut __init: Object = core::mem::zeroed();
__init.invoke = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u32, *mut ObjectArg, u32) -> i32>::None);
__init.context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init });
    Object_replace((((&raw mut (*(hdcp1_handle)).hdcp1ops_appcontroller_obj)) as *mut Object), { let mut __init: Object = core::mem::zeroed();
__init.invoke = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u32, *mut ObjectArg, u32) -> i32>::None);
__init.context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init });
    { let __lp = ((&raw mut (*(hdcp1_handle)).hdcp_state)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((1 as i32)))) as u32))); *__lp = __nv; __nv };
}

// source line 367
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdcp2_init_smcinvoke(mut device_type: u32) -> *mut core::ffi::c_void {
    let mut handle: *mut hdcp2_smcinvoke_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp2_smcinvoke_handle);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_error: {
        handle = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((128u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((128u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut hdcp2_smcinvoke_handle);
        if (!(!(handle).is_null())) {
            break '__lbl_error;
        }
        (*(handle)).device_type = device_type;
    } // label: error
    return ((handle) as *mut core::ffi::c_void);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)
}

// source line 381
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdcp2_deinit_smcinvoke(mut ctx: *mut core::ffi::c_void) {
    kfree_sensitive(((ctx) as *const core::ffi::c_void));
}

// source line 386
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdcp_get_version(mut handle: *mut hdcp2_smcinvoke_handle) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut app_major_version: u32 = 0 as u32;
    let mut appversion: u32 = 0 as u32;
    '__lbl_error: {
        ret = (0 as i32);
        app_major_version = (0 as u32);
        appversion = (0 as u32);
        if ((((*(handle)).hdcp_state) & ((((1 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x013hdcp2p2 TA already loaded\n\0".as_ptr()) as *const u8)) };
            break '__lbl_error;
        }
        ret = hdcp2p2_version((*(handle)).hdcp2_app_obj, (((&raw mut (appversion))) as *mut u32));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013hdcp2p2_version failed :%d\n\0".as_ptr()) as *const u8), ret) };
            break '__lbl_error;
        }
        app_major_version = ((((appversion) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)));
        (0 as i32);
    } // label: error
    return ret;
    0 as i32
}

// source line 410
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdcp2_app_init(mut handle: *mut hdcp2_smcinvoke_handle) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut app_minor_version: u32 = 0 as u32;
    let mut clientversion: u32 = 0 as u32;
    let mut appversion: u32 = 0 as u32;
    '__lbl_error: {
        ret = (0 as i32);
        app_minor_version = (0 as u32);
        clientversion = (0 as u32);
        appversion = (0 as u32);
        if ((((*(handle)).hdcp_state) & ((((1 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x013hdcp2p2 TA already loaded\n\0".as_ptr()) as *const u8)) };
            break '__lbl_error;
        }
        clientversion = (((131328 as i32)) as u32);
        ret = hdcp2p2_init((*(handle)).hdcp2_app_obj, clientversion, (((&raw mut (appversion))) as *mut u32));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013hdcp2p2_init failed:%d\n\0".as_ptr()) as *const u8), ret) };
            break '__lbl_error;
        }
        app_minor_version = ((((appversion) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)));
        if ((app_minor_version) != ((((1 as i32)) as u32))) {
            { {
}
_printk(((b"\x013client-app minor version mismatch app(%d), client(%d)\n\0".as_ptr()) as *const u8), app_minor_version, (1 as i32)) };
            ret = ((1 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        { {
}
_printk(((b"\x013client version major(%d), minor(%d), patch(%d)\n\0".as_ptr()) as *const u8), (2 as i32), (1 as i32), (0 as i32)) };
        { {
}
_printk(((b"\x013app version major(%d), minor(%d), patch(%d)\n\0".as_ptr()) as *const u8), ((((appversion) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32))), ((((appversion) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32))), ((appversion) & ((((255 as i32)) as u32)))) };
    } // label: error
    return ret;
    0 as i32
}

// source line 452
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdcp2_app_tx_init(mut handle: *mut hdcp2_smcinvoke_handle) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut ctxhandle: u32 = 0 as u32;
    '__lbl_error: {
        ret = (0 as i32);
        ctxhandle = (0 as u32);
        if (!(((((*(handle)).hdcp_state) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x013session not initialized\n\0".as_ptr()) as *const u8)) };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        if ((((*(handle)).hdcp_state) & ((((4 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x013txmtr already initialized\n\0".as_ptr()) as *const u8)) };
            break '__lbl_error;
        }
        ret = hdcp2p2_tx_init((*(handle)).hdcp2_app_obj, (*(handle)).session_id, (((&raw mut (ctxhandle))) as *mut u32));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013hdcp2p2_tx_init failed :%d\n\0".as_ptr()) as *const u8), ret) };
            break '__lbl_error;
        }
        (*(handle)).tz_ctxhandle = ctxhandle;
        { let __lp = ((&raw mut (*(handle)).hdcp_state)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4 as i32)) as u32))); *__lp = __nv; __nv };
    } // label: error
    return ret;
    0 as i32
}

// source line 481
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdcp2_app_tx_deinit(mut handle: *mut hdcp2_smcinvoke_handle) -> i32 {
    let mut ret: i32 = 0 as i32;
    '__lbl_error: {
        ret = (0 as i32);
        if (!(((((*(handle)).hdcp_state) & ((((1 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x013hdcp2p2 TA not loaded\n\0".as_ptr()) as *const u8)) };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        if (!(((((*(handle)).hdcp_state) & ((((4 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x013txmtr not initialized\n\0".as_ptr()) as *const u8)) };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        ret = hdcp2p2_tx_deinit((*(handle)).hdcp2_app_obj, (*(handle)).tz_ctxhandle);
        if (ret) != 0 {
            { {
}
_printk(((b"\x013hdcp2p2_tx_deinit failed :%d\n\0".as_ptr()) as *const u8), ret) };
            break '__lbl_error;
        }
        { let __lp = ((&raw mut (*(handle)).hdcp_state)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((4 as i32)))) as u32))); *__lp = __nv; __nv };
    } // label: error
    return ret;
    0 as i32
}

// source line 508
unsafe extern "C" fn hdcp2_app_load(mut handle: *mut hdcp2_smcinvoke_handle) -> i32 {
    let mut ret: i32 = 0 as i32;
    '__lbl_error: {
        ret = (0 as i32);
        if (!(!(handle).is_null())) {
            { {
}
_printk(((b"\x013invalid input\n\0".as_ptr()) as *const u8)) };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        if ((((*(handle)).hdcp_state) & ((((1 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x013hdcp2p2 TA already loaded\n\0".as_ptr()) as *const u8)) };
            break '__lbl_error;
        }
        ret = load_app(((b"hdcp2p2\0".as_ptr()) as *mut u8), (((&raw mut (*(handle)).hdcp2_app_obj)) as *mut Object), (((&raw mut (*(handle)).hdcp2_appcontroller_obj)) as *mut Object));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013hdcp2p2 TA load_app failed :%d\n\0".as_ptr()) as *const u8), ret) };
            break '__lbl_error;
        }
        if ((((match (((*(handle)).hdcp2_app_obj).invoke) { Some(__f) => __f as usize, None => 0usize }) as u64)) == ((0 as u64))) {
            { {
}
_printk(((b"\x013hdcp2p2 app object is NULL\n\0".as_ptr()) as *const u8)) };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        ret = load_app(((b"hdcpsrm\0".as_ptr()) as *mut u8), (((&raw mut (*(handle)).hdcpsrm_app_obj)) as *mut Object), (((&raw mut (*(handle)).hdcpsrm_appcontroller_obj)) as *mut Object));
        if ((ret) == ((16 as i32))) {
            { {
}
_printk(((b"\x013hdcpsrm TA already loaded\n\0".as_ptr()) as *const u8)) };
        } else {
            if (ret) != 0 {
                { {
}
_printk(((b"\x013hdcpsrm TA load failed :%d\n\0".as_ptr()) as *const u8), ret) };
                break '__lbl_error;
            }
        }
        if ((((match (((*(handle)).hdcpsrm_app_obj).invoke) { Some(__f) => __f as usize, None => 0usize }) as u64)) == ((0 as u64))) {
            { {
}
_printk(((b"\x013hdcpsrm app object is NULL\n\0".as_ptr()) as *const u8)) };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        ret = hdcp_get_version(handle);
        if (ret) != 0 {
            { {
}
_printk(((b"\x013library get version failed\n\0".as_ptr()) as *const u8)) };
            break '__lbl_error;
        }
        ret = hdcp2_app_init(handle);
        if (ret) != 0 {
            { {
}
_printk(((b"\x013app init failed\n\0".as_ptr()) as *const u8)) };
            break '__lbl_error;
        }
        { let __lp = ((&raw mut (*(handle)).hdcp_state)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
    } // label: error
    return ret;
    0 as i32
}

// source line 569
unsafe extern "C" fn hdcp2_app_unload(mut handle: *mut hdcp2_smcinvoke_handle) -> i32 {
    let mut ret: i32 = 0 as i32;
    '__lbl_error: {
        ret = (0 as i32);
        ret = hdcp2p2_deinit((*(handle)).hdcp2_app_obj);
        if (ret) != 0 {
            { {
}
_printk(((b"\x013hdcp2p2_deinit failed:%d\n\0".as_ptr()) as *const u8), ret) };
            break '__lbl_error;
        }
        Object_replace((((&raw mut (*(handle)).hdcp2_app_obj)) as *mut Object), { let mut __init: Object = core::mem::zeroed();
__init.invoke = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u32, *mut ObjectArg, u32) -> i32>::None);
__init.context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init });
        Object_replace((((&raw mut (*(handle)).hdcp2_appcontroller_obj)) as *mut Object), { let mut __init: Object = core::mem::zeroed();
__init.invoke = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u32, *mut ObjectArg, u32) -> i32>::None);
__init.context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init });
        Object_replace((((&raw mut (*(handle)).hdcpsrm_app_obj)) as *mut Object), { let mut __init: Object = core::mem::zeroed();
__init.invoke = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u32, *mut ObjectArg, u32) -> i32>::None);
__init.context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init });
        Object_replace((((&raw mut (*(handle)).hdcpsrm_appcontroller_obj)) as *mut Object), { let mut __init: Object = core::mem::zeroed();
__init.invoke = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u32, *mut ObjectArg, u32) -> i32>::None);
__init.context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init });
        { let __lp = ((&raw mut (*(handle)).hdcp_state)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((1 as i32)))) as u32))); *__lp = __nv; __nv };
    } // label: error
    return ret;
    0 as i32
}

// source line 590
unsafe extern "C" fn hdcp2_verify_key(mut handle: *mut hdcp2_smcinvoke_handle) -> i32 {
    let mut ret: i32 = 0 as i32;
    '__lbl_error: {
        ret = (0 as i32);
        if (!(((((*(handle)).hdcp_state) & ((((1 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x013%s app not loaded\n\0".as_ptr()) as *const u8), ((b"hdcp2p2\0".as_ptr()) as *mut u8)) };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        ret = hdcp2p2_verify_key((*(handle)).hdcp2_app_obj);
        if (ret) != 0 {
            { {
}
_printk(((b"\x013hdcp2p2_verify_key failed:%d\n\0".as_ptr()) as *const u8), ret) };
            break '__lbl_error;
        }
    } // label: error
    return ret;
    0 as i32
}

// source line 610
unsafe extern "C" fn hdcp2_app_session_init(mut handle: *mut hdcp2_smcinvoke_handle) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut sessionId: u32 = 0 as u32;
    '__lbl_error: {
        ret = (0 as i32);
        sessionId = (0 as u32);
        if (!(((((*(handle)).hdcp_state) & ((((1 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x013hdcp2p2 app not loaded\n\0".as_ptr()) as *const u8)) };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        if ((((*(handle)).hdcp_state) & ((((2 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x013session already initialized\n\0".as_ptr()) as *const u8)) };
            break '__lbl_error;
        }
        if ((((match (((*(handle)).hdcp2_app_obj).invoke) { Some(__f) => __f as usize, None => 0usize }) as u64)) == ((0 as u64))) {
            { {
}
_printk(((b"\x013hdcp2_app_obj is NULL\n\0".as_ptr()) as *const u8)) };
            break '__lbl_error;
        }
        ret = hdcp2p2_session_init((*(handle)).hdcp2_app_obj, (*(handle)).device_type, (((&raw mut (sessionId))) as *mut u32));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013hdcp2p2_session_init failed ret:%d\n\0".as_ptr()) as *const u8), ret) };
            break '__lbl_error;
        }
        (*(handle)).session_id = sessionId;
        { let __lp = ((&raw mut (*(handle)).hdcp_state)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u32))); *__lp = __nv; __nv };
    } // label: error
    return ret;
    0 as i32
}

// source line 644
unsafe extern "C" fn hdcp2_app_session_deinit(mut handle: *mut hdcp2_smcinvoke_handle) -> i32 {
    let mut ret: i32 = 0 as i32;
    '__lbl_error: {
        ret = (0 as i32);
        if (!(((((*(handle)).hdcp_state) & ((((1 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x013hdcp2p2 app not loaded\n\0".as_ptr()) as *const u8)) };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        if (!(((((*(handle)).hdcp_state) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x013session not initialized\n\0".as_ptr()) as *const u8)) };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        ret = hdcp2p2_session_deinit((*(handle)).hdcp2_app_obj, (*(handle)).session_id);
        if (ret) != 0 {
            { {
}
_printk(((b"\x013hdcp2p2_session_deinit failed:%d\n\0".as_ptr()) as *const u8), ret) };
            break '__lbl_error;
        }
        { let __lp = ((&raw mut (*(handle)).hdcp_state)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((2 as i32)))) as u32))); *__lp = __nv; __nv };
    } // label: error
    return ret;
    0 as i32
}

// source line 671
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdcp2_app_start_smcinvoke(mut ctx: *mut core::ffi::c_void, mut req_len: u32) -> i32 {
    let mut handle: *mut hdcp2_smcinvoke_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp2_smcinvoke_handle);
    let mut ret: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_error: {
        handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp2_smcinvoke_handle);
        ret = (0 as i32);
        handle = ((ctx) as *mut hdcp2_smcinvoke_handle);
        if (!(!(handle).is_null())) {
            { {
}
_printk(((b"\x013Invalid handle\n\0".as_ptr()) as *const u8)) };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        (((*(handle)).app_data).request).data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof((((534 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof((((534 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
        if (!(!((((*(handle)).app_data).request).data).is_null())) {
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        (((*(handle)).app_data).response).data = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kmalloc_noprof((((129 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kmalloc_noprof((((129 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut u8);
        if (!(!((((*(handle)).app_data).response).data).is_null())) {
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        ret = hdcp2_app_load(handle);
        if (ret) != 0 {
            break '__lbl_error;
        }
        ret = hdcp2_app_session_init(handle);
        if (ret) != 0 {
            break '__lbl_error;
        }
        ret = hdcp2_app_tx_init(handle);
        if (ret) != 0 {
            break '__lbl_error;
        }
    } // label: error
    return ret;
    0 as i32
}

// source line 712
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdcp2_app_start_auth_smcinvoke(mut ctx: *mut core::ffi::c_void, mut req_len: u32) -> i32 {
    let mut handle: *mut hdcp2_smcinvoke_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp2_smcinvoke_handle);
    let mut ret: i32 = 0 as i32;
    let mut resMsgOut: u64 = 0 as u64;
    let mut timeout: u32 = 0 as u32;
    let mut flag: u32 = 0 as u32;
    let mut ctxhandle: u32 = 0 as u32;
    let mut resMsg: [u8; 129] = core::mem::zeroed::<[u8; 129]>();
    '__lbl_error: {
        handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp2_smcinvoke_handle);
        ret = (0 as i32);
        resMsgOut = (0 as u64);
        timeout = (0 as u32);
        flag = (0 as u32);
        ctxhandle = (0 as u32);
        resMsg = { let mut __init: [u8; 129] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
        handle = ((ctx) as *mut hdcp2_smcinvoke_handle);
        if (!(!(handle).is_null())) {
            { {
}
_printk(((b"\x013Invalid handle\n\0".as_ptr()) as *const u8)) };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        (((*(handle)).app_data).request).length = req_len;
        if (!(((((*(handle)).hdcp_state) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x013session not initialized\n\0".as_ptr()) as *const u8)) };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        if (!(((((*(handle)).hdcp_state) & ((((4 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x013txmtr not initialized\n\0".as_ptr()) as *const u8)) };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        ret = hdcp2p2_start_auth((*(handle)).hdcp2_app_obj, (*(handle)).tz_ctxhandle, (((((&raw mut (resMsg))) as *mut u8)) as *mut core::ffi::c_void), (((129 as i32)) as u64), (((&raw mut (resMsgOut))) as *mut u64), (((&raw mut (timeout))) as *mut u32), (((&raw mut (flag))) as *mut u32), (((&raw mut (ctxhandle))) as *mut u32));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013hdcp2p2_start_auth failed :%d\n\0".as_ptr()) as *const u8), ret) };
            break '__lbl_error;
        }
        memcpy((((((*(handle)).app_data).response).data) as *mut core::ffi::c_void), (((((&raw mut (resMsg))) as *mut u8)) as *const core::ffi::c_void), resMsgOut);
        (((*(handle)).app_data).response).length = ((resMsgOut) as u32);
        ((*(handle)).app_data).timeout = timeout;
        ((*(handle)).app_data).repeater_flag = ((0 as i32)) != 0;
        (*(handle)).tz_ctxhandle = ctxhandle;
    } // label: error
    return ret;
    0 as i32
}

// source line 765
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdcp2_app_process_msg_smcinvoke(mut ctx: *mut core::ffi::c_void, mut req_len: u32) -> i32 {
    let mut handle: *mut hdcp2_smcinvoke_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp2_smcinvoke_handle);
    let mut ret: i32 = 0 as i32;
    let mut resMsgLen: u64 = 0 as u64;
    let mut timeout: u32 = 0 as u32;
    let mut flag: u32 = 0 as u32;
    let mut state: u32 = 0 as u32;
    let mut resMsg: [u8; 129] = core::mem::zeroed::<[u8; 129]>();
    '__lbl_error: {
        handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp2_smcinvoke_handle);
        ret = (0 as i32);
        resMsgLen = (0 as u64);
        timeout = (0 as u32);
        flag = (0 as u32);
        state = (0 as u32);
        resMsg = { let mut __init: [u8; 129] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
        handle = ((ctx) as *mut hdcp2_smcinvoke_handle);
        if (!(!(handle).is_null())) {
            { {
}
_printk(((b"\x013Invalid handle\n\0".as_ptr()) as *const u8)) };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        (((*(handle)).app_data).request).length = req_len;
        if (!(!((((*(handle)).app_data).request).data).is_null())) {
            { {
}
_printk(((b"\x013invalid request buffer\n\0".as_ptr()) as *const u8)) };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        ret = hdcp2p2_rcvd_msg((*(handle)).hdcp2_app_obj, (((((*(handle)).app_data).request).data) as *const core::ffi::c_void), (((((*(handle)).app_data).request).length) as u64), (*(handle)).tz_ctxhandle, (((((&raw mut (resMsg))) as *mut u8)) as *mut core::ffi::c_void), (((129 as i32)) as u64), (((&raw mut (resMsgLen))) as *mut u64), (((&raw mut (timeout))) as *mut u32), (((&raw mut (flag))) as *mut u32), (((&raw mut (state))) as *mut u32));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013hdcp2p2_rcvd_msg failed :%d\n\0".as_ptr()) as *const u8), ret) };
            break '__lbl_error;
        }
        memcpy((((((*(handle)).app_data).response).data) as *mut core::ffi::c_void), (((((&raw mut (resMsg))) as *mut u8)) as *const core::ffi::c_void), resMsgLen);
        if ((flag) == ((((1 as i32)) as u32))) {
            ((*(handle)).app_data).repeater_flag = ((1 as i32)) != 0;
        }
        (((*(handle)).app_data).response).length = ((resMsgLen) as u32);
        ((*(handle)).app_data).timeout = timeout;
    } // label: error
    return ret;
    0 as i32
}

// source line 814
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdcp2_app_timeout_smcinvoke(mut ctx: *mut core::ffi::c_void, mut req_len: u32) -> i32 {
    let mut handle: *mut hdcp2_smcinvoke_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp2_smcinvoke_handle);
    let mut ret: i32 = 0 as i32;
    let mut timeout: u32 = 0 as u32;
    let mut resMsgLenOut: u64 = 0 as u64;
    let mut resMsg: [u8; 129] = core::mem::zeroed::<[u8; 129]>();
    '__lbl_error: {
        handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp2_smcinvoke_handle);
        ret = (0 as i32);
        timeout = (0 as u32);
        resMsgLenOut = (0 as u64);
        resMsg = { let mut __init: [u8; 129] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
        handle = ((ctx) as *mut hdcp2_smcinvoke_handle);
        if (!(!(handle).is_null())) {
            { {
}
_printk(((b"\x013Invalid handle\n\0".as_ptr()) as *const u8)) };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        (((*(handle)).app_data).request).length = req_len;
        ret = hdcp2p2_send_timeout((*(handle)).hdcp2_app_obj, (*(handle)).tz_ctxhandle, (((((&raw mut (resMsg))) as *mut u8)) as *mut core::ffi::c_void), (((129 as i32)) as u64), (((&raw mut (resMsgLenOut))) as *mut u64), (((&raw mut (timeout))) as *mut u32));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013hdcp2p2_send_timeout failed :%d\n\0".as_ptr()) as *const u8), ret) };
            break '__lbl_error;
        }
        memcpy((((((*(handle)).app_data).response).data) as *mut core::ffi::c_void), (((((&raw mut (resMsg))) as *mut u8)) as *const core::ffi::c_void), resMsgLenOut);
        (((*(handle)).app_data).response).length = ((resMsgLenOut) as u32);
        ((*(handle)).app_data).timeout = timeout;
    } // label: error
    return ret;
    0 as i32
}

// source line 850
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdcp2_app_enable_encryption_smcinvoke(mut ctx: *mut core::ffi::c_void, mut req_len: u32) -> i32 {
    let mut handle: *mut hdcp2_smcinvoke_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp2_smcinvoke_handle);
    let mut ret: i32 = 0 as i32;
    '__lbl_error: {
        handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp2_smcinvoke_handle);
        ret = (0 as i32);
        handle = ((ctx) as *mut hdcp2_smcinvoke_handle);
        if (!(!(handle).is_null())) {
            { {
}
_printk(((b"\x013Invalid handle\n\0".as_ptr()) as *const u8)) };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        (((*(handle)).app_data).request).length = req_len;
        msleep((((300 as i32)) as u32));
        ret = hdcp2p2_set_hw_key((*(handle)).hdcp2_app_obj, (*(handle)).tz_ctxhandle);
        if (ret) != 0 {
            { {
}
_printk(((b"\x013hdcp2p2_set_hw_key failed:%d\n\0".as_ptr()) as *const u8), ret) };
            break '__lbl_error;
        }
        { let __lp = ((&raw mut (*(handle)).hdcp_state)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((8 as i32)) as u32))); *__lp = __nv; __nv };
    } // label: error
    return ret;
    0 as i32
}

// source line 882
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdcp2_app_query_stream_smcinvoke(mut ctx: *mut core::ffi::c_void, mut req_len: u32) -> i32 {
    let mut handle: *mut hdcp2_smcinvoke_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp2_smcinvoke_handle);
    let mut ret: i32 = 0 as i32;
    let mut timeout: u32 = 0 as u32;
    let mut resMsgLenOut: u64 = 0 as u64;
    let mut resMsg: [u8; 129] = core::mem::zeroed::<[u8; 129]>();
    '__lbl_error: {
        handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp2_smcinvoke_handle);
        ret = (0 as i32);
        timeout = (0 as u32);
        resMsgLenOut = (0 as u64);
        resMsg = { let mut __init: [u8; 129] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
        handle = ((ctx) as *mut hdcp2_smcinvoke_handle);
        if (!(!(handle).is_null())) {
            { {
}
_printk(((b"\x013Invalid handle\n\0".as_ptr()) as *const u8)) };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        (((*(handle)).app_data).request).length = req_len;
        ret = hdcp2p2_query_stream_type((*(handle)).hdcp2_app_obj, (*(handle)).tz_ctxhandle, (((((&raw mut (resMsg))) as *mut u8)) as *mut core::ffi::c_void), (((129 as i32)) as u64), (((&raw mut (resMsgLenOut))) as *mut u64), (((&raw mut (timeout))) as *mut u32));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013hdcp2p2_query_stream_type failed :%d\n\0".as_ptr()) as *const u8), ret) };
            break '__lbl_error;
        }
        memcpy((((((*(handle)).app_data).response).data) as *mut core::ffi::c_void), (((((&raw mut (resMsg))) as *mut u8)) as *const core::ffi::c_void), resMsgLenOut);
        (((*(handle)).app_data).response).length = ((resMsgLenOut) as u32);
        ((*(handle)).app_data).timeout = timeout;
    } // label: error
    return ret;
    0 as i32
}

// source line 918
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdcp2_app_stop_smcinvoke(mut ctx: *mut core::ffi::c_void) -> i32 {
    let mut handle: *mut hdcp2_smcinvoke_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp2_smcinvoke_handle);
    let mut ret: i32 = 0 as i32;
    '__lbl_end: {
        handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp2_smcinvoke_handle);
        ret = (0 as i32);
        handle = ((ctx) as *mut hdcp2_smcinvoke_handle);
        if (!(!(handle).is_null())) {
            { {
}
_printk(((b"\x013Invalid handle\n\0".as_ptr()) as *const u8)) };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        ret = hdcp2_app_tx_deinit(handle);
        if (ret) != 0 {
            break '__lbl_end;
        }
        ret = hdcp2_app_session_deinit(handle);
        if (ret) != 0 {
            break '__lbl_end;
        }
        ret = hdcp2_app_unload(handle);
        kfree((((((*(handle)).app_data).request).data) as *const core::ffi::c_void));
        kfree((((((*(handle)).app_data).response).data) as *const core::ffi::c_void));
    } // label: end
    return ret;
    0 as i32
}

// source line 948
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdcp2_feature_supported_smcinvoke(mut ctx: *mut core::ffi::c_void) -> bool {
    let mut handle: *mut hdcp2_smcinvoke_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp2_smcinvoke_handle);
    let mut ret: i32 = 0 as i32;
    let mut supported: bool = false;
    '__lbl_error: {
        handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp2_smcinvoke_handle);
        ret = (0 as i32);
        supported = ((0 as i32)) != 0;
        handle = ((ctx) as *mut hdcp2_smcinvoke_handle);
        if (!(!(handle).is_null())) {
            { {
}
_printk(((b"\x013invalid input\n\0".as_ptr()) as *const u8)) };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        if (*(handle)).feature_supported {
            supported = ((1 as i32)) != 0;
            break '__lbl_error;
        }
        ret = hdcp2_app_load(handle);
        if (!((ret) != 0)) {
            if (!((hdcp2_verify_key(handle)) != 0)) {
                (0 as i32);
                (*(handle)).feature_supported = ((1 as i32)) != 0;
                supported = ((1 as i32)) != 0;
            }
            hdcp2_app_unload(handle);
        }
    } // label: error
    return supported;
    false
}

// source line 980
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdcp2_force_encryption_smcinvoke(mut ctx: *mut core::ffi::c_void, mut enable: u32) -> i32 {
    let mut handle: *mut hdcp2_smcinvoke_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp2_smcinvoke_handle);
    let mut ret: i32 = 0 as i32;
    '__lbl_error: {
        handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp2_smcinvoke_handle);
        ret = (0 as i32);
        handle = ((ctx) as *mut hdcp2_smcinvoke_handle);
        if (!(!(handle).is_null())) {
            { {
}
_printk(((b"\x013Invalid handle\n\0".as_ptr()) as *const u8)) };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        if (((*(handle)).hdcp_state) == ((((8 as i32)) as u32))) {
            msleep((((200 as i32)) as u32));
        }
        ret = hdcp2p2_force_encryption((*(handle)).hdcp2_app_obj, (*(handle)).tz_ctxhandle, enable);
        if (ret) != 0 {
            { {
}
_printk(((b"\x013hdcp2p2_force_encryption failed :%d\n\0".as_ptr()) as *const u8), ret) };
            break '__lbl_error;
        }
    } // label: error
    return ret;
    0 as i32
}

// source line 1007
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdcp2_open_stream_smcinvoke(mut ctx: *mut core::ffi::c_void, mut vc_payload_id: u8, mut stream_number: u8, mut stream_id: *mut u32) -> i32 {
    let mut handle: *mut hdcp2_smcinvoke_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp2_smcinvoke_handle);
    let mut ret: i32 = 0 as i32;
    let mut streamid: u32 = 0 as u32;
    '__lbl_error: {
        handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp2_smcinvoke_handle);
        ret = (0 as i32);
        streamid = (0 as u32);
        handle = ((ctx) as *mut hdcp2_smcinvoke_handle);
        if (!(!(handle).is_null())) {
            { {
}
_printk(((b"\x013Invalid handle\n\0".as_ptr()) as *const u8)) };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        if (!(((((*(handle)).hdcp_state) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x013session not initialized\n\0".as_ptr()) as *const u8)) };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        if (!(((((*(handle)).hdcp_state) & ((((4 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x013txmtr not initialized\n\0".as_ptr()) as *const u8)) };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        ret = hdcp2p2_session_open_stream((*(handle)).hdcp2_app_obj, (*(handle)).session_id, ((vc_payload_id) as u32), ((stream_number) as u32), (0 as u32), (((&raw mut (streamid))) as *mut u32));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013hdcp2p2_session_open_stream failed :%d\n\0".as_ptr()) as *const u8), ret) };
            break '__lbl_error;
        }
        (*(stream_id)) = streamid;
    } // label: error
    return ret;
    0 as i32
}

// source line 1048
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdcp2_close_stream_smcinvoke(mut ctx: *mut core::ffi::c_void, mut stream_id: u32) -> i32 {
    let mut handle: *mut hdcp2_smcinvoke_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp2_smcinvoke_handle);
    let mut ret: i32 = 0 as i32;
    '__lbl_error: {
        handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp2_smcinvoke_handle);
        ret = (0 as i32);
        handle = ((ctx) as *mut hdcp2_smcinvoke_handle);
        if (!(!(handle).is_null())) {
            { {
}
_printk(((b"\x013Invalid handle\n\0".as_ptr()) as *const u8)) };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        if (!(((((*(handle)).hdcp_state) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x013session not initialized\n\0".as_ptr()) as *const u8)) };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        if (!(((((*(handle)).hdcp_state) & ((((4 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x013txmtr not initialized\n\0".as_ptr()) as *const u8)) };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        ret = hdcp2p2_session_close_stream((*(handle)).hdcp2_app_obj, (*(handle)).session_id, stream_id);
        if (ret) != 0 {
            { {
}
_printk(((b"\x013hdcp2p2_session_close_stream failed :%d\n\0".as_ptr()) as *const u8), ret) };
            break '__lbl_error;
        }
    } // label: error
    return ret;
    0 as i32
}

// source line 1084
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdcp2_update_app_data_smcinvoke(mut ctx: *mut core::ffi::c_void, mut app_data: *mut hdcp2_app_data) -> i32 {
    let mut handle: *mut hdcp2_smcinvoke_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp2_smcinvoke_handle);
    let mut ret: i32 = (0 as i32);
    handle = ((ctx) as *mut hdcp2_smcinvoke_handle);
    if (((!(!(handle).is_null()))) || ((!(!(app_data).is_null())))) {
        { {
}
_printk(((b"\x013Invalid handle\n\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    ((*(app_data)).request).data = (((*(handle)).app_data).request).data;
    ((*(app_data)).request).length = (((*(handle)).app_data).request).length;
    ((*(app_data)).response).data = (((*(handle)).app_data).response).data;
    ((*(app_data)).response).length = (((*(handle)).app_data).response).length;
    (*(app_data)).timeout = ((*(handle)).app_data).timeout;
    (*(app_data)).repeater_flag = ((*(handle)).app_data).repeater_flag;
    return ret;
}

