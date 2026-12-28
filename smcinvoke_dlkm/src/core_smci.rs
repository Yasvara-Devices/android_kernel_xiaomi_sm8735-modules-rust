// ===========================================================================
// LAYER 1: Module Core Logic — smci
// Source: qcom/opensource/securemsm-kernel/smcinvoke/si_core_xts/smci.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_smcinvoke_dlkm_t2_init_completion"]
    fn init_completion(x: *mut completion);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut si_mutex: mutex = unsafe { { let mut __init: mutex = core::mem::zeroed();
__init.owner.counter = (0 as i64);
__init.wait_lock.raw_lock.val.counter = (0 as i32);
__init.first_waiter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mutex_waiter);
__init } };
    pub static qtee_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.unlocked_ioctl = Some(qtee_ioctl);
__init.compat_ioctl = Some(qtee_ioctl);
__init.release = Some(qtee_release);
__init } };
    pub static server_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.unlocked_ioctl = Some(server_ioctl);
__init.compat_ioctl = Some(server_ioctl);
__init.release = Some(server_release);
__init } };
    pub static mut cbo_sio_ops: si_object_operations = unsafe { { let mut __init: si_object_operations = core::mem::zeroed();
__init.release = Some(cbo_release);
__init.notify = Some(cbo_notify);
__init.dispatch = Some(cbo_dispatch);
__init } };
    pub static root_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.unlocked_ioctl = Some(root_ioctl);
__init.compat_ioctl = Some(root_ioctl);
__init.open = Some(root_open);
__init } };
    pub static mut smcinvoke_device_no: u32 = 0 as u32;
    pub static mut driver_class: *mut class = (core::ptr::null_mut::<core::ffi::c_void>() as *mut class);
    #[unsafe(no_mangle)]
    pub static mut smci_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    pub static mut smcinvoke_cdev: cdev = unsafe { core::mem::zeroed() };
    pub static smcinvoke_match: [of_device_id; 2] = unsafe { { let mut __init: [of_device_id; 2] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 115u8;
__init[0].compatible[6] = 109u8;
__init[0].compatible[7] = 99u8;
__init[0].compatible[8] = 105u8;
__init[0].compatible[9] = 110u8;
__init[0].compatible[10] = 118u8;
__init[0].compatible[11] = 111u8;
__init[0].compatible[12] = 107u8;
__init[0].compatible[13] = 101u8;
__init } };
    pub static mut smcinvoke_plat_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.probe = Some(smcinvoke_probe);
__init.driver.name = ((b"smcinvoke\0".as_ptr()) as *const u8);
__init.driver.of_match_table = (((&raw const (smcinvoke_match))) as *const of_device_id);
__init } };
}
use __globals::si_mutex;
use __globals::qtee_fops;
use __globals::server_fops;
use __globals::cbo_sio_ops;
use __globals::root_fops;
use __globals::smcinvoke_device_no;
use __globals::driver_class;
pub use __globals::smci_dev;
use __globals::smcinvoke_cdev;
use __globals::smcinvoke_match;
use __globals::smcinvoke_plat_driver;

core::arch::global_asm!(".globl init_module\n.set init_module, smcinvoke_plat_driver_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, smcinvoke_plat_driver_exit");

// source line 66
unsafe extern "C" fn is_cb_object(mut object: *mut si_object) -> i32 {
    return ((((((typeof_si_object(object)) == ((((2 as i32)) as u32)))) && ((((*(object)).ops) == ((((&raw mut (cbo_sio_ops))) as *mut si_object_operations)))))) as i32);
}

// source line 78
unsafe extern "C" fn u_handle_alloc(mut name: *const u8, mut fops: *const file_operations, mut private: *mut core::ffi::c_void, mut u_handle: *mut i64) -> i32 {
    let mut fd: i32 = 0 as i32;
    let mut file: *mut file = (core::ptr::null_mut::<core::ffi::c_void>() as *mut file);
    fd = get_unused_fd_flags((((2 as i32)) as u32));
    if ((fd) < ((0 as i32))) {
        return fd;
    }
    file = anon_inode_getfile(name, fops, private, (2 as i32));
    if __kforge_is_err(((file) as *const core::ffi::c_void)) {
        put_unused_fd(((fd) as u32));
        return ((__kforge_ptr_err(((file) as *const core::ffi::c_void))) as i32);
    }
    fd_install(((fd) as u32), file);
    (*(u_handle)) = ((fd) as i64);
    (0 as i32);
    return (0 as i32);
}

// source line 104
unsafe extern "C" fn get_file_of_type(mut fd: i32, mut fop: *const file_operations) -> *mut file {
    let mut filp: *mut file = fget(((fd) as u32));
    if (!(!(filp).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut file);
    }
    if (((*(filp)).f_op) != (fop)) {
        fput(filp);
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut file);
    }
    return filp;
}

// source line 136
unsafe extern "C" fn cb_object_alloc(mut server_id: i64) -> *mut cb_object {
    let mut filp: *mut file = (core::ptr::null_mut::<core::ffi::c_void>() as *mut file);
    let mut cb_object: *mut cb_object = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cb_object);
    filp = get_file_of_type(((server_id) as i32), (((&raw const (server_fops))) as *const file_operations));
    if (!(!(filp).is_null())) {
        return ((__kforge_err_ptr((((((9 as i32)).wrapping_neg()) as i64)) as i64)) as *mut cb_object);
    }
    cb_object = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((128u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((128u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut cb_object);
    if !(cb_object).is_null() {
        (*(cb_object)).notify_on_release = (1 as i32);
        (*(cb_object)).si = (((*(filp)).private_data) as *mut server_info);
        kref_get((((&raw mut (*((*(cb_object)).si)).refcount)) as *mut kref));
    } else {
        cb_object = ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut cb_object);
    }
    fput(filp);
    return cb_object;
}

// source line 168
unsafe extern "C" fn get_si_object_from_u_handle(mut o: *mut smcinvoke_obj, mut arg: *mut si_arg) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut object: *mut si_object = (core::ptr::null_mut::<core::ffi::c_void>() as *mut si_object);
    let mut u_handle: i64 = (*(o)).fd;
    if ((u_handle) == (((((1 as i32)).wrapping_neg()) as i64))) {
        object = (core::ptr::null_mut::<core::ffi::c_void>() as *mut si_object);
    } else {
        if ((u_handle) < (((((1 as i32)).wrapping_neg()) as i64))) {
            let mut cb_object: *mut cb_object = cb_object_alloc((*(o)).cb_server_fd);
            if (!(__kforge_is_err(((cb_object) as *const core::ffi::c_void)))) {
                (*(cb_object)).u_handle = u_handle;
                init_si_object_user((((&raw mut (*(cb_object)).object)) as *mut si_object), (((2 as i32)) as u32), (((&raw mut (cbo_sio_ops))) as *mut si_object_operations), ((b"cbo-%s%d\0".as_ptr()) as *const u8), (((&raw mut (*((*(cb_object)).si)).comm)) as *mut u8), u_handle);
                object = (((&raw mut (*(cb_object)).object)) as *mut si_object);
                get_si_object(object);
            } else {
                ret = ((__kforge_ptr_err(((cb_object) as *const core::ffi::c_void))) as i32);
            }
        } else {
            let mut dma_buf: *mut dma_buf = dma_buf_get(((u_handle) as i32));
            if (!(__kforge_is_err(((dma_buf) as *const core::ffi::c_void)))) {
                let mut x_cb: *mut cb_object = cb_object_alloc((*(o)).cb_server_fd);
                if (!(__kforge_is_err(((x_cb) as *const core::ffi::c_void)))) {
                    (*(x_cb)).u_handle = u_handle;
                }
                object = init_si_mem_object_user(dma_buf, Some(mem_object_release), (((if (((__kforge_is_err(((x_cb) as *const core::ffi::c_void))) as i32)) != 0 { (core::ptr::null_mut::<core::ffi::c_void>() as *mut cb_object) } else { x_cb })) as *mut core::ffi::c_void));
                if (!(!(object).is_null())) {
                    ret = ((22 as i32)).wrapping_neg();
                }
                get_si_object(object);
                dma_buf_put(dma_buf);
            } else {
                let mut filp: *mut file = get_file_of_type(((u_handle) as i32), (((&raw const (qtee_fops))) as *const file_operations));
                if !(filp).is_null() {
                    object = (((*(filp)).private_data) as *mut si_object);
                    get_si_object(object);
                    fput(filp);
                } else {
                    ret = ((22 as i32)).wrapping_neg();
                }
            }
        }
    }
    if (ret) != 0 {
        object = (core::ptr::null_mut::<core::ffi::c_void>() as *mut si_object);
    }
    (*(arg)).o = object;
    return ret;
}

// source line 269
unsafe extern "C" fn get_u_handle_from_si_object(mut object: *mut si_object, mut u_handle: *mut i64, mut si: *mut *mut server_info) -> i32 {
    let mut ret: i32 = (0 as i32);
    if !(si).is_null() {
        (*(si)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut server_info);
    }
    match ((typeof_si_object(object)) as i128) {
        16 => '__kf_sw_1: {
            (*(u_handle)) = ((((1 as i32)).wrapping_neg()) as i64);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            {
                if (is_mem_object(object)) != 0 {
                    let mut dma_buf: *mut dma_buf = mem_object_to_dma_buf(object);
                    get_dma_buf(dma_buf);
                    (*(u_handle)) = ((dma_buf_fd(dma_buf, (524288 as i32))) as i64);
                    if (((*(u_handle))) < ((0 as i64))) {
                        dma_buf_put(dma_buf);
                        ret = ((9 as i32)).wrapping_neg();
                    } else {
                        put_si_object(object);
                    }
                } else {
                    let mut cb_object: *mut cb_object = { {
}
(((((((object) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cb_object) };
                    (*(u_handle)) = (*(cb_object)).u_handle;
                    if !(si).is_null() {
                        (*(si)) = (*(cb_object)).si;
                    }
                    put_si_object(object);
                }
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            if (u_handle_alloc(si_object_name(object), (((&raw const (qtee_fops))) as *const file_operations), ((object) as *mut core::ffi::c_void), u_handle)) != 0 {
                ret = ((9 as i32)).wrapping_neg();
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            ret = ((9 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    if (ret) != 0 {
        (*(u_handle)) = ((((1 as i32)).wrapping_neg()) as i64);
    }
    return ret;
}

// source line 349
unsafe extern "C" fn marshal_in_req_cleanup(mut u: *mut si_arg, mut notify: i32) {
    let mut i: i32 = 0 as i32;
    let mut object: *mut si_object = (core::ptr::null_mut::<core::ffi::c_void>() as *mut si_object);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !((((*(u).wrapping_offset((i) as isize))).r#type) != 0) { break '__kf_loop_1; }
            match ((((*(u).wrapping_offset((i) as isize))).r#type) as i128) {
                3 => '__kf_sw_2: {
                    object = ((*(u).wrapping_offset((i) as isize))).o;
                    if (is_cb_object(object)) != 0 {
                        (*({ {
}
(((((((object) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cb_object) })).notify_on_release = notify;
                    } else {
                        if ((typeof_si_object(object)) == ((((1 as i32)) as u32))) {
                            ((*(u).wrapping_offset((i) as isize))).o = (core::ptr::null_mut::<core::ffi::c_void>() as *mut si_object);
                        }
                    }
                    put_si_object(object);
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    break '__kf_sw_2;
                },
            }
        }
    }
}

// source line 388
unsafe extern "C" fn marshal_in_req(mut u: *mut si_arg, mut args: *mut smcinvoke_arg, mut counts: u32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut err: i32 = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((((i) as u64)) < ((((0 as u64)).wrapping_add(((((counts) & ((((15 as i32)) as u32)))) as u64)))))) { break '__kf_loop_1; }
            ((*(u).wrapping_offset((i) as isize))).r#type = (((1 as i32)) as u32);
            ((*(u).wrapping_offset((i) as isize))).flags = (((1 as i32)) as u8);
            si_buffer::__fld_set_uaddr(((si_arg::__fld_ptr_b(((((u).wrapping_offset((i) as isize))) as *mut si_arg))) as *mut si_buffer), { (1 as i32);
(((((*(args).wrapping_offset((i) as isize))).b).addr) as *mut core::ffi::c_void) });
            core::ptr::write_unaligned(((&raw mut (*((si_arg::__fld_ptr_b(((((u).wrapping_offset((i) as isize))) as *mut si_arg))) as *mut si_buffer)).size)) as *mut u64, (((*(args).wrapping_offset((i) as isize))).b).size);
        }
    }
    {
        i = (((((0 as u64)).wrapping_add(((((counts) & ((((15 as i32)) as u32)))) as u64)))) as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((((i) as u64)) < ((((((0 as u64)).wrapping_add(((((counts) & ((((15 as i32)) as u32)))) as u64)))).wrapping_add(((((((counts) >> (((4 as i32)) as u32))) & ((((15 as i32)) as u32)))) as u64)))))) { break '__kf_loop_2; }
            ((*(u).wrapping_offset((i) as isize))).r#type = (((2 as i32)) as u32);
            ((*(u).wrapping_offset((i) as isize))).flags = (((1 as i32)) as u8);
            si_buffer::__fld_set_uaddr(((si_arg::__fld_ptr_b(((((u).wrapping_offset((i) as isize))) as *mut si_arg))) as *mut si_buffer), { (1 as i32);
(((((*(args).wrapping_offset((i) as isize))).b).addr) as *mut core::ffi::c_void) });
            core::ptr::write_unaligned(((&raw mut (*((si_arg::__fld_ptr_b(((((u).wrapping_offset((i) as isize))) as *mut si_arg))) as *mut si_buffer)).size)) as *mut u64, (((*(args).wrapping_offset((i) as isize))).b).size);
        }
    }
    {
        i = (((((((0 as u64)).wrapping_add(((((counts) & ((((15 as i32)) as u32)))) as u64)))).wrapping_add(((((((counts) >> (((4 as i32)) as u32))) & ((((15 as i32)) as u32)))) as u64)))) as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((((i) as u64)) < ((((((((0 as u64)).wrapping_add(((((counts) & ((((15 as i32)) as u32)))) as u64)))).wrapping_add(((((((counts) >> (((4 as i32)) as u32))) & ((((15 as i32)) as u32)))) as u64)))).wrapping_add(((((((counts) >> (((8 as i32)) as u32))) & ((((15 as i32)) as u32)))) as u64)))))) { break '__kf_loop_3; }
            ((*(u).wrapping_offset((i) as isize))).r#type = (((3 as i32)) as u32);
            if (!((err) != 0)) {
                err = get_si_object_from_u_handle((((&raw mut ((*(args).wrapping_offset((i) as isize))).o)) as *mut smcinvoke_obj), ((((u).wrapping_offset((i) as isize))) as *mut si_arg));
            } else {
                ((*(u).wrapping_offset((i) as isize))).o = (core::ptr::null_mut::<core::ffi::c_void>() as *mut si_object);
            }
        }
    }
    {
        i = (((((((((0 as u64)).wrapping_add(((((counts) & ((((15 as i32)) as u32)))) as u64)))).wrapping_add(((((((counts) >> (((4 as i32)) as u32))) & ((((15 as i32)) as u32)))) as u64)))).wrapping_add(((((((counts) >> (((8 as i32)) as u32))) & ((((15 as i32)) as u32)))) as u64)))) as i32);
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((((i) as u64)) < ((((((((((0 as u64)).wrapping_add(((((counts) & ((((15 as i32)) as u32)))) as u64)))).wrapping_add(((((((counts) >> (((4 as i32)) as u32))) & ((((15 as i32)) as u32)))) as u64)))).wrapping_add(((((((counts) >> (((8 as i32)) as u32))) & ((((15 as i32)) as u32)))) as u64)))).wrapping_add(((((((counts) >> (((12 as i32)) as u32))) & ((((15 as i32)) as u32)))) as u64)))))) { break '__kf_loop_4; }
            ((*(u).wrapping_offset((i) as isize))).r#type = (((4 as i32)) as u32);
        }
    }
    ((*(u).wrapping_offset((i) as isize))).r#type = (0 as u32);
    if (!((err) != 0)) {
        return (0 as i32);
    }
    marshal_in_req_cleanup(u, (0 as i32));
    {
        i = (0 as i32);
        let mut __kf_first_5: bool = true;
        '__kf_loop_5: loop {
            if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !((((*(u).wrapping_offset((i) as isize))).r#type) != 0) { break '__kf_loop_5; }
            if ((((((*(u).wrapping_offset((i) as isize))).r#type) == ((((3 as i32)) as u32)))) && (((typeof_si_object(((*(u).wrapping_offset((i) as isize))).o)) != ((((1 as i32)) as u32))))) {
                put_si_object(((*(u).wrapping_offset((i) as isize))).o);
            }
        }
    }
    return ((1 as i32)).wrapping_neg();
}

// source line 441
unsafe extern "C" fn marshal_out_req(mut args: *mut smcinvoke_arg, mut u: *mut si_arg) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut err: i32 = (0 as i32);
    '__kf_loop_1: while ((((*(u).wrapping_offset((i) as isize))).r#type) == ((((1 as i32)) as u32))) {
        { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
    }
    '__kf_loop_2: while ((((*(u).wrapping_offset((i) as isize))).r#type) == ((((2 as i32)) as u32))) {
        (((*(args).wrapping_offset((i) as isize))).b).size = core::ptr::read_unaligned(((&raw mut (*((si_arg::__fld_ptr_b(((((u).wrapping_offset((i) as isize))) as *mut si_arg))) as *mut si_buffer)).size)) as *const u64);
        { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
    }
    '__kf_loop_3: while ((((*(u).wrapping_offset((i) as isize))).r#type) == ((((3 as i32)) as u32))) {
        put_si_object(((*(u).wrapping_offset((i) as isize))).o);
        { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
    }
    '__kf_loop_4: while ((((*(u).wrapping_offset((i) as isize))).r#type) == ((((4 as i32)) as u32))) {
        if (err) != 0 {
            (((*(args).wrapping_offset((i) as isize))).o).fd = ((((1 as i32)).wrapping_neg()) as i64);
            put_si_object(((*(u).wrapping_offset((i) as isize))).o);
        } else {
            if (get_u_handle_from_si_object(((*(u).wrapping_offset((i) as isize))).o, (((&raw mut (((*(args).wrapping_offset((i) as isize))).o).fd)) as *mut i64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut server_info))) != 0 {
                put_si_object(((*(u).wrapping_offset((i) as isize))).o);
                err = ((1 as i32)).wrapping_neg();
            }
        }
        { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
    }
    if (!((err) != 0)) {
        return (0 as i32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_5: bool = true;
        '__kf_loop_5: loop {
            if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !((((*(u).wrapping_offset((i) as isize))).r#type) != 0) { break '__kf_loop_5; }
            if ((((*(u).wrapping_offset((i) as isize))).r#type) == ((((4 as i32)) as u32))) {
                if (((((*(args).wrapping_offset((i) as isize))).o).fd) >= ((0 as i64))) {
                }
            }
        }
    }
    return ((1 as i32)).wrapping_neg();
}

// source line 510
unsafe extern "C" fn marshal_in_cb_req(mut args: *mut smcinvoke_arg, mut u_args: *mut core::ffi::c_void, mut counts: *mut u32, mut u: *mut si_arg, mut target_si: *mut server_info) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut err: i32 = (0 as i32);
    let mut ib: i32 = (0 as i32);
    let mut ob: i32 = (0 as i32);
    let mut io: i32 = (0 as i32);
    let mut oo: i32 = (0 as i32);
    let mut offset: u64 = (0 as u64);
    {
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((*(u).wrapping_offset((i) as isize))).r#type) == ((((1 as i32)) as u32)))) { break '__kf_loop_1; }
            let mut u_addr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            if (!((err) != 0)) {
                (((*(args).wrapping_offset((i) as isize))).b).addr = (((((u_args) as *mut u8).wrapping_offset((offset) as isize) as *mut core::ffi::c_void)) as u64);
                (((*(args).wrapping_offset((i) as isize))).b).size = core::ptr::read_unaligned(((&raw mut (*((si_arg::__fld_ptr_b(((((u).wrapping_offset((i) as isize))) as *mut si_arg))) as *mut si_buffer)).size)) as *const u64);
                u_addr = { (1 as i32);
(((((*(args).wrapping_offset((i) as isize))).b).addr) as *mut core::ffi::c_void) };
                if (copy_to_user(u_addr, ((core::ptr::read_unaligned(((&raw mut (*((si_arg::__fld_ptr_b(((((u).wrapping_offset((i) as isize))) as *mut si_arg))) as *mut si_buffer)).addr)) as *const *mut core::ffi::c_void)) as *const core::ffi::c_void), core::ptr::read_unaligned(((&raw mut (*((si_arg::__fld_ptr_b(((((u).wrapping_offset((i) as isize))) as *mut si_arg))) as *mut si_buffer)).size)) as *const u64))) != 0 {
                    err = ((1 as i32)).wrapping_neg();
                }
                offset = ((((((offset).wrapping_add(core::ptr::read_unaligned(((&raw mut (*((si_arg::__fld_ptr_b(((((u).wrapping_offset((i) as isize))) as *mut si_arg))) as *mut si_buffer)).size)) as *const u64)))).wrapping_add((7 as u64)))) & ((!((7 as u64)))));
            }
        }
    }
    ib = i;
    {
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((*(u).wrapping_offset((i) as isize))).r#type) == ((((2 as i32)) as u32)))) { break '__kf_loop_2; }
            if (!((err) != 0)) {
                (((*(args).wrapping_offset((i) as isize))).b).addr = (((((u_args) as *mut u8).wrapping_offset((offset) as isize) as *mut core::ffi::c_void)) as u64);
                (((*(args).wrapping_offset((i) as isize))).b).size = core::ptr::read_unaligned(((&raw mut (*((si_arg::__fld_ptr_b(((((u).wrapping_offset((i) as isize))) as *mut si_arg))) as *mut si_buffer)).size)) as *const u64);
                offset = ((((((offset).wrapping_add(core::ptr::read_unaligned(((&raw mut (*((si_arg::__fld_ptr_b(((((u).wrapping_offset((i) as isize))) as *mut si_arg))) as *mut si_buffer)).size)) as *const u64)))).wrapping_add((7 as u64)))) & ((!((7 as u64)))));
            }
        }
    }
    ob = i;
    {
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((*(u).wrapping_offset((i) as isize))).r#type) == ((((3 as i32)) as u32)))) { break '__kf_loop_3; }
            let mut si: *mut server_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut server_info);
            if (!((err) != 0)) {
                if (get_u_handle_from_si_object(((*(u).wrapping_offset((i) as isize))).o, (((&raw mut (((*(args).wrapping_offset((i) as isize))).o).fd)) as *mut i64), (((&raw mut (si))) as *mut *mut server_info))) != 0 {
                    put_si_object(((*(u).wrapping_offset((i) as isize))).o);
                    err = ((1 as i32)).wrapping_neg();
                }
                if ((((!(target_si).is_null()) && (!(si).is_null()))) && (((si) != (target_si)))) {
                    err = ((1 as i32)).wrapping_neg();
                }
            } else {
                (((*(args).wrapping_offset((i) as isize))).o).fd = ((((1 as i32)).wrapping_neg()) as i64);
                put_si_object(((*(u).wrapping_offset((i) as isize))).o);
            }
        }
    }
    io = i;
    {
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((*(u).wrapping_offset((i) as isize))).r#type) == ((((4 as i32)) as u32)))) { break '__kf_loop_4; }
        }
    }
    oo = i;
    if (!((err) != 0)) {
        (*(counts)) = (0 as u32);
        { let __lp = (counts) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((oo).wrapping_sub(io))) as u32)) & ((15 as u32)))) << (((12 as i32)) as u32)))); *__lp = __nv; __nv };
        { let __lp = (counts) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((io).wrapping_sub(ob))) as u32)) & ((15 as u32)))) << (((8 as i32)) as u32)))); *__lp = __nv; __nv };
        { let __lp = (counts) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((ob).wrapping_sub(ib))) as u32)) & ((15 as u32)))) << (((4 as i32)) as u32)))); *__lp = __nv; __nv };
        { let __lp = (counts) as *mut u32; let __old = *__lp; let __nv = (__old | (((((ib) as u32)) & ((15 as u32))))); *__lp = __nv; __nv };
        return (0 as i32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_5: bool = true;
        '__kf_loop_5: loop {
            if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !((((*(u).wrapping_offset((i) as isize))).r#type) != 0) { break '__kf_loop_5; }
            if ((((*(u).wrapping_offset((i) as isize))).r#type) == ((((3 as i32)) as u32))) {
                if (((((*(args).wrapping_offset((i) as isize))).o).fd) >= ((0 as i64))) {
                }
            }
        }
    }
    return ((1 as i32)).wrapping_neg();
}

// source line 603
unsafe extern "C" fn marshal_out_cb_req(mut u: *mut si_arg, mut args: *mut smcinvoke_arg) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut err: i32 = (0 as i32);
    '__kf_loop_1: while ((((*(u).wrapping_offset((i) as isize))).r#type) == ((((1 as i32)) as u32))) {
        { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
    }
    '__kf_loop_2: while ((((*(u).wrapping_offset((i) as isize))).r#type) == ((((2 as i32)) as u32))) {
        let mut u_addr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        if (((((*(args).wrapping_offset((i) as isize))).b).size) <= (core::ptr::read_unaligned(((&raw mut (*((si_arg::__fld_ptr_b(((((u).wrapping_offset((i) as isize))) as *mut si_arg))) as *mut si_buffer)).size)) as *const u64))) {
            core::ptr::write_unaligned(((&raw mut (*((si_arg::__fld_ptr_b(((((u).wrapping_offset((i) as isize))) as *mut si_arg))) as *mut si_buffer)).size)) as *mut u64, (((*(args).wrapping_offset((i) as isize))).b).size);
            u_addr = { (1 as i32);
(((((*(args).wrapping_offset((i) as isize))).b).addr) as *mut core::ffi::c_void) };
            if (copy_from_user(core::ptr::read_unaligned(((&raw mut (*((si_arg::__fld_ptr_b(((((u).wrapping_offset((i) as isize))) as *mut si_arg))) as *mut si_buffer)).addr)) as *const *mut core::ffi::c_void), ((u_addr) as *const core::ffi::c_void), (((*(args).wrapping_offset((i) as isize))).b).size)) != 0 {
                return ((1 as i32)).wrapping_neg();
            }
        } else {
            return ((1 as i32)).wrapping_neg();
        }
        { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
    }
    '__kf_loop_3: while ((((*(u).wrapping_offset((i) as isize))).r#type) == ((((3 as i32)) as u32))) {
        { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
    }
    '__kf_loop_4: while ((((*(u).wrapping_offset((i) as isize))).r#type) == ((((4 as i32)) as u32))) {
        if (err) != 0 {
            ((*(u).wrapping_offset((i) as isize))).o = (core::ptr::null_mut::<core::ffi::c_void>() as *mut si_object);
        } else {
            err = get_si_object_from_u_handle((((&raw mut ((*(args).wrapping_offset((i) as isize))).o)) as *mut smcinvoke_obj), ((((u).wrapping_offset((i) as isize))) as *mut si_arg));
        }
        { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
    }
    if (!((err) != 0)) {
        return (0 as i32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_5: bool = true;
        '__kf_loop_5: loop {
            if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !((((*(u).wrapping_offset((i) as isize))).r#type) != 0) { break '__kf_loop_5; }
            match ((((*(u).wrapping_offset((i) as isize))).r#type) as i128) {
                4 => '__kf_sw_6: {
                    if (is_cb_object(((*(u).wrapping_offset((i) as isize))).o)) != 0 {
                        (*({ {
}
(((((((((*(u).wrapping_offset((i) as isize))).o) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cb_object) })).notify_on_release = (0 as i32);
                    }
                    if ((typeof_si_object(((*(u).wrapping_offset((i) as isize))).o)) != ((((1 as i32)) as u32))) {
                        put_si_object(((*(u).wrapping_offset((i) as isize))).o);
                    }
                    put_si_object(((*(u).wrapping_offset((i) as isize))).o);
                    break '__kf_sw_6;
                },
                _ => '__kf_sw_6: {
                    break '__kf_sw_6;
                },
            }
        }
    }
    return ((1 as i32)).wrapping_neg();
}

// source line 688
unsafe extern "C" fn txn_alloc(mut u_args_n: i32) -> *mut cb_txn {
    let mut t: *mut cb_txn = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cb_txn);
    t = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((104u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((104u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut cb_txn);
    if (!(!(t).is_null())) {
        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut cb_txn);
    }
    (*(t)).u_args_sz = ((((u_args_n) as u64)).wrapping_mul((24u64)));
    if ((*(t)).u_args_sz) != 0 {
        (*(t)).u_args = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((*(t)).u_args_sz, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((*(t)).u_args_sz, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut smcinvoke_arg);
        if (!(!((*(t)).u_args).is_null())) {
            kfree(((t) as *const core::ffi::c_void));
            return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut cb_txn);
        }
    }
    (*(t)).processing = (0 as u32);
    kref_init((((&raw mut (*(t)).refcount)) as *mut kref));
    init_completion((((&raw mut (*(t)).completion)) as *mut completion));
    INIT_LIST_HEAD((((&raw mut (*(t)).node)) as *mut list_head));
    return t;
}

// source line 716
unsafe extern "C" fn txn_free(mut cb_txn: *mut cb_txn) {
    let mut i: i32 = 0 as i32;
    let mut args: *mut si_arg = (*(cb_txn)).args;
    if !(args).is_null() {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (size_of_arg(args)))) { break '__kf_loop_1; }
                if ((((((*(args).wrapping_offset((i) as isize))).r#type) == ((((1 as i32)) as u32)))) || (((((*(args).wrapping_offset((i) as isize))).r#type) == ((((2 as i32)) as u32))))) {
                    kfree(((core::ptr::read_unaligned(((&raw mut (*((si_arg::__fld_ptr_b(((((args).wrapping_offset((i) as isize))) as *mut si_arg))) as *mut si_buffer)).addr)) as *const *mut core::ffi::c_void)) as *const core::ffi::c_void));
                }
            }
        }
        kfree(((args) as *const core::ffi::c_void));
    }
    kfree((((*(cb_txn)).u_args) as *const core::ffi::c_void));
    kfree(((cb_txn) as *const core::ffi::c_void));
}

// source line 735
unsafe extern "C" fn queue_txn(mut si: *mut server_info, mut cb_txn: *mut cb_txn) -> i32 {
    let mut dead: i32 = 0 as i32;
    mutex_lock((((&raw mut (si_mutex))) as *mut mutex));
    dead = (*(si)).dead;
    if (!((dead) != 0)) {
        list_add((((&raw mut (*(cb_txn)).node)) as *mut list_head), (((&raw mut (*(si)).cb_tx_list)) as *mut list_head));
        (*(cb_txn)).processing = (((1 as i32)) as u32);
    }
    mutex_unlock((((&raw mut (si_mutex))) as *mut mutex));
    return dead;
}

// source line 750
unsafe extern "C" fn dequeue_txn_locked(mut cb_txn: *mut cb_txn) {
    list_del_init((((&raw mut (*(cb_txn)).node)) as *mut list_head));
}

// source line 755
unsafe extern "C" fn dequeue_txn_by_id(mut si: *mut server_info, mut id: u32) -> *mut cb_txn {
    let mut t: *mut cb_txn = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cb_txn);
    '__lbl_found: {
        mutex_lock((((&raw mut (si_mutex))) as *mut mutex));
        {
            t = { {
}
((((((((*((((&raw mut (*(si)).cb_tx_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cb_txn) };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut cb_txn = { {
}
(((((((((*(t)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cb_txn) }; t = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(t)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(si)).cb_tx_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                if (((*(t)).context_id) == (id)) {
                    dequeue_txn_locked(t);
                    break '__lbl_found;
                }
            }
        }
        t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cb_txn);
    } // label: found
    mutex_unlock((((&raw mut (si_mutex))) as *mut mutex));
    return t;
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut cb_txn)
}

// source line 775
unsafe extern "C" fn set_txn_state_locked(mut cb_txn: *mut cb_txn, mut state: u32) -> i32 {
    if ((state) == ((((2 as i32)) as u32))) {
        if (((*(cb_txn)).processing) != ((((1 as i32)) as u32))) {
            return ((1 as i32)).wrapping_neg();
        }
    } else {
        if ((state) == ((((3 as i32)) as u32))) {
            if (((*(cb_txn)).processing) != ((((2 as i32)) as u32))) {
                return ((1 as i32)).wrapping_neg();
            }
        } else {
            if ((state) == ((((4 as i32)) as u32))) {
                if (((((*(cb_txn)).processing) != ((((1 as i32)) as u32)))) && ((((*(cb_txn)).processing) != ((((2 as i32)) as u32))))) {
                    return ((1 as i32)).wrapping_neg();
                }
            } else {
                return ((1 as i32)).wrapping_neg();
            }
        }
    }
    (*(cb_txn)).processing = state;
    return (0 as i32);
}

// source line 806
unsafe extern "C" fn get_txn_for_state_transition_locked(mut si: *mut server_info, mut id: u32, mut state: u32) -> *mut cb_txn {
    let mut t: *mut cb_txn = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cb_txn);
    let mut cb_txn: *mut cb_txn = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cb_txn);
    {
        t = { {
}
((((((((*((((&raw mut (*(si)).cb_tx_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cb_txn) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut cb_txn = { {
}
(((((((((*(t)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cb_txn) }; t = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(t)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(si)).cb_tx_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((((id) != ((0 as u32)))) && ((((*(t)).context_id) != (id)))) {
                continue '__kf_loop_1;
            }
            if ((state) == ((((2 as i32)) as u32))) {
                if (((*(t)).processing) == ((((1 as i32)) as u32))) {
                    cb_txn = t;
                    break '__kf_loop_1;
                }
            } else {
                if ((state) == ((((3 as i32)) as u32))) {
                    if (((*(t)).processing) == ((((2 as i32)) as u32))) {
                        cb_txn = t;
                        break '__kf_loop_1;
                    }
                } else {
                    { {
}
_printk(((b"\x013smcinvoke: %s: invalid state transition %d\n\0".as_ptr()) as *const u8), ((b"get_txn_for_state_transition_locked\0".as_ptr()) as *const u8), state) };
                    break '__kf_loop_1;
                }
            }
        }
    }
    if ((!(cb_txn).is_null()) && ((!((kref_get_unless_zero((((&raw mut (*(cb_txn)).refcount)) as *mut kref))) != 0)))) {
        cb_txn = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cb_txn);
    }
    return cb_txn;
}

// source line 852
unsafe extern "C" fn get_txn_for_state_transition(mut si: *mut server_info, mut context_id: u32, mut state: u32) -> *mut cb_txn {
    let mut cb_txn: *mut cb_txn = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cb_txn);
    mutex_lock((((&raw mut (si_mutex))) as *mut mutex));
    cb_txn = get_txn_for_state_transition_locked(si, context_id, state);
    mutex_unlock((((&raw mut (si_mutex))) as *mut mutex));
    return cb_txn;
}

// source line 864
unsafe extern "C" fn set_txn_state(mut cb_txn: *mut cb_txn, mut state: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    mutex_lock((((&raw mut (si_mutex))) as *mut mutex));
    ret = set_txn_state_locked(cb_txn, state);
    mutex_unlock((((&raw mut (si_mutex))) as *mut mutex));
    return ret;
}

// source line 875
unsafe extern "C" fn __release_txn(mut refcount: *mut kref) {
    let mut cb_txn: *mut cb_txn = { {
}
(((((((refcount) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cb_txn) };
    txn_free(cb_txn);
}

// source line 882
unsafe extern "C" fn put_txn(mut cb_txn: *mut cb_txn) {
    kref_put((((&raw mut (*(cb_txn)).refcount)) as *mut kref), Some(__release_txn));
}

// source line 887
unsafe extern "C" fn dequeue_and_put_txn(mut cb_txn: *mut cb_txn) {
    mutex_lock((((&raw mut (si_mutex))) as *mut mutex));
    if (((*(cb_txn)).processing) != ((0 as u32))) {
        dequeue_txn_locked(cb_txn);
    }
    mutex_unlock((((&raw mut (si_mutex))) as *mut mutex));
    put_txn(cb_txn);
}

// source line 900
unsafe extern "C" fn wait_for_pending_txn(mut si: *mut server_info, mut cb_txn: *mut *mut cb_txn) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut t: *mut cb_txn = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cb_txn);
    let mut wait: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    wait = { let mut __init: wait_queue_entry = core::mem::zeroed();
__init.private = ((get_current()) as *mut core::ffi::c_void);
__init.func = Some(woken_wake_function);
__init.entry.next = (((&raw mut (wait).entry)) as *mut list_head);
__init.entry.prev = (((&raw mut (wait).entry)) as *mut list_head);
__init };
    add_wait_queue((((&raw mut (*(si)).Q)) as *mut wait_queue_head), (((&raw mut (wait))) as *mut wait_queue_entry));
    '__kf_loop_1: while ((1 as i32)) != 0 {
        if (signal_pending(get_current())) != 0 {
            ret = ((512 as i32)).wrapping_neg();
            break '__kf_loop_1;
        }
        mutex_lock((((&raw mut (si_mutex))) as *mut mutex));
        t = get_txn_for_state_transition_locked(si, (0 as u32), (((2 as i32)) as u32));
        if !(t).is_null() {
            set_txn_state_locked(t, (((2 as i32)) as u32));
            mutex_unlock((((&raw mut (si_mutex))) as *mut mutex));
            break '__kf_loop_1;
        }
        mutex_unlock((((&raw mut (si_mutex))) as *mut mutex));
        wait_woken((((&raw mut (wait))) as *mut wait_queue_entry), (((1 as i32)) as u32), (((9223372036854775807 as u64)) as i64));
    }
    remove_wait_queue((((&raw mut (*(si)).Q)) as *mut wait_queue_head), (((&raw mut (wait))) as *mut wait_queue_entry));
    (*(cb_txn)) = t;
    return ret;
}

// source line 948
unsafe extern "C" fn dispatcher_marshal_in(mut args: *mut si_arg) -> *mut si_arg {
    let mut cb_txn_args: *mut si_arg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut si_arg);
    let mut i: i32 = 0 as i32;
    let mut nargs: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_failed: {
        nargs = size_of_arg(args);
        cb_txn_args = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof(((((nargs).wrapping_add((1 as i32)))) as u64), (24u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof(((((nargs).wrapping_add((1 as i32)))) as u64), (24u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut si_arg);
        if (!(!(cb_txn_args).is_null())) {
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut si_arg);
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (nargs))) { break '__kf_loop_1; }
                ((*(cb_txn_args).wrapping_offset((i) as isize))).r#type = ((*(args).wrapping_offset((i) as isize))).r#type;
                if ((((*(args).wrapping_offset((i) as isize))).r#type) == ((((1 as i32)) as u32))) {
                    core::ptr::write_unaligned(((&raw mut (*((si_arg::__fld_ptr_b(((((cb_txn_args).wrapping_offset((i) as isize))) as *mut si_arg))) as *mut si_buffer)).addr)) as *mut *mut core::ffi::c_void, { { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof(core::ptr::read_unaligned(((&raw mut (*((si_arg::__fld_ptr_b(((((args).wrapping_offset((i) as isize))) as *mut si_arg))) as *mut si_buffer)).size)) as *const u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof(core::ptr::read_unaligned(((&raw mut (*((si_arg::__fld_ptr_b(((((args).wrapping_offset((i) as isize))) as *mut si_arg))) as *mut si_buffer)).size)) as *const u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } });
                    if (!(!(core::ptr::read_unaligned(((&raw mut (*((si_arg::__fld_ptr_b(((((cb_txn_args).wrapping_offset((i) as isize))) as *mut si_arg))) as *mut si_buffer)).addr)) as *const *mut core::ffi::c_void)).is_null())) {
                        break '__lbl_failed;
                    }
                    core::ptr::write_unaligned(((&raw mut (*((si_arg::__fld_ptr_b(((((cb_txn_args).wrapping_offset((i) as isize))) as *mut si_arg))) as *mut si_buffer)).size)) as *mut u64, core::ptr::read_unaligned(((&raw mut (*((si_arg::__fld_ptr_b(((((args).wrapping_offset((i) as isize))) as *mut si_arg))) as *mut si_buffer)).size)) as *const u64));
                    memcpy(core::ptr::read_unaligned(((&raw mut (*((si_arg::__fld_ptr_b(((((cb_txn_args).wrapping_offset((i) as isize))) as *mut si_arg))) as *mut si_buffer)).addr)) as *const *mut core::ffi::c_void), ((core::ptr::read_unaligned(((&raw mut (*((si_arg::__fld_ptr_b(((((args).wrapping_offset((i) as isize))) as *mut si_arg))) as *mut si_buffer)).addr)) as *const *mut core::ffi::c_void)) as *const core::ffi::c_void), core::ptr::read_unaligned(((&raw mut (*((si_arg::__fld_ptr_b(((((args).wrapping_offset((i) as isize))) as *mut si_arg))) as *mut si_buffer)).size)) as *const u64));
                } else {
                    if ((((*(args).wrapping_offset((i) as isize))).r#type) == ((((2 as i32)) as u32))) {
                        core::ptr::write_unaligned(((&raw mut (*((si_arg::__fld_ptr_b(((((cb_txn_args).wrapping_offset((i) as isize))) as *mut si_arg))) as *mut si_buffer)).addr)) as *mut *mut core::ffi::c_void, { { let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__3 = _kzalloc_noprof(core::ptr::read_unaligned(((&raw mut (*((si_arg::__fld_ptr_b(((((args).wrapping_offset((i) as isize))) as *mut si_arg))) as *mut si_buffer)).size)) as *const u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__3 = _kzalloc_noprof(core::ptr::read_unaligned(((&raw mut (*((si_arg::__fld_ptr_b(((((args).wrapping_offset((i) as isize))) as *mut si_arg))) as *mut si_buffer)).size)) as *const u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__3 } });
                        if (!(!(core::ptr::read_unaligned(((&raw mut (*((si_arg::__fld_ptr_b(((((cb_txn_args).wrapping_offset((i) as isize))) as *mut si_arg))) as *mut si_buffer)).addr)) as *const *mut core::ffi::c_void)).is_null())) {
                            break '__lbl_failed;
                        }
                        core::ptr::write_unaligned(((&raw mut (*((si_arg::__fld_ptr_b(((((cb_txn_args).wrapping_offset((i) as isize))) as *mut si_arg))) as *mut si_buffer)).size)) as *mut u64, core::ptr::read_unaligned(((&raw mut (*((si_arg::__fld_ptr_b(((((args).wrapping_offset((i) as isize))) as *mut si_arg))) as *mut si_buffer)).size)) as *const u64));
                    } else {
                        ((*(cb_txn_args).wrapping_offset((i) as isize))).o = ((*(args).wrapping_offset((i) as isize))).o;
                    }
                }
            }
        }
        return cb_txn_args;
    } // label: failed
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (nargs))) { break '__kf_loop_2; }
            if ((((((*(cb_txn_args).wrapping_offset((i) as isize))).r#type) == ((((1 as i32)) as u32)))) || (((((*(cb_txn_args).wrapping_offset((i) as isize))).r#type) == ((((2 as i32)) as u32))))) {
                kfree(((core::ptr::read_unaligned(((&raw mut (*((si_arg::__fld_ptr_b(((((cb_txn_args).wrapping_offset((i) as isize))) as *mut si_arg))) as *mut si_buffer)).addr)) as *const *mut core::ffi::c_void)) as *const core::ffi::c_void));
            }
        }
    }
    kfree(((cb_txn_args) as *const core::ffi::c_void));
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut si_arg);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut si_arg)
}

// source line 995
unsafe extern "C" fn dispatcher_marshal_out(mut cb_txn_args: *mut si_arg, mut args: *mut si_arg) {
    let mut i: i32 = 0 as i32;
    let mut nargs: i32 = size_of_arg(args);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (nargs))) { break '__kf_loop_1; }
            if ((((*(args).wrapping_offset((i) as isize))).r#type) == ((((2 as i32)) as u32))) {
                core::ptr::write_unaligned(((&raw mut (*((si_arg::__fld_ptr_b(((((args).wrapping_offset((i) as isize))) as *mut si_arg))) as *mut si_buffer)).size)) as *mut u64, core::ptr::read_unaligned(((&raw mut (*((si_arg::__fld_ptr_b(((((cb_txn_args).wrapping_offset((i) as isize))) as *mut si_arg))) as *mut si_buffer)).size)) as *const u64));
                memcpy(core::ptr::read_unaligned(((&raw mut (*((si_arg::__fld_ptr_b(((((args).wrapping_offset((i) as isize))) as *mut si_arg))) as *mut si_buffer)).addr)) as *const *mut core::ffi::c_void), ((core::ptr::read_unaligned(((&raw mut (*((si_arg::__fld_ptr_b(((((cb_txn_args).wrapping_offset((i) as isize))) as *mut si_arg))) as *mut si_buffer)).addr)) as *const *mut core::ffi::c_void)) as *const core::ffi::c_void), core::ptr::read_unaligned(((&raw mut (*((si_arg::__fld_ptr_b(((((cb_txn_args).wrapping_offset((i) as isize))) as *mut si_arg))) as *mut si_buffer)).size)) as *const u64));
            } else {
                if ((((*(args).wrapping_offset((i) as isize))).r#type) == ((((4 as i32)) as u32))) {
                    ((*(args).wrapping_offset((i) as isize))).o = ((*(cb_txn_args).wrapping_offset((i) as isize))).o;
                }
            }
        }
    }
}

// source line 1010
unsafe extern "C" fn cbo_dispatch(mut context_id: u32, mut object: *mut si_object, mut op: u64, mut args: *mut si_arg) -> i32 {
    let mut cb_txn: *mut cb_txn = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cb_txn);
    let mut cb_object: *mut cb_object = { {
}
(((((((object) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cb_object) };
    let mut errno: i32 = 0 as i32;
    let mut nargs: i32 = size_of_arg(args);
    cb_txn = txn_alloc(nargs);
    if __kforge_is_err(((cb_txn) as *const core::ffi::c_void)) {
        return ((__kforge_ptr_err(((cb_txn) as *const core::ffi::c_void))) as i32);
    }
    (*(cb_txn)).context_id = context_id;
    (*(cb_txn)).op = op;
    (*(cb_txn)).u_handle = (*(cb_object)).u_handle;
    (*(cb_txn)).args = dispatcher_marshal_in(args);
    if (!(!((*(cb_txn)).args).is_null())) {
        put_txn(cb_txn);
        return ((22 as i32)).wrapping_neg();
    }
    (0 as i32);
    if (queue_txn((*(cb_object)).si, cb_txn)) != 0 {
        put_txn(cb_txn);
        return ((22 as i32)).wrapping_neg();
    }
    __wake_up((((&raw mut (*((*(cb_object)).si)).Q)) as *mut wait_queue_head), (((1 as i32)) as u32), (0 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if ((context_id) == ((0 as u32))) {
        return (0 as i32);
    }
    wait_for_completion_state((((&raw mut (*(cb_txn)).completion)) as *mut completion), (((8450 as i32)) as u32));
    errno = (if (set_txn_state(cb_txn, (((4 as i32)) as u32))) != 0 { (*(cb_txn)).errno } else { ((512 as i32)).wrapping_neg() });
    (0 as i32);
    if (!((errno) != 0)) {
        dispatcher_marshal_out((*(cb_txn)).args, args);
    } else {
        dequeue_and_put_txn(cb_txn);
    }
    return errno;
}

// source line 1078
unsafe extern "C" fn cbo_notify(mut context_id: u32, mut object: *mut si_object, mut status: i32) {
    let mut cb_txn: *mut cb_txn = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cb_txn);
    cb_txn = dequeue_txn_by_id((*({ {
}
(((((((object) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cb_object) })).si, context_id);
    if !(cb_txn).is_null() {
        let mut i: i32 = 0 as i32;
        let mut u: *mut si_arg = (*(cb_txn)).args;
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !((((*(u).wrapping_offset((i) as isize))).r#type) != 0) { break '__kf_loop_1; }
                match ((((*(u).wrapping_offset((i) as isize))).r#type) as i128) {
                    4 => '__kf_sw_2: {
                        if (((status) != 0) && (((typeof_si_object(((*(u).wrapping_offset((i) as isize))).o)) != ((((1 as i32)) as u32))))) {
                            put_si_object(((*(u).wrapping_offset((i) as isize))).o);
                        }
                        put_si_object(((*(u).wrapping_offset((i) as isize))).o);
                        break '__kf_sw_2;
                    },
                    _ => '__kf_sw_2: {
                        break '__kf_sw_2;
                    },
                }
            }
        }
        put_txn(cb_txn);
    }
}

// source line 1120
unsafe extern "C" fn cbo_release(mut object: *mut si_object) {
    let mut cb_object: *mut cb_object = { {
}
(((((((object) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cb_object) };
    if ((*(cb_object)).notify_on_release) != 0 {
        static mut args: [si_arg; 1] = unsafe { { let mut __init: [si_arg; 1] = core::mem::zeroed();
__init[0].r#type = (0 as u32);
__init } };
        cbo_dispatch((0 as u32), object, (((65535 as u32)) as u64), (((&raw mut (args))) as *mut si_arg));
    }
    kref_put((((&raw mut (*((*(cb_object)).si)).refcount)) as *mut kref), Some(____destroy_server_info));
    kfree(((cb_object) as *const core::ffi::c_void));
}

// source line 1137
unsafe extern "C" fn mem_object_release(mut private: *mut core::ffi::c_void) {
    let mut cb_x: *mut cb_object = ((private) as *mut cb_object);
    if !(cb_x).is_null() {
        (0 as i32);
        cbo_release((((&raw mut (*(cb_x)).object)) as *mut si_object));
    } else {
        { {
}
_printk(((b"\x013smcinvoke: %s: memory leak detected!\n\0".as_ptr()) as *const u8), ((b"mem_object_release\0".as_ptr()) as *const u8)) };
    }
}

// source line 1177
unsafe extern "C" fn process_accept_req(mut si: *mut server_info, mut accept: *mut smcinvoke_accept) -> i64 {
    let mut cb_txn: *mut cb_txn = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cb_txn);
    let mut i: i32 = 0 as i32;
    let mut errno: i32 = 0 as i32;
    let mut u: *mut si_arg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut si_arg);
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                if (((((*(accept)).argsize) as u64)) != ((24u64))) {
                    return ((((22 as i32)).wrapping_neg()) as i64);
                }
                if ((*(accept)).has_resp) != 0 {
                    errno = (0 as i32);
                    (0 as i32);
                    if (!(((*(accept)).txn_id) != 0)) {
                        __kforge_lbl = 1; continue '__kforge_sm;
                    }
                    cb_txn = get_txn_for_state_transition(si, (((*(accept)).txn_id) as u32), (((3 as i32)) as u32));
                    if (!(!(cb_txn).is_null())) {
                        __kforge_lbl = 1; continue '__kforge_sm;
                    }
                    errno = (*(accept)).result;
                    if (!((errno) != 0)) {
                        if (copy_from_user((((*(cb_txn)).u_args) as *mut core::ffi::c_void), (((((*(accept)).buf_addr) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (*(cb_txn)).u_args_sz)) != 0 {
                            errno = ((14 as i32)).wrapping_neg();
                        } else {
                            if (marshal_out_cb_req((*(cb_txn)).args, (*(cb_txn)).u_args)) != 0 {
                                errno = ((22 as i32)).wrapping_neg();
                            }
                        }
                    }
                    (*(cb_txn)).errno = errno;
                    if (set_txn_state(cb_txn, (((3 as i32)) as u32))) != 0 {
                        if (!((errno) != 0)) {
                            u = (*(cb_txn)).args;
                            {
                                i = (0 as i32);
                                let mut __kf_first_1: bool = true;
                                '__kf_loop_1: loop {
                                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                    if !((((*(u).wrapping_offset((i) as isize))).r#type) != 0) { break '__kf_loop_1; }
                                    if ((((*(u).wrapping_offset((i) as isize))).r#type) != ((((4 as i32)) as u32))) {
                                        continue '__kf_loop_1;
                                    }
                                    if (is_cb_object(((*(u).wrapping_offset((i) as isize))).o)) != 0 {
                                        (*({ {
}
(((((((((*(u).wrapping_offset((i) as isize))).o) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cb_object) })).notify_on_release = (0 as i32);
                                    }
                                    if ((typeof_si_object(((*(u).wrapping_offset((i) as isize))).o)) != ((((1 as i32)) as u32))) {
                                        put_si_object(((*(u).wrapping_offset((i) as isize))).o);
                                    }
                                    put_si_object(((*(u).wrapping_offset((i) as isize))).o);
                                }
                            }
                        }
                    } else {
                        complete((((&raw mut (*(cb_txn)).completion)) as *mut completion));
                    }
                    put_txn(cb_txn);
                    if (((errno) != 0) && ((!(((*(accept)).result) != 0)))) {
                        __kforge_lbl = 1; continue '__kforge_sm;
                    }
                }
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: wait_on_request
            1 => {
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: __kf_dbody_0
            2 => {
                if (wait_for_pending_txn(si, (((&raw mut (cb_txn))) as *mut *mut cb_txn))) != 0 {
                    (0 as i32);
                    return ((((512 as i32)).wrapping_neg()) as i64);
                }
                (*(accept)).cbobj_id = (*(cb_txn)).u_handle;
                (*(accept)).op = (((*(cb_txn)).op) as u32);
                (*(accept)).txn_id = (((*(cb_txn)).context_id) as u64);
                if (marshal_in_cb_req((*(cb_txn)).u_args, (((((((((*(accept)).buf_addr).wrapping_add((*(cb_txn)).u_args_sz))).wrapping_add((7 as u64)))) & ((!((7 as u64)))))) as *mut core::ffi::c_void), (((&raw mut (*(accept)).counts)) as *mut u32), (*(cb_txn)).args, si)) != 0 {
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                (0 as i32);
                if (copy_to_user((((*(accept)).buf_addr) as *mut core::ffi::c_void), (((*(cb_txn)).u_args) as *const core::ffi::c_void), (*(cb_txn)).u_args_sz)) != 0 {
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                __kforge_lbl = 5; continue '__kforge_sm;
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: out_failed
            3 => {
                if (!(((*(accept)).txn_id) != 0)) {
                    dequeue_and_put_txn(cb_txn);
                } else {
                    complete((((&raw mut (*(cb_txn)).completion)) as *mut completion));
                }
                put_txn(cb_txn);
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: __kf_dcond_0
            4 => {
                if ((1 as i32)) != 0 {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                __kforge_lbl = 5;
                continue '__kforge_sm;
            }
            // label: __kf_dend_0
            5 => {
                if (!(((*(accept)).txn_id) != 0)) {
                    dequeue_and_put_txn(cb_txn);
                }
                put_txn(cb_txn);
                return (0 as i64);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i64
}

// source line 1318
unsafe extern "C" fn server_ioctl(mut filp: *mut file, mut cmd: u32, mut arg: u64) -> i64 {
    let mut ret: i64 = 0 as i64;
    let mut si: *mut server_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut server_info);
    let mut accept: smcinvoke_accept = core::mem::zeroed::<smcinvoke_accept>();
    let mut a: *mut smcinvoke_accept = (core::ptr::null_mut::<core::ffi::c_void>() as *mut smcinvoke_accept);
    let mut __pu_err: i32 = 0 as i32;
    let mut __p: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rpu_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rpu_val: u32 = 0 as u32;
    let mut __pu_val: u32 = 0 as u32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                si = (((*(filp)).private_data) as *mut server_info);
                match ((cmd) as i128) {
                    3224934402 => '__kf_sw_1: {
                        {
                            if ((((((((cmd) >> (((16 as i32)) as u32))) & ((((16383 as i32)) as u32)))) as u64)) != ((56u64))) {
                                return ((((22 as i32)).wrapping_neg()) as i64);
                            }
                            if (copy_from_user((((((&raw mut (accept))) as *mut smcinvoke_accept)) as *mut core::ffi::c_void), ((((arg) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (56u64))) != 0 {
                                return ((((14 as i32)).wrapping_neg()) as i64);
                            }
                            ret = process_accept_req(si, (((&raw mut (accept))) as *mut smcinvoke_accept));
                            if ((ret) == (((((512 as i32)).wrapping_neg()) as i64))) {
                                a = ((arg) as *mut smcinvoke_accept);
                                if ({ let mut __pu_err: i32 = 0 as i32;
let mut __p: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rpu_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rpu_val: u32 = 0 as u32;
let mut __pu_val: u32 = 0 as u32;
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__pu_err = (0 as i32);
{
}
__p = (((&raw mut (*(a)).has_resp)) as *mut u32);
might_fault();
if (!((access_ok(((__p) as *const core::ffi::c_void), (4u64))) != 0)) {
    __kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
__p = ((__uaccess_mask_ptr(((__p) as *const core::ffi::c_void))) as *mut u32);
{
}
__rpu_ptr = __p;
__rpu_val = (0 as u32);
(0 as i32);
uaccess_ttbr0_enable();
{
    __pu_val = __rpu_val;
    {
        match __kabi_asm_goto_smcinvoke_dlkm_smci_1(__pu_val, ((__rpu_ptr) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
}
uaccess_ttbr0_disable();
__kforge_lbl_1 = 2; continue '__kforge_sm_1;
__kforge_lbl_1 = 1; continue '__kforge_sm_1;
}
1 => {
uaccess_ttbr0_disable();
__kforge_lbl_1 = 4; continue '__kforge_sm_1;
__kforge_lbl_1 = 2; continue '__kforge_sm_1;
}
2 => {
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
__kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
3 => {
__kforge_lbl_1 = 4; continue '__kforge_sm_1;
}
4 => {
__pu_err = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__pu_err }) != 0 {
                                    return ((((14 as i32)).wrapping_neg()) as i64);
                                }
                            } else {
                                if (!((ret) != 0)) {
                                    (accept).has_resp = (0 as u32);
                                    if (copy_to_user(((arg) as *mut core::ffi::c_void), (((((&raw mut (accept))) as *mut smcinvoke_accept)) as *const core::ffi::c_void), (56u64))) != 0 {
                                        return ((((14 as i32)).wrapping_neg()) as i64);
                                    }
                                }
                            }
                            break '__kf_sw_1;
                        }
                    },
                    _ => '__kf_sw_1: {
                        ret = ((((515 as i32)).wrapping_neg()) as i64);
                        break '__kf_sw_1;
                    },
                }
                return ret;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i64
}

// source line 1375
unsafe extern "C" fn server_release(mut nodp: *mut inode, mut filp: *mut file) -> i32 {
    let mut cb_txn: *mut cb_txn = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cb_txn);
    let mut t: *mut cb_txn = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cb_txn);
    let mut si: *mut server_info = (((*(filp)).private_data) as *mut server_info);
    mutex_lock((((&raw mut (si_mutex))) as *mut mutex));
    (*(si)).dead = (1 as i32);
    {
        { { let __v: *mut cb_txn = { {
}
((((((((*((((&raw mut (*(si)).cb_tx_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cb_txn) }; cb_txn = __v; __v }; { let __v: *mut cb_txn = { {
}
(((((((((*(cb_txn)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cb_txn) }; t = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut cb_txn = t; cb_txn = __v; __v }; { let __v: *mut cb_txn = { {
}
(((((((((*(t)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cb_txn) }; t = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(cb_txn)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(si)).cb_tx_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((((*(cb_txn)).processing) == ((((1 as i32)) as u32)))) || ((((*(cb_txn)).processing) == ((((2 as i32)) as u32))))) {
                if (!(((*(cb_txn)).context_id) != 0)) {
                    if (((*(cb_txn)).processing) == ((((1 as i32)) as u32))) {
                        dequeue_txn_locked(cb_txn);
                        txn_free(cb_txn);
                    }
                } else {
                    complete((((&raw mut (*(cb_txn)).completion)) as *mut completion));
                }
            }
        }
    }
    mutex_unlock((((&raw mut (si_mutex))) as *mut mutex));
    { {
}
_printk(((b"\x016smcinvoke: %s: %s server terminated (refs: %u).\n\0".as_ptr()) as *const u8), ((b"server_release\0".as_ptr()) as *const u8), (((&raw mut (*(si)).comm)) as *mut u8), kref_read((((((&raw mut (*(si)).refcount)) as *mut kref)) as *const kref))) };
    kref_put((((&raw mut (*(si)).refcount)) as *mut kref), Some(____destroy_server_info));
    return (0 as i32);
}

// source line 1428
unsafe extern "C" fn process_invoke_req(mut filp: *mut file, mut cmd: u32, mut arg: u64) -> i64 {
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut object: *mut si_object = (core::ptr::null_mut::<core::ffi::c_void>() as *mut si_object);
    let mut u_req: smcinvoke_cmd_req = core::mem::zeroed::<smcinvoke_cmd_req>();
    let mut u_args: *mut smcinvoke_arg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut smcinvoke_arg);
    let mut u_args_nr: i32 = 0 as i32;
    let mut u: *mut si_arg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut si_arg);
    let mut oic: *mut si_object_invoke_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut si_object_invoke_ctx);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out_failed: {
        object = (((*(filp)).private_data) as *mut si_object);
        u = (core::ptr::null_mut::<core::ffi::c_void>() as *mut si_arg);
        if ((((((((cmd) >> (((16 as i32)) as u32))) & ((((16383 as i32)) as u32)))) as u64)) != ((32u64))) {
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        if (copy_from_user((((((&raw mut (u_req))) as *mut smcinvoke_cmd_req)) as *mut core::ffi::c_void), ((((arg) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (32u64))) != 0 {
            return ((((14 as i32)).wrapping_neg()) as i64);
        }
        if ((typeof_si_object(object)) == ((((8 as i32)) as u32))) {
            if (((((((u_req).op) == ((((4 as i32)) as u32)))) || ((((u_req).op) == ((((8 as i32)) as u32)))))) || ((((u_req).op) == ((((9 as i32)) as u32))))) {
                { {
}
_printk(((b"\x013smcinvoke: %s: invalid rootenv op\n\0".as_ptr()) as *const u8), ((b"process_invoke_req\0".as_ptr()) as *const u8)) };
                return ((((22 as i32)).wrapping_neg()) as i64);
            }
            if (((u_req).op) == ((((5 as i32)) as u32))) {
                if (((u_req).counts) != ((((4352 as i32)) as u32))) {
                    { {
}
_printk(((b"\x013smcinvoke: %s: IClientEnv_OP_registerWithCredentials: incorrect number of arguments.\n\0".as_ptr()) as *const u8), ((b"process_invoke_req\0".as_ptr()) as *const u8)) };
                    return ((((22 as i32)).wrapping_neg()) as i64);
                }
            }
        }
        if (((((u_req).argsize) as u64)) != ((24u64))) {
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        oic = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((1704u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((1704u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut si_object_invoke_ctx);
        if (!(!(oic).is_null())) {
            return ((((12 as i32)).wrapping_neg()) as i64);
        }
        u_args_nr = (((((((((((0 as u64)).wrapping_add((((((u_req).counts) & ((((15 as i32)) as u32)))) as u64)))).wrapping_add((((((((u_req).counts) >> (((4 as i32)) as u32))) & ((((15 as i32)) as u32)))) as u64)))).wrapping_add((((((((u_req).counts) >> (((8 as i32)) as u32))) & ((((15 as i32)) as u32)))) as u64)))).wrapping_add((((((((u_req).counts) >> (((12 as i32)) as u32))) & ((((15 as i32)) as u32)))) as u64)))) as i32);
        u_args = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kmalloc_array_noprof(((u_args_nr) as u64), (((u_req).argsize) as u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kmalloc_array_noprof(((u_args_nr) as u64), (((u_req).argsize) as u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut smcinvoke_arg);
        if (!(!(u_args).is_null())) {
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_out_failed;
        }
        u = (({ { let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__3 = _kmalloc_array_noprof(((((u_args_nr).wrapping_add((1 as i32)))) as u64), (24u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__3 = _kmalloc_array_noprof(((((u_args_nr).wrapping_add((1 as i32)))) as u64), (24u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__3 } }) as *mut si_arg);
        if (!(!(u).is_null())) {
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_out_failed;
        }
        if (copy_from_user(((u_args) as *mut core::ffi::c_void), (((((u_req).args) as *mut core::ffi::c_void)) as *const core::ffi::c_void), ((((((u_args_nr) as u32)).wrapping_mul((u_req).argsize))) as u64))) != 0 {
            ret = ((14 as i32)).wrapping_neg();
            break '__lbl_out_failed;
        }
        if ((typeof_si_object(object)) == ((((8 as i32)) as u32))) {
            if (((u_req).op) == ((((5 as i32)) as u32))) {
                if (((((*(u_args).wrapping_offset(((0 as i32)) as isize))).o).fd) == (((((1 as i32)).wrapping_neg()) as i64))) {
                    { {
}
_printk(((b"\x013smcinvoke: %s: IClientEnv_OP_registerWithCredentials: privileged credential.\n\0".as_ptr()) as *const u8), ((b"process_invoke_req\0".as_ptr()) as *const u8)) };
                    ret = ((22 as i32)).wrapping_neg();
                    break '__lbl_out_failed;
                }
            }
        }
        (0 as i32);
        if (marshal_in_req(u, u_args, (u_req).counts)) != 0 {
            { {
}
_printk(((b"\x013smcinvoke: %s: marshal_in_req failed.\n\0".as_ptr()) as *const u8), ((b"process_invoke_req\0".as_ptr()) as *const u8)) };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_out_failed;
        }
        (u_req).result = (2 as i32);
        { let __lp = ((&raw mut (*(oic)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((8 as i32)) as u32))); *__lp = __nv; __nv };
        ret = si_object_do_invoke(oic, object, (((u_req).op) as u64), u, (((&raw mut (u_req).result)) as *mut i32));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013smcinvoke: %s: si_object_do_invoke failed %d, %d.\n\0".as_ptr()) as *const u8), ((b"process_invoke_req\0".as_ptr()) as *const u8), ret, (u_req).result) };
            if ((u_req).result) != 0 {
                if ((((((ret) == (((22 as i32)).wrapping_neg()))) || (((ret) == (((12 as i32)).wrapping_neg()))))) || (((ret) == (((28 as i32)).wrapping_neg())))) {
                    marshal_in_req_cleanup(u, (0 as i32));
                    {
                        i = (0 as i32);
                        let mut __kf_first_1: bool = true;
                        '__kf_loop_1: loop {
                            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !((((*(u).wrapping_offset((i) as isize))).r#type) != 0) { break '__kf_loop_1; }
                            if ((((((*(u).wrapping_offset((i) as isize))).r#type) == ((((3 as i32)) as u32)))) && (((typeof_si_object(((*(u).wrapping_offset((i) as isize))).o)) != ((((1 as i32)) as u32))))) {
                                put_si_object(((*(u).wrapping_offset((i) as isize))).o);
                            }
                        }
                    }
                    break '__lbl_out_failed;
                }
            }
            marshal_in_req_cleanup(u, (0 as i32));
            break '__lbl_out_failed;
        }
        if (!(((u_req).result) != 0)) {
            if (marshal_out_req(u_args, u)) != 0 {
                { {
}
_printk(((b"\x013smcinvoke: %s: marshal_out_req failed.\n\0".as_ptr()) as *const u8), ((b"process_invoke_req\0".as_ptr()) as *const u8)) };
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_out_failed;
            }
            if (copy_to_user((((u_req).args) as *mut core::ffi::c_void), ((u_args) as *const core::ffi::c_void), ((((((u_args_nr) as u32)).wrapping_mul((u_req).argsize))) as u64))) != 0 {
                ret = ((14 as i32)).wrapping_neg();
                break '__lbl_out_failed;
            }
        } else {
            marshal_in_req_cleanup(u, (1 as i32));
        }
        if (copy_to_user(((arg) as *mut core::ffi::c_void), (((((&raw mut (u_req))) as *mut smcinvoke_cmd_req)) as *const core::ffi::c_void), (32u64))) != 0 {
            ret = ((14 as i32)).wrapping_neg();
            break '__lbl_out_failed;
        }
        (0 as i32);
        ret = (0 as i32);
    } // label: out_failed
    kfree(((u) as *const core::ffi::c_void));
    kfree(((u_args) as *const core::ffi::c_void));
    kfree(((oic) as *const core::ffi::c_void));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013smcinvoke: %s: failed with %d\n\0".as_ptr()) as *const u8), ((b"process_invoke_req\0".as_ptr()) as *const u8), ret) };
    }
    return ((ret) as i64);
    0 as i64
}

// source line 1609
unsafe extern "C" fn qtee_ioctl(mut filp: *mut file, mut cmd: u32, mut arg: u64) -> i64 {
    let mut ret: i64 = 0 as i64;
    match ((cmd) as i128) {
        3223361537 => '__kf_sw_1: {
            ret = process_invoke_req(filp, cmd, arg);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            ret = ((((515 as i32)).wrapping_neg()) as i64);
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 1625
unsafe extern "C" fn qtee_release(mut nodp: *mut inode, mut filp: *mut file) -> i32 {
    let mut object: *mut si_object = (((*(filp)).private_data) as *mut si_object);
    (0 as i32);
    put_si_object(object);
    return (0 as i32);
}

// source line 1647
unsafe extern "C" fn ____destroy_server_info(mut kref: *mut kref) {
    let mut si: *mut server_info = { {
}
(((((((kref) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut server_info) };
    { {
}
_printk(((b"\x016smcinvoke: %s: %s server destroyed.\n\0".as_ptr()) as *const u8), ((b"____destroy_server_info\0".as_ptr()) as *const u8), (((&raw mut (*(si)).comm)) as *mut u8)) };
    kfree(((si) as *const core::ffi::c_void));
}

// source line 1656
unsafe extern "C" fn process_server_req(mut filp: *mut file, mut cmd: u32, mut arg: u64) -> i64 {
    let mut u_handle: i64 = 0 as i64;
    let mut si: *mut server_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut server_info);
    si = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((64u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((64u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut server_info);
    if (!(!(si).is_null())) {
        return ((((12 as i32)).wrapping_neg()) as i64);
    }
    kref_init((((&raw mut (*(si)).refcount)) as *mut kref));
    INIT_LIST_HEAD((((&raw mut (*(si)).cb_tx_list)) as *mut list_head));
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __init_waitqueue_head((((&raw mut (*(si)).Q)) as *mut wait_queue_head), ((b"&si->Q\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    { {
    {
    }
}
{ let mut __dst: *mut u8 = (((&raw mut (*(si)).comm)) as *mut u8);
let mut __src: *const u8 = (((((&raw mut (*(get_current())).comm)) as *mut u8)) as *const u8);
let mut __count: u64 = (16 as u64);
let mut __wrote: i64 = sized_strscpy(__dst, __src, __count);
if ((((__wrote) >= ((0 as i64)))) && (((((__wrote) as u64)) < (__count)))) {
    memset(((((__dst).wrapping_offset((__wrote) as isize)).wrapping_offset(((1 as i32)) as isize)) as *mut core::ffi::c_void), (0 as i32), ((((__count).wrapping_sub(((__wrote) as u64)))).wrapping_sub((((1 as i32)) as u64))));
}
__wrote };
(((&raw mut (*(si)).comm)) as *mut u8) };
    if (!((u_handle_alloc((((((&raw mut (*(si)).comm)) as *mut u8)) as *const u8), (((&raw const (server_fops))) as *const file_operations), ((si) as *mut core::ffi::c_void), (((&raw mut (u_handle))) as *mut i64))) != 0)) {
        return u_handle;
    }
    kfree(((si) as *const core::ffi::c_void));
    return ((((9 as i32)).wrapping_neg()) as i64);
}

// source line 1683
unsafe extern "C" fn root_ioctl(mut filp: *mut file, mut cmd: u32, mut arg: u64) -> i64 {
    let mut ret: i64 = 0 as i64;
    match ((cmd) as i128) {
        3223361537 => '__kf_sw_1: {
            ret = process_invoke_req(filp, cmd, arg);
            break '__kf_sw_1;
        },
        3222312963 => '__kf_sw_1: {
            ret = process_server_req(filp, cmd, arg);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            ret = ((((515 as i32)).wrapping_neg()) as i64);
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 1702
unsafe extern "C" fn root_open(mut nodp: *mut inode, mut filp: *mut file) -> i32 {
    (*(filp)).private_data = (((((1 as i32)) as *mut si_object)) as *mut core::ffi::c_void);
    return (0 as i32);
}

// source line 1723
unsafe extern "C" fn smcinvoke_probe(mut pdev: *mut platform_device) -> i32 {
    let mut ret: i32 = 0 as i32;
    '__lbl_exit_unreg_chrdev_region: {
        '__lbl_exit_destroy_class: {
            '__lbl_exit_destroy_cdev: {
                ret = alloc_chrdev_region((((&raw mut (smcinvoke_device_no))) as *mut u32), (0 as u32), (((1 as i32)) as u32), ((b"smcinvoke\0".as_ptr()) as *const u8));
                if ((ret) < ((0 as i32))) {
                    { {
}
_printk(((b"\x013smcinvoke: %s: alloc_chrdev_region failed %d.\n\0".as_ptr()) as *const u8), ((b"smcinvoke_probe\0".as_ptr()) as *const u8), ret) };
                    return ret;
                }
                driver_class = class_create(((b"smcinvoke\0".as_ptr()) as *const u8));
                if __kforge_is_err(((driver_class) as *const core::ffi::c_void)) {
                    ret = ((__kforge_ptr_err(((driver_class) as *const core::ffi::c_void))) as i32);
                    { {
}
_printk(((b"\x013smcinvoke: %s: class_create failed %d.\n\0".as_ptr()) as *const u8), ((b"smcinvoke_probe\0".as_ptr()) as *const u8), ret) };
                    break '__lbl_exit_unreg_chrdev_region;
                }
                cdev_init((((&raw mut (smcinvoke_cdev))) as *mut cdev), (((&raw const (root_fops))) as *const file_operations));
                (smcinvoke_cdev).owner = (((&raw mut (__this_module))) as *mut module);
                ret = cdev_add((((&raw mut (smcinvoke_cdev))) as *mut cdev), ((((smcinvoke_device_no) >> (((20 as i32)) as u32))) << (((20 as i32)) as u32)), (((1 as i32)) as u32));
                if ((ret) < ((0 as i32))) {
                    { {
}
_printk(((b"\x013smcinvoke: %s: cdev_add failed %d.\n\0".as_ptr()) as *const u8), ((b"smcinvoke_probe\0".as_ptr()) as *const u8), ret) };
                    break '__lbl_exit_destroy_class;
                }
                smci_dev = device_create(((driver_class) as *const class), (core::ptr::null_mut::<core::ffi::c_void>() as *mut device), smcinvoke_device_no, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), ((b"smcinvoke\0".as_ptr()) as *const u8));
                if __kforge_is_err(((smci_dev) as *const core::ffi::c_void)) {
                    ret = ((__kforge_ptr_err(((smci_dev) as *const core::ffi::c_void))) as i32);
                    { {
}
_printk(((b"\x013smcinvoke: %s: device_create failed %d.\n\0".as_ptr()) as *const u8), ((b"smcinvoke_probe\0".as_ptr()) as *const u8), ret) };
                    break '__lbl_exit_destroy_cdev;
                }
                ret = get_qseecom_kernel_fun_ops();
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013smcinvoke: %s: failed to get qseecom kernel func ops %d\n\0".as_ptr()) as *const u8), ((b"smcinvoke_probe\0".as_ptr()) as *const u8), ret) };
                }
                return (0 as i32);
            } // label: exit_destroy_cdev
            cdev_del((((&raw mut (smcinvoke_cdev))) as *mut cdev));
        } // label: exit_destroy_class
        class_destroy(((driver_class) as *const class));
    } // label: exit_unreg_chrdev_region
    unregister_chrdev_region(smcinvoke_device_no, (((1 as i32)) as u32));
    return ret;
    0 as i32
}

// source line 37
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn smcinvoke_plat_driver_init() -> i32 {
    return __platform_driver_register((((&raw mut (smcinvoke_plat_driver))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"smcinvoke_dlkm\0".as_ptr()) as *const u8));
}

// source line 45
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn smcinvoke_plat_driver_exit() {
    platform_driver_unregister((((&raw mut (smcinvoke_plat_driver))) as *mut platform_driver));
}

