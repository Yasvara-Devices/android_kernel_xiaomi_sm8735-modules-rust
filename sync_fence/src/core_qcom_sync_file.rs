// ===========================================================================
// LAYER 1: Module Core Logic — qcom_sync_file
// Source: qcom/opensource/mm-drivers/sync_fence/src/qcom_sync_file.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    pub static mut sync_dev: sync_device = unsafe { core::mem::zeroed() };
    pub static dummy_spec_fence_ops: dma_fence_ops = unsafe { { let mut __init: dma_fence_ops = core::mem::zeroed();
__init.get_driver_name = Some(spec_fence_get_name_dummy);
__init.get_timeline_name = Some(spec_fence_get_name_dummy);
__init } };
    #[unsafe(no_mangle)]
    pub static spec_sync_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(spec_sync_open);
__init.release = Some(spec_sync_release);
__init.unlocked_ioctl = Some(spec_sync_ioctl);
__init } };
}
use __globals::sync_dev;
use __globals::dummy_spec_fence_ops;
pub use __globals::spec_sync_fops;

core::arch::global_asm!(".globl init_module\n.set init_module, spec_sync_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, spec_sync_deinit");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_spec_sync_wait_bind_array: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad spec_sync_wait_bind_array ; .previous");

// source line 74
unsafe extern "C" fn spec_fence_get_name_dummy(mut fence: *mut dma_fence) -> *const u8 {
    return ((b"dummy_fence\0".as_ptr()) as *const u8);
}

// source line 84
unsafe extern "C" fn sanitize_fence_array(mut fence: *mut dma_fence_array) -> bool {
    let mut node: *mut fence_array_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fence_array_node);
    let mut ret: i32 = (0 as i32);
    mutex_lock((((&raw mut (sync_dev).l_lock)) as *mut mutex));
    {
        node = { {
}
((((((((*((((&raw mut (sync_dev).fence_array_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fence_array_node) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut fence_array_node = { {
}
(((((((((*(node)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fence_array_node) }; node = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(node)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (sync_dev).fence_array_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(node)).fence_array) == (fence)) {
                ret = (1 as i32);
                break '__kf_loop_1;
            }
        }
    }
    mutex_unlock((((&raw mut (sync_dev).l_lock)) as *mut mutex));
    return (ret) != 0;
}

// source line 101
unsafe extern "C" fn clear_fence_array_tracker(mut force_clear: bool) {
    let mut node: *mut fence_array_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fence_array_node);
    let mut temp: *mut fence_array_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fence_array_node);
    let mut array: *mut dma_fence_array = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence_array);
    let mut fence: *mut dma_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence);
    let mut is_signaled: bool = false;
    mutex_lock((((&raw mut (sync_dev).l_lock)) as *mut mutex));
    {
        { { let __v: *mut fence_array_node = { {
}
((((((((*((((&raw mut (sync_dev).fence_array_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fence_array_node) }; node = __v; __v }; { let __v: *mut fence_array_node = { {
}
(((((((((*(node)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fence_array_node) }; temp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut fence_array_node = temp; node = __v; __v }; { let __v: *mut fence_array_node = { {
}
(((((((((*(temp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fence_array_node) }; temp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(node)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (sync_dev).fence_array_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            array = (*(node)).fence_array;
            fence = (((&raw mut (*(array)).base)) as *mut dma_fence);
            is_signaled = dma_fence_is_signaled(fence);
            if (((((force_clear) as i32)) != 0) && ((!(!((*(array)).fences).is_null())))) {
                (*(array)).num_fences = (0 as u32);
            }
            (0 as i32);
            if (((((((force_clear) as i32)) != 0) && ((!(is_signaled))))) && ((((atomic_dec_and_test((((&raw mut (*(array)).num_pending)) as *mut atomic_t))) as i32)) != 0)) {
                dma_fence_signal(fence);
            }
            if (((((force_clear) as i32)) != 0) || ((((is_signaled) as i32)) != 0)) {
                dma_fence_put(fence);
                list_del((((&raw mut (*(node)).list)) as *mut list_head));
                kfree(((node) as *const core::ffi::c_void));
            }
        }
    }
    mutex_unlock((((&raw mut (sync_dev).l_lock)) as *mut mutex));
}

// source line 132
unsafe extern "C" fn spec_fence_init_locked(mut obj: *mut sync_device, mut name: *const u8) -> *mut sync_device {
    if ((atomic_read((((((&raw mut (*(obj)).device_available)) as *mut atomic_t)) as *const atomic_t))) >= ((2 as i32))) {
        { {
}
_printk(((b"\x013%s: number of device fds are limited to %d, device opened:%d\n\0".as_ptr()) as *const u8), ((b"spec_fence_init_locked\0".as_ptr()) as *const u8), (2 as i32), atomic_read((((((&raw mut (*(obj)).device_available)) as *mut atomic_t)) as *const atomic_t))) };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sync_device);
    } else {
        if (!((atomic_read((((((&raw mut (*(obj)).device_available)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
            memset((((((&raw mut (*(obj)).name)) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((32 as i32)) as u64));
            sized_strscpy((((&raw mut (*(obj)).name)) as *mut u8), name, (32 as u64));
        }
    }
    atomic_inc((((&raw mut (*(obj)).device_available)) as *mut atomic_t));
    return obj;
}

// source line 148
unsafe extern "C" fn spec_sync_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    let mut task_comm: [u8; 16] = core::mem::zeroed::<[u8; 16]>();
    let mut obj: *mut sync_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sync_device);
    let mut ret: i32 = 0 as i32;
    let mut __dst: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut __src: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut __count: u64 = 0 as u64;
    let mut __wrote: i64 = 0 as i64;
    '__lbl_end: {
        obj = (((&raw mut (sync_dev))) as *mut sync_device);
        ret = (0 as i32);
        if (((((!(!(inode).is_null()))) || ((!(!((*(inode)).i_cdev).is_null()))))) || ((!(!(file).is_null())))) {
            { {
}
_printk(((b"\x013%s: NULL pointer passed\n\0".as_ptr()) as *const u8), ((b"spec_sync_open\0".as_ptr()) as *const u8)) };
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (sync_dev).lock)) as *mut mutex));
        { {
    {
    }
}
{ let mut __dst: *mut u8 = (((&raw mut (task_comm))) as *mut u8);
let mut __src: *const u8 = (((((&raw mut (*(get_current())).comm)) as *mut u8)) as *const u8);
let mut __count: u64 = (16 as u64);
let mut __wrote: i64 = sized_strscpy(__dst, __src, __count);
if ((((__wrote) >= ((0 as i64)))) && (((((__wrote) as u64)) < (__count)))) {
    memset(((((__dst).wrapping_offset((__wrote) as isize)).wrapping_offset(((1 as i32)) as isize)) as *mut core::ffi::c_void), (0 as i32), ((((__count).wrapping_sub(((__wrote) as u64)))).wrapping_sub((((1 as i32)) as u64))));
}
__wrote };
(((&raw mut (task_comm))) as *mut u8) };
        obj = spec_fence_init_locked(obj, (((((&raw mut (task_comm))) as *mut u8)) as *const u8));
        if (!(!(obj).is_null())) {
            { {
}
_printk(((b"\x013%s: Spec device exists owner:%s caller:%s\n\0".as_ptr()) as *const u8), ((b"spec_sync_open\0".as_ptr()) as *const u8), (((&raw mut (sync_dev).name)) as *mut u8), (((&raw mut (task_comm))) as *mut u8)) };
            ret = ((17 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        (*(file)).private_data = ((obj) as *mut core::ffi::c_void);
    } // label: end
    mutex_unlock((((&raw mut (sync_dev).lock)) as *mut mutex));
    return ret;
    0 as i32
}

// source line 177
unsafe extern "C" fn spec_sync_release(mut inode: *mut inode, mut file: *mut file) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut obj: *mut sync_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sync_device);
    '__lbl_end: {
        ret = (0 as i32);
        obj = (((*(file)).private_data) as *mut sync_device);
        mutex_lock((((&raw mut (sync_dev).lock)) as *mut mutex));
        if (!((atomic_read((((((&raw mut (*(obj)).device_available)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
            { {
}
_printk(((b"\x013%s: no device to release!!\n\0".as_ptr()) as *const u8), ((b"spec_sync_release\0".as_ptr()) as *const u8)) };
            ret = ((19 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        atomic_dec((((&raw mut (*(obj)).device_available)) as *mut atomic_t));
        if (!((atomic_read((((((&raw mut (*(obj)).device_available)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
            clear_fence_array_tracker(((1 as i32)) != 0);
        }
    } // label: end
    mutex_unlock((((&raw mut (sync_dev).lock)) as *mut mutex));
    return ret;
    0 as i32
}

// source line 200
unsafe extern "C" fn spec_sync_ioctl_get_ver(mut obj: *mut sync_device, mut arg: u64) -> i32 {
    let mut version: u32 = (*(obj)).version;
    if (copy_to_user(((arg) as *mut core::ffi::c_void), (((((&raw mut (version))) as *mut u32)) as *const core::ffi::c_void), (4u64))) != 0 {
        return ((14 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 210
unsafe extern "C" fn spec_sync_create_array(mut f: *mut fence_create_data) -> i32 {
    let mut fd: i32 = 0 as i32;
    let mut sync_file: *mut sync_file = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sync_file);
    let mut fence_array: *mut dma_fence_array = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence_array);
    let mut node: *mut fence_array_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fence_array_node);
    let mut fences: *mut *mut dma_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut dma_fence);
    let mut dummy_fence_p: *mut dummy_spec_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dummy_spec_fence);
    let mut signal_any: bool = false;
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_error_args: {
        '__lbl_err: {
            fd = get_unused_fd_flags((((524288 as i32)) as u32));
            dummy_fence_p = (sync_dev).dummy_fence;
            ret = (0 as i32);
            if ((fd) < ((0 as i32))) {
                { {
}
_printk(((b"\x013%s: failed to get_unused_fd_flags\n\0".as_ptr()) as *const u8), ((b"spec_sync_create_array\0".as_ptr()) as *const u8)) };
                return fd;
            }
            if (((((*(f)).num_fences) < ((((1 as i32)) as u32)))) || ((((*(f)).num_fences) > ((((32 as i32)) as u32))))) {
                { {
}
_printk(((b"\x013%s: invalid arguments num_fences:%d\n\0".as_ptr()) as *const u8), ((b"spec_sync_create_array\0".as_ptr()) as *const u8), (*(f)).num_fences) };
                ret = ((34 as i32)).wrapping_neg();
                break '__lbl_error_args;
            }
            fences = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof((((*(f)).num_fences) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof((((*(f)).num_fences) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut *mut dma_fence);
            if (!(!(fences).is_null())) {
                ret = ((12 as i32)).wrapping_neg();
                break '__lbl_error_args;
            }
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < ((*(f)).num_fences))) { break '__kf_loop_1; }
                    (*(fences).wrapping_offset((i) as isize)) = (((&raw mut (*(dummy_fence_p)).fence)) as *mut dma_fence);
                    dma_fence_get((((&raw mut (*(dummy_fence_p)).fence)) as *mut dma_fence));
                }
            }
            signal_any = ((if ((((*(f)).flags) & ((((2 as i32)) as u32)))) != 0 { (0 as i32) } else { (1 as i32) })) != 0;
            fence_array = dma_fence_array_create((((*(f)).num_fences) as i32), fences, dma_fence_context_alloc((((1 as i32)) as u32)), (0 as u32));
            if (!(!(fence_array).is_null())) {
                {
                    i = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as u32)) < ((*(f)).num_fences))) { break '__kf_loop_2; }
                        dma_fence_put((((&raw mut (*(dummy_fence_p)).fence)) as *mut dma_fence));
                    }
                }
                kfree(((fences) as *const core::ffi::c_void));
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_error_args;
            }
            set_bit((((5 as i32)) as i64), (((((&raw mut ((*(fence_array)).base).flags)) as *mut u64)) as *mut u64));
            set_bit((((16 as i32)) as i64), (((((&raw mut ((*(fence_array)).base).flags)) as *mut u64)) as *mut u64));
            sync_file = sync_file_create((((&raw mut (*(fence_array)).base)) as *mut dma_fence));
            if (!(!(sync_file).is_null())) {
                { {
}
_printk(((b"\x013%s: sync_file_create fail\n\0".as_ptr()) as *const u8), ((b"spec_sync_create_array\0".as_ptr()) as *const u8)) };
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_err;
            }
            node = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((24u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((24u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut fence_array_node);
            if (!(!(node).is_null())) {
                fput((*(sync_file)).file);
                ret = ((12 as i32)).wrapping_neg();
                break '__lbl_err;
            }
            fd_install(((fd) as u32), (*(sync_file)).file);
            (*(node)).fence_array = fence_array;
            mutex_lock((((&raw mut (sync_dev).l_lock)) as *mut mutex));
            list_add_tail((((&raw mut (*(node)).list)) as *mut list_head), (((&raw mut (sync_dev).fence_array_list)) as *mut list_head));
            mutex_unlock((((&raw mut (sync_dev).l_lock)) as *mut mutex));
            (0 as i32);
            return fd;
        } // label: err
        dma_fence_put((((&raw mut (*(fence_array)).base)) as *mut dma_fence));
    } // label: error_args
    put_unused_fd(((fd) as u32));
    return ret;
    0 as i32
}

// source line 300
unsafe extern "C" fn spec_sync_ioctl_create_fence(mut obj: *mut sync_device, mut arg: u64) -> i32 {
    let mut f: fence_create_data = core::mem::zeroed::<fence_create_data>();
    let mut fd: i32 = 0 as i32;
    if (copy_from_user((((((&raw mut (f))) as *mut fence_create_data)) as *mut core::ffi::c_void), ((((arg) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (12u64))) != 0 {
        return ((14 as i32)).wrapping_neg();
    }
    fd = spec_sync_create_array((((&raw mut (f))) as *mut fence_create_data));
    if ((fd) < ((0 as i32))) {
        return fd;
    }
    (f).out_bind_fd = ((fd) as u32);
    if (copy_to_user(((arg) as *mut core::ffi::c_void), (((((&raw mut (f))) as *mut fence_create_data)) as *const core::ffi::c_void), (12u64))) != 0 {
        return ((14 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 320
#[unsafe(no_mangle)]
pub unsafe extern "C" fn spec_sync_wait_bind_array(mut fence_array: *mut dma_fence_array, mut timeout_ms: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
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
                if (((!(!(fence_array).is_null()))) || ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut ((*(fence_array)).base).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((16 as i32)) as u64), (((((&raw mut ((*(fence_array)).base).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((16 as i32)) as u64), (((((&raw mut ((*(fence_array)).base).flags)) as *mut u64)) as *const u64))) as i32) })) != 0)))) {
                    { {
}
_printk(((b"\x013%s: invalid fence!\n\0".as_ptr()) as *const u8), ((b"spec_sync_wait_bind_array\0".as_ptr()) as *const u8)) };
                    return ((22 as i32)).wrapping_neg();
                } else {
                    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut ((*(fence_array)).base).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((17 as i32)) as u64), (((((&raw mut ((*(fence_array)).base).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((17 as i32)) as u64), (((((&raw mut ((*(fence_array)).base).flags)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                        return (0 as i32);
                    }
                }
                ret = (({ let mut __ret: i64 = ((msecs_to_jiffies(timeout_ms)) as i64);
{
    {
    }
}
if (!(({ let mut __cond: bool = ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut ((*(fence_array)).base).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((17 as i32)) as u64), (((((&raw mut ((*(fence_array)).base).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((17 as i32)) as u64), (((((&raw mut ((*(fence_array)).base).flags)) as *mut u64)) as *const u64))) as i32) })) != 0;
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
__ret__1 = ((msecs_to_jiffies(timeout_ms)) as i64);
init_wait_entry((((&raw mut (__wq_entry))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_201: loop {
        __int = prepare_to_wait_event((((&raw mut (sync_dev).wait_queue)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (2 as i32));
        if ({ let mut __cond__2: bool = ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut ((*(fence_array)).base).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((17 as i32)) as u64), (((((&raw mut ((*(fence_array)).base).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((17 as i32)) as u64), (((((&raw mut ((*(fence_array)).base).flags)) as *mut u64)) as *const u64))) as i32) })) != 0;
if (((((__cond__2) as i32)) != 0) && ((!((__ret__1) != 0)))) {
    __ret__1 = (((1 as i32)) as i64);
}
(((((((__cond__2) as i32)) != 0) || ((!((__ret__1) != 0))))) as i32) }) != 0 {
            break '__kf_loop_201;
        }
        if ((((false) || (((0 as i32)) != 0))) && ((__int) != 0)) {
            __ret__1 = __int;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        __ret__1 = schedule_timeout(__ret__1);
        if ({ let mut __cond__3: bool = ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut ((*(fence_array)).base).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((17 as i32)) as u64), (((((&raw mut ((*(fence_array)).base).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((17 as i32)) as u64), (((((&raw mut ((*(fence_array)).base).flags)) as *mut u64)) as *const u64))) as i32) })) != 0;
if (((((__cond__3) as i32)) != 0) && ((!((__ret__1) != 0)))) {
    __ret__1 = (((1 as i32)) as i64);
}
(((((((__cond__3) as i32)) != 0) || ((!((__ret__1) != 0))))) as i32) }) != 0 {
            break '__kf_loop_201;
        }
    }
}
finish_wait((((&raw mut (sync_dev).wait_queue)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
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
                if (!((ret) != 0)) {
                    { {
}
_printk(((b"\x013%s: timed out waiting for bind fence-array %d\n\0".as_ptr()) as *const u8), ((b"spec_sync_wait_bind_array\0".as_ptr()) as *const u8), timeout_ms) };
                    ret = ((110 as i32)).wrapping_neg();
                } else {
                    ret = (0 as i32);
                }
                return ret;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 348
unsafe extern "C" fn spec_sync_bind_array(mut sync_bind_info: *mut fence_bind_data) -> i32 {
    let mut fence_array: *mut dma_fence_array = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence_array);
    let mut fence: *mut dma_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence);
    let mut user_fence: *mut dma_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence);
    let mut user_fds: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut num_fences: u32 = 0 as u32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_end: {
        '__lbl_out: {
            '__lbl_bind_invalid: {
                fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence);
                user_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence);
                ret = (0 as i32);
                fence = sync_file_get_fence((((*(sync_bind_info)).out_bind_fd) as i32));
                if (!(!(fence).is_null())) {
                    { {
}
_printk(((b"\x013%s: dma fence failure out_fd:%d\n\0".as_ptr()) as *const u8), ((b"spec_sync_bind_array\0".as_ptr()) as *const u8), (*(sync_bind_info)).out_bind_fd) };
                    return ((22 as i32)).wrapping_neg();
                }
                if dma_fence_is_signaled(fence) {
                    { {
}
_printk(((b"\x013%s: spec fence is already signaled, out_fd:%d\n\0".as_ptr()) as *const u8), ((b"spec_sync_bind_array\0".as_ptr()) as *const u8), (*(sync_bind_info)).out_bind_fd) };
                    ret = ((22 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
                fence_array = { {
}
(((((((fence) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dma_fence_array) };
                if (!(sanitize_fence_array(fence_array))) {
                    { {
}
_printk(((b"\x013%s: spec fence not found in the registered list out_fd:%d\n\0".as_ptr()) as *const u8), ((b"spec_sync_bind_array\0".as_ptr()) as *const u8), (*(sync_bind_info)).out_bind_fd) };
                    ret = ((22 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
                spin_lock(dma_fence_spinlock(fence));
                num_fences = (*(fence_array)).num_fences;
                {
                    i = (0 as i32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as u32)) < (num_fences))) { break '__kf_loop_1; }
                        if (!((((((*((*((*(fence_array)).fences).wrapping_offset((i) as isize)))).context) == ((18085007887708117722 as u64)))) && ((((*((*((*(fence_array)).fences).wrapping_offset((i) as isize)))).seqno) == ((17269560749545082368 as u64))))))) {
                            { {
}
_printk(((b"\x013%s: fence array already populated, spec fd:%d status:%d flags:0x%lx\n\0".as_ptr()) as *const u8), ((b"spec_sync_bind_array\0".as_ptr()) as *const u8), (*(sync_bind_info)).out_bind_fd, dma_fence_get_status(fence), (*(fence)).flags) };
                            ret = ((22 as i32)).wrapping_neg();
                            spin_unlock(dma_fence_spinlock(fence));
                            break '__lbl_end;
                        }
                    }
                }
                spin_unlock(dma_fence_spinlock(fence));
                user_fds = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((((num_fences) as u64)).wrapping_mul((4u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((((num_fences) as u64)).wrapping_mul((4u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut i32);
                if (!(!(user_fds).is_null())) {
                    ret = ((12 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
                if (copy_from_user(((user_fds) as *mut core::ffi::c_void), (((((*(sync_bind_info)).fds) as *mut core::ffi::c_void)) as *const core::ffi::c_void), ((((num_fences) as u64)).wrapping_mul((4u64))))) != 0 {
                    ret = ((14 as i32)).wrapping_neg();
                    break '__lbl_out;
                }
                spin_lock(dma_fence_spinlock(fence));
                {
                    i = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as u32)) < (num_fences))) { break '__kf_loop_2; }
                        user_fence = sync_file_get_fence((*(user_fds).wrapping_offset((i) as isize)));
                        if (!(!(user_fence).is_null())) {
                            { {
}
_printk(((b"\x014%s: bind fences are invalid !! user_fd:%d out_bind_fd:%d\n\0".as_ptr()) as *const u8), ((b"spec_sync_bind_array\0".as_ptr()) as *const u8), (*(user_fds).wrapping_offset((i) as isize)), (*(sync_bind_info)).out_bind_fd) };
                            ret = ((22 as i32)).wrapping_neg();
                            break '__lbl_bind_invalid;
                        } else {
                            if (((((*(user_fence)).context) == (((*(fence_array)).base).context))) && ((((*(user_fence)).seqno) == (((*(fence_array)).base).seqno)))) {
                                { {
}
_printk(((b"\x013%s: invalid spec fence, ufd:%d o_b_fd:%d ctx:%lld seqno:%lld\n\0".as_ptr()) as *const u8), ((b"spec_sync_bind_array\0".as_ptr()) as *const u8), (*(user_fds).wrapping_offset((i) as isize)), (*(sync_bind_info)).out_bind_fd, (*(user_fence)).context, (*(user_fence)).seqno) };
                                ret = ((22 as i32)).wrapping_neg();
                                break '__lbl_bind_invalid;
                            }
                        }
                        (*((*(fence_array)).fences).wrapping_offset((i) as isize)) = user_fence;
                        dma_fence_put((((&raw mut (*((sync_dev).dummy_fence)).fence)) as *mut dma_fence));
                        (0 as i32);
                    }
                }
                clear_bit((((5 as i32)) as i64), (((((&raw mut (*(fence)).flags)) as *mut u64)) as *mut u64));
                spin_unlock(dma_fence_spinlock(fence));
                dma_fence_enable_signaling((((&raw mut (*(fence_array)).base)) as *mut dma_fence));
                clear_fence_array_tracker(((0 as i32)) != 0);
            } // label: bind_invalid
            set_bit((((17 as i32)) as i64), (((((&raw mut ((*(fence_array)).base).flags)) as *mut u64)) as *mut u64));
            __wake_up((((&raw mut (sync_dev).wait_queue)) as *mut wait_queue_head), (((3 as i32)) as u32), (0 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            if (ret) != 0 {
                dma_fence_set_error(fence, ((22 as i32)).wrapping_neg());
                spin_unlock(dma_fence_spinlock(fence));
                dma_fence_signal(fence);
                clear_fence_array_tracker(((0 as i32)) != 0);
            }
        } // label: out
        kfree(((user_fds) as *const core::ffi::c_void));
    } // label: end
    dma_fence_put(fence);
    return ret;
    0 as i32
}

// source line 456
unsafe extern "C" fn spec_sync_ioctl_bind(mut obj: *mut sync_device, mut arg: u64) -> i32 {
    let mut sync_bind_info: fence_bind_data = core::mem::zeroed::<fence_bind_data>();
    if (copy_from_user((((((&raw mut (sync_bind_info))) as *mut fence_bind_data)) as *mut core::ffi::c_void), ((((arg) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (16u64))) != 0 {
        return ((14 as i32)).wrapping_neg();
    }
    if (((sync_bind_info).out_bind_fd) < ((0 as u32))) {
        { {
}
_printk(((b"\x013%s: Invalid out_fd:%d\n\0".as_ptr()) as *const u8), ((b"spec_sync_ioctl_bind\0".as_ptr()) as *const u8), (sync_bind_info).out_bind_fd) };
        return ((22 as i32)).wrapping_neg();
    }
    return spec_sync_bind_array((((&raw mut (sync_bind_info))) as *mut fence_bind_data));
}

// source line 471
unsafe extern "C" fn spec_sync_ioctl(mut file: *mut file, mut cmd: u32, mut arg: u64) -> i64 {
    let mut obj: *mut sync_device = (((*(file)).private_data) as *mut sync_device);
    let mut ret: i32 = (0 as i32);
    match ((cmd) as i128) {
        3222027780 => '__kf_sw_1: {
            ret = spec_sync_ioctl_create_fence(obj, arg);
            break '__kf_sw_1;
        },
        3222289923 => '__kf_sw_1: {
            ret = spec_sync_ioctl_bind(obj, arg);
            break '__kf_sw_1;
        },
        3221765637 => '__kf_sw_1: {
            ret = spec_sync_ioctl_get_ver(obj, arg);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            ret = ((25 as i32)).wrapping_neg();
        },
    }
    return ((ret) as i64);
}

// source line 501
unsafe extern "C" fn spec_sync_register_device() -> i32 {
    let mut dummy_fence_p: *mut dummy_spec_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dummy_spec_fence);
    let mut ret: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__1: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__2: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_res_err: {
        '__lbl_alloc_chrdev_region_err: {
            '__lbl_device_create_err: {
                '__lbl_cdev_alloc_err: {
                    '__lbl_cdev_add_err: {
                        dummy_fence_p = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dummy_spec_fence);
                        (sync_dev).dev_class = class_create(((b"sync\0".as_ptr()) as *const u8));
                        if (((sync_dev).dev_class) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut class))) {
                            { {
}
_printk(((b"\x013%s: %s: class_create fail.\n\0".as_ptr()) as *const u8), ((b"spec_sync_register_device\0".as_ptr()) as *const u8), ((b"spec_sync_register_device\0".as_ptr()) as *const u8)) };
                            break '__lbl_res_err;
                        }
                        ret = alloc_chrdev_region((((&raw mut (sync_dev).dev_num)) as *mut u32), (0 as u32), (((1 as i32)) as u32), ((b"spec_sync\0".as_ptr()) as *const u8));
                        if (ret) != 0 {
                            { {
}
_printk(((b"\x013%s: %s: alloc_chrdev_region fail.\n\0".as_ptr()) as *const u8), ((b"spec_sync_register_device\0".as_ptr()) as *const u8), ((b"spec_sync_register_device\0".as_ptr()) as *const u8)) };
                            break '__lbl_alloc_chrdev_region_err;
                        }
                        (sync_dev).dev = device_create((((sync_dev).dev_class) as *const class), (core::ptr::null_mut::<core::ffi::c_void>() as *mut device), (sync_dev).dev_num, (((((&raw mut (sync_dev))) as *mut sync_device)) as *mut core::ffi::c_void), ((b"spec_sync\0".as_ptr()) as *const u8));
                        if __kforge_is_err((((sync_dev).dev) as *const core::ffi::c_void)) {
                            { {
}
_printk(((b"\x013%s: %s: device_create fail.\n\0".as_ptr()) as *const u8), ((b"spec_sync_register_device\0".as_ptr()) as *const u8), ((b"spec_sync_register_device\0".as_ptr()) as *const u8)) };
                            break '__lbl_device_create_err;
                        }
                        (sync_dev).cdev = cdev_alloc();
                        if (((sync_dev).cdev) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cdev))) {
                            { {
}
_printk(((b"\x013%s: %s: cdev_alloc fail.\n\0".as_ptr()) as *const u8), ((b"spec_sync_register_device\0".as_ptr()) as *const u8), ((b"spec_sync_register_device\0".as_ptr()) as *const u8)) };
                            break '__lbl_cdev_alloc_err;
                        }
                        cdev_init((sync_dev).cdev, (((&raw const (spec_sync_fops))) as *const file_operations));
                        (*((sync_dev).cdev)).owner = (((&raw mut (__this_module))) as *mut module);
                        ret = cdev_add((sync_dev).cdev, (sync_dev).dev_num, (((1 as i32)) as u32));
                        if (ret) != 0 {
                            { {
}
_printk(((b"\x013%s: %s: cdev_add fail.\n\0".as_ptr()) as *const u8), ((b"spec_sync_register_device\0".as_ptr()) as *const u8), ((b"spec_sync_register_device\0".as_ptr()) as *const u8)) };
                            break '__lbl_cdev_add_err;
                        }
                        (sync_dev).version = (((1 as i32)) as u32);
                        {
                            __mutex_init((((&raw mut (sync_dev).lock)) as *mut mutex), ((b"&sync_dev.lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
                        }
                        {
                            __mutex_init((((&raw mut (sync_dev).l_lock)) as *mut mutex), ((b"&sync_dev.l_lock\0".as_ptr()) as *const u8), (((&raw mut (__key__1))) as *mut lock_class_key));
                        }
                        INIT_LIST_HEAD((((&raw mut (sync_dev).fence_array_list)) as *mut list_head));
                        {
                            __init_waitqueue_head((((&raw mut (sync_dev).wait_queue)) as *mut wait_queue_head), ((b"&sync_dev.wait_queue\0".as_ptr()) as *const u8), (((&raw mut (__key__2))) as *mut lock_class_key));
                        }
                        dummy_fence_p = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((72u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((72u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut dummy_spec_fence);
                        if (!(!(dummy_fence_p).is_null())) {
                            ret = ((12 as i32)).wrapping_neg();
                            break '__lbl_cdev_add_err;
                        }
                        {
                            spinlock_check((((&raw mut (*(dummy_fence_p)).lock)) as *mut spinlock));
                            (*((((&raw mut (*(dummy_fence_p)).lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
                        }
                        dma_fence_init((((&raw mut (*(dummy_fence_p)).fence)) as *mut dma_fence), (((&raw const (dummy_spec_fence_ops))) as *const dma_fence_ops), (((&raw mut (*(dummy_fence_p)).lock)) as *mut spinlock), (18085007887708117722 as u64), (17269560749545082368 as u64));
                        (sync_dev).dummy_fence = dummy_fence_p;
                        return (0 as i32);
                    } // label: cdev_add_err
                    cdev_del((sync_dev).cdev);
                } // label: cdev_alloc_err
                device_destroy((((sync_dev).dev_class) as *const class), (sync_dev).dev_num);
            } // label: device_create_err
            unregister_chrdev_region((sync_dev).dev_num, (((1 as i32)) as u32));
        } // label: alloc_chrdev_region_err
        class_destroy((((sync_dev).dev_class) as *const class));
    } // label: res_err
    return ((19 as i32)).wrapping_neg();
    0 as i32
}

// source line 575
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn spec_sync_init() -> i32 {
    let mut ret: i32 = (0 as i32);
    ret = spec_sync_register_device();
    if (ret) != 0 {
        { {
}
_printk(((b"\x013%s: %s: speculative sync driver register fail.\n\0".as_ptr()) as *const u8), ((b"spec_sync_init\0".as_ptr()) as *const u8), ((b"spec_sync_init\0".as_ptr()) as *const u8)) };
        return ret;
    }
    return ret;
}

// source line 587
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn spec_sync_deinit() {
    cdev_del((sync_dev).cdev);
    device_destroy((((sync_dev).dev_class) as *const class), (sync_dev).dev_num);
    unregister_chrdev_region((sync_dev).dev_num, (((1 as i32)) as u32));
    class_destroy((((sync_dev).dev_class) as *const class));
    dma_fence_put((((&raw mut (*((sync_dev).dummy_fence)).fence)) as *mut dma_fence));
}

