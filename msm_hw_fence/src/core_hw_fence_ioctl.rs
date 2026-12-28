// ===========================================================================
// LAYER 1: Module Core Logic — hw_fence_ioctl
// Source: qcom/opensource/mm-drivers/hw_fence/src/hw_fence_ioctl.c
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
    pub static dbg_out_clients_signal_map_no_dpu: [hw_fence_out_clients_map; 15] = unsafe { { let mut __init: [hw_fence_out_clients_map; 15] = core::mem::zeroed();
__init[0].ipc_client_id_vid = (8 as i32);
__init[0].ipc_client_id_pid = (8 as i32);
__init[0].ipc_signal_id = (0 as i32);
__init[1].ipc_client_id_vid = (9 as i32);
__init[1].ipc_client_id_pid = (9 as i32);
__init[1].ipc_signal_id = (0 as i32);
__init[2].ipc_client_id_vid = (8 as i32);
__init[2].ipc_client_id_pid = (8 as i32);
__init[2].ipc_signal_id = (2 as i32);
__init[3].ipc_client_id_vid = (8 as i32);
__init[3].ipc_client_id_pid = (8 as i32);
__init[3].ipc_signal_id = (4 as i32);
__init[4].ipc_client_id_vid = (8 as i32);
__init[4].ipc_client_id_pid = (8 as i32);
__init[4].ipc_signal_id = (6 as i32);
__init[5].ipc_client_id_vid = (8 as i32);
__init[5].ipc_client_id_pid = (8 as i32);
__init[5].ipc_signal_id = (8 as i32);
__init[6].ipc_client_id_vid = (8 as i32);
__init[6].ipc_client_id_pid = (8 as i32);
__init[6].ipc_signal_id = (10 as i32);
__init[7].ipc_client_id_vid = (8 as i32);
__init[7].ipc_client_id_pid = (8 as i32);
__init[7].ipc_signal_id = (12 as i32);
__init[8].ipc_client_id_vid = (8 as i32);
__init[8].ipc_client_id_pid = (8 as i32);
__init[8].ipc_signal_id = (21 as i32);
__init[9].ipc_client_id_vid = (8 as i32);
__init[9].ipc_client_id_pid = (8 as i32);
__init[9].ipc_signal_id = (22 as i32);
__init[10].ipc_client_id_vid = (8 as i32);
__init[10].ipc_client_id_pid = (8 as i32);
__init[10].ipc_signal_id = (23 as i32);
__init[11].ipc_client_id_vid = (8 as i32);
__init[11].ipc_client_id_pid = (8 as i32);
__init[11].ipc_signal_id = (24 as i32);
__init[12].ipc_client_id_vid = (8 as i32);
__init[12].ipc_client_id_pid = (8 as i32);
__init[12].ipc_signal_id = (25 as i32);
__init[13].ipc_client_id_vid = (8 as i32);
__init[13].ipc_client_id_pid = (8 as i32);
__init[13].ipc_signal_id = (26 as i32);
__init[14].ipc_client_id_vid = (8 as i32);
__init[14].ipc_client_id_pid = (8 as i32);
__init[14].ipc_signal_id = (27 as i32);
__init } };
    pub static hw_sync_debugfs_ioctls: [hw_sync_ioctl_def; 18] = unsafe { { let mut __init: [hw_sync_ioctl_def; 18] = core::mem::zeroed();
__init[8].cmd = (((3221772042 as u64)) as u32);
__init[8].func = Some(hw_sync_ioctl_reg_client);
__init[8].name = ((b"HW_SYNC_IOC_REG_CLIENT\0".as_ptr()) as *const u8);
__init[9].cmd = (((3221772043 as u64)) as u32);
__init[9].func = Some(hw_sync_ioctl_unreg_client);
__init[9].name = ((b"HW_SYNC_IOC_UNREG_CLIENT\0".as_ptr()) as *const u8);
__init[10].cmd = (((3222820620 as u64)) as u32);
__init[10].func = Some(hw_sync_ioctl_create_fence);
__init[10].name = ((b"HW_SYNC_IOC_CREATE_FENCE\0".as_ptr()) as *const u8);
__init[12].cmd = (((3228063502 as u64)) as u32);
__init[12].func = Some(hw_sync_ioctl_create_fence_array);
__init[12].name = ((b"HW_SYNC_IOC_CREATE_FENCE_ARRAY\0".as_ptr()) as *const u8);
__init[14].cmd = (((3221509904 as u64)) as u32);
__init[14].func = Some(hw_sync_ioctl_reg_for_wait);
__init[14].name = ((b"HW_SYNC_IOC_REG_FOR_WAIT\0".as_ptr()) as *const u8);
__init[15].cmd = (((3221772049 as u64)) as u32);
__init[15].func = Some(hw_sync_ioctl_fence_signal);
__init[15].name = ((b"HW_SYNC_IOC_FENCE_SIGNAL\0".as_ptr()) as *const u8);
__init[16].cmd = (((3221509906 as u64)) as u32);
__init[16].func = Some(hw_sync_ioctl_fence_wait);
__init[16].name = ((b"HW_SYNC_IOC_FENCE_WAIT\0".as_ptr()) as *const u8);
__init[17].cmd = (((3221772051 as u64)) as u32);
__init[17].func = Some(hw_sync_ioctl_reset_client);
__init[17].name = ((b"HW_SYNC_IOC_RESET_CLIENT\0".as_ptr()) as *const u8);
__init } };
    #[unsafe(no_mangle)]
    pub static hw_sync_debugfs_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(hw_sync_debugfs_open);
__init.release = Some(hw_sync_debugfs_release);
__init.unlocked_ioctl = Some(hw_sync_debugfs_ioctl);
__init } };
}
use __globals::dbg_out_clients_signal_map_no_dpu;
use __globals::hw_sync_debugfs_ioctls;
pub use __globals::hw_sync_debugfs_fops;

// source line 127
unsafe extern "C" fn _is_valid_client(mut obj: *mut hw_sync_obj) -> bool {
    if (!(!(obj).is_null())) {
        return ((0 as i32)) != 0;
    }
    if (((((*(obj)).client_id) < ((8 as i32)))) || ((((*(obj)).client_id) > ((14 as i32))))) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] invalid client_id:%d min:%d max:%d\n\0".as_ptr()) as *const u8), ((b"_is_valid_client\0".as_ptr()) as *const u8), (134 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(obj)).client_id, (8 as i32), (14 as i32)) };
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 141
unsafe extern "C" fn _get_client_id(mut obj: *mut hw_sync_obj, mut arg: u64) -> i32 {
    let mut client_id: i32 = 0 as i32;
    if (copy_from_user((((((&raw mut (client_id))) as *mut i32)) as *mut core::ffi::c_void), ((((arg) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (4u64))) != 0 {
        return ((14 as i32)).wrapping_neg();
    }
    if (!(!(obj).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((((client_id) < ((8 as i32)))) || (((client_id) > ((14 as i32))))) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] invalid client_id:%d min:%d max:%d\n\0".as_ptr()) as *const u8), ((b"_get_client_id\0".as_ptr()) as *const u8), (153 as i32), core::ptr::null_mut::<core::ffi::c_void>(), client_id, (8 as i32), (14 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    return client_id;
}

// source line 160
unsafe extern "C" fn _hw_sync_get_fence(mut fd: i32) -> *mut core::ffi::c_void {
    return (((if ((fd) >= ((0 as i32))) { sync_file_get_fence(fd) } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence) })) as *mut core::ffi::c_void);
}

// source line 165
unsafe extern "C" fn hw_sync_debugfs_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    let mut obj: *mut hw_sync_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hw_sync_obj);
    obj = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((56u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((56u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut hw_sync_obj);
    if (!(!(obj).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(obj)).context = dma_fence_context_alloc((((1 as i32)) as u32));
    (*(file)).private_data = ((obj) as *mut core::ffi::c_void);
    return (0 as i32);
}

// source line 179
unsafe extern "C" fn hw_sync_debugfs_release(mut inode: *mut inode, mut file: *mut file) -> i32 {
    let mut obj: *mut hw_sync_obj = (((*(file)).private_data) as *mut hw_sync_obj);
    if (!(!(obj).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    kfree(((obj) as *const core::ffi::c_void));
    return (0 as i32);
}

// source line 191
unsafe extern "C" fn hw_sync_ioctl_reg_client(mut obj: *mut hw_sync_obj, mut arg: u64) -> i64 {
    let mut client_id: i32 = _get_client_id(obj, arg);
    if __kforge_is_err((((((&raw mut (client_id))) as *mut i32)) as *const core::ffi::c_void)) {
        return ((client_id) as i64);
    } else {
        if !((*(obj)).client_handle).is_null() {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] client:%d already registered as validation client\n\0".as_ptr()) as *const u8), ((b"hw_sync_ioctl_reg_client\0".as_ptr()) as *const u8), (198 as i32), core::ptr::null_mut::<core::ffi::c_void>(), client_id) };
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
    }
    (*(obj)).client_id = client_id;
    (*(obj)).client_handle = msm_hw_fence_register((((*(obj)).client_id) as u32), (((&raw mut (*(obj)).mem_descriptor)) as *mut msm_hw_fence_mem_addr));
    if IS_ERR_OR_NULL((((*(obj)).client_handle) as *const core::ffi::c_void)) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    return (0 as i64);
}

// source line 210
unsafe extern "C" fn hw_sync_ioctl_unreg_client(mut obj: *mut hw_sync_obj, mut arg: u64) -> i64 {
    let mut client_id: i32 = _get_client_id(obj, arg);
    if __kforge_is_err((((((&raw mut (client_id))) as *mut i32)) as *const core::ffi::c_void)) {
        return ((client_id) as i64);
    } else {
        if ((client_id) != ((*(obj)).client_id)) {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] deregistering hw-fence client %d with invalid client_id arg:%d\n\0".as_ptr()) as *const u8), ((b"hw_sync_ioctl_unreg_client\0".as_ptr()) as *const u8), (218 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(obj)).client_id, client_id) };
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
    }
    return ((msm_hw_fence_deregister((*(obj)).client_handle)) as i64);
}

// source line 225
unsafe extern "C" fn hw_sync_ioctl_create_fence(mut obj: *mut hw_sync_obj, mut arg: u64) -> i64 {
    let mut params: msm_hw_fence_create_params = core::mem::zeroed::<msm_hw_fence_create_params>();
    let mut data: hw_fence_sync_create_data = core::mem::zeroed::<hw_fence_sync_create_data>();
    let mut fence: *mut hw_dma_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hw_dma_fence);
    let mut dma_fence: *mut dma_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence);
    let mut hash: u64 = 0 as u64;
    let mut sync_file: *mut sync_file = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sync_file);
    let mut fd: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    '__lbl_exit: {
        if (!(_is_valid_client(obj))) {
            return ((((22 as i32)).wrapping_neg()) as i64);
        } else {
            if IS_ERR_OR_NULL((((*(obj)).client_handle) as *const core::ffi::c_void)) {
                { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] client:%d is not register as validation client\n\0".as_ptr()) as *const u8), ((b"hw_sync_ioctl_create_fence\0".as_ptr()) as *const u8), (238 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(obj)).client_id) };
                return ((((22 as i32)).wrapping_neg()) as i64);
            }
        }
        if (copy_from_user((((((&raw mut (data))) as *mut hw_fence_sync_create_data)) as *mut core::ffi::c_void), ((((arg) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (24u64))) != 0 {
            return ((((14 as i32)).wrapping_neg()) as i64);
        }
        dma_fence = hw_dma_fence_init((((*(obj)).client_handle) as *mut msm_hw_fence_client), (*(obj)).context, (data).seqno);
        if IS_ERR_OR_NULL(((dma_fence) as *const core::ffi::c_void)) {
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        fence = ((dma_fence) as *mut hw_dma_fence);
        (params).fence = ((dma_fence) as *mut core::ffi::c_void);
        (params).handle = (((&raw mut (hash))) as *mut u64);
        ret = msm_hw_fence_create((*(obj)).client_handle, (((&raw mut (params))) as *mut msm_hw_fence_create_params));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] failed to create hw_fence for client:%d ctx:%llu seqno:%llu\n\0".as_ptr()) as *const u8), ((b"hw_sync_ioctl_create_fence\0".as_ptr()) as *const u8), (257 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(obj)).client_id, (*(obj)).context, (data).seqno) };
            dma_fence_put((((&raw mut (*(fence)).base)) as *mut dma_fence));
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        (*(fence)).client_handle = (*(obj)).client_handle;
        if (data).incr_context {
            (*(obj)).context = dma_fence_context_alloc((((1 as i32)) as u32));
        }
        fd = get_unused_fd_flags((0 as u32));
        if ((fd) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] failed to get fd for client:%d\n\0".as_ptr()) as *const u8), ((b"hw_sync_ioctl_create_fence\0".as_ptr()) as *const u8), (271 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(obj)).client_id) };
            dma_fence_put((((&raw mut (*(fence)).base)) as *mut dma_fence));
            return ((fd) as i64);
        }
        sync_file = sync_file_create((((&raw mut (*(fence)).base)) as *mut dma_fence));
        if ((sync_file) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sync_file))) {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] couldn't create fence fd, %d\n\0".as_ptr()) as *const u8), ((b"hw_sync_ioctl_create_fence\0".as_ptr()) as *const u8), (278 as i32), core::ptr::null_mut::<core::ffi::c_void>(), fd) };
            dma_fence_put((((&raw mut (*(fence)).base)) as *mut dma_fence));
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        dma_fence_put((((&raw mut (*(fence)).base)) as *mut dma_fence));
        (data).fence = fd;
        (data).hash = hash;
        if (copy_to_user(((arg) as *mut core::ffi::c_void), (((((&raw mut (data))) as *mut hw_fence_sync_create_data)) as *const core::ffi::c_void), (24u64))) != 0 {
            dma_fence_put((((&raw mut (*(fence)).base)) as *mut dma_fence));
            fput((*(sync_file)).file);
            ret = ((14 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        fd_install(((fd) as u32), (*(sync_file)).file);
        return (0 as i64);
    } // label: exit
    put_unused_fd(((fd) as u32));
    return ((ret) as i64);
    0 as i64
}

// source line 305
unsafe extern "C" fn _put_child_fences(mut i: i32, mut fences: *mut *mut dma_fence) {
    let mut fence_idx: i32 = 0 as i32;
    {
        fence_idx = i;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = fence_idx; let __nv = (__old).wrapping_sub(1); fence_idx = __nv; __old }; }
            if !(((fence_idx) >= ((0 as i32)))) { break '__kf_loop_1; }
            dma_fence_put((*(fences).wrapping_offset((i) as isize)));
        }
    }
}

// source line 313
unsafe extern "C" fn hw_sync_ioctl_create_fence_array(mut obj: *mut hw_sync_obj, mut arg: u64) -> i64 {
    let mut fence_array: *mut dma_fence_array = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence_array);
    let mut data: hw_fence_array_sync_create_data = core::mem::zeroed::<hw_fence_array_sync_create_data>();
    let mut fences: *mut *mut dma_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut dma_fence);
    let mut sync_file: *mut sync_file = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sync_file);
    let mut num_fences: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut fd: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut fence: *mut hw_dma_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hw_dma_fence);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_exit: {
        fences = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut dma_fence);
        if (!(_is_valid_client(obj))) {
            return ((((22 as i32)).wrapping_neg()) as i64);
        } else {
            if IS_ERR_OR_NULL((((*(obj)).client_handle) as *const core::ffi::c_void)) {
                { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] client:%d is not register as validation client\n\0".as_ptr()) as *const u8), ((b"hw_sync_ioctl_create_fence_array\0".as_ptr()) as *const u8), (325 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(obj)).client_id) };
                return ((((22 as i32)).wrapping_neg()) as i64);
            }
        }
        if (copy_from_user((((((&raw mut (data))) as *mut hw_fence_array_sync_create_data)) as *mut core::ffi::c_void), ((((arg) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (104u64))) != 0 {
            return ((((14 as i32)).wrapping_neg()) as i64);
        }
        num_fences = (data).num_fences;
        if ((num_fences) > ((10 as i32))) {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Number of fences: %d is greater than allowed size: %d\n\0".as_ptr()) as *const u8), ((b"hw_sync_ioctl_create_fence_array\0".as_ptr()) as *const u8), (335 as i32), core::ptr::null_mut::<core::ffi::c_void>(), num_fences, (10 as i32)) };
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        fences = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof(((num_fences) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof(((num_fences) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut *mut dma_fence);
        if (!(!(fences).is_null())) {
            return ((((12 as i32)).wrapping_neg()) as i64);
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (num_fences))) { break '__kf_loop_1; }
                fd = (((*((((&raw mut (data).fences)) as *mut u64)).wrapping_offset((i) as isize))) as i32);
                if ((fd) <= ((0 as i32))) {
                    kfree(((fences) as *const core::ffi::c_void));
                    return ((((22 as i32)).wrapping_neg()) as i64);
                }
                fence = ((_hw_sync_get_fence(fd)) as *mut hw_dma_fence);
                if (!(!(fence).is_null())) {
                    _put_child_fences(((i).wrapping_sub((1 as i32))), fences);
                    kfree(((fences) as *const core::ffi::c_void));
                    return ((((22 as i32)).wrapping_neg()) as i64);
                }
                (*(fences).wrapping_offset((i) as isize)) = (((&raw mut (*(fence)).base)) as *mut dma_fence);
            }
        }
        fence_array = dma_fence_array_create(num_fences, fences, (*(obj)).context, (((data).seqno) as u32));
        if (!(!(fence_array).is_null())) {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Error creating fence_array\n\0".as_ptr()) as *const u8), ((b"hw_sync_ioctl_create_fence_array\0".as_ptr()) as *const u8), (362 as i32), core::ptr::null_mut::<core::ffi::c_void>()) };
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (num_fences))) { break '__kf_loop_2; }
                    dma_fence_put((*(fences).wrapping_offset((i) as isize)));
                }
            }
            kfree(((fences) as *const core::ffi::c_void));
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        fd = get_unused_fd_flags((0 as u32));
        if ((fd) <= ((0 as i32))) {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] failed to get fd for client:%d\n\0".as_ptr()) as *const u8), ((b"hw_sync_ioctl_create_fence_array\0".as_ptr()) as *const u8), (373 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(obj)).client_id) };
            dma_fence_put((((&raw mut (*(fence_array)).base)) as *mut dma_fence));
            return ((fd) as i64);
        }
        sync_file = sync_file_create((((&raw mut (*(fence_array)).base)) as *mut dma_fence));
        if ((sync_file) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sync_file))) {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] couldn't create fence fd, %d\n\0".as_ptr()) as *const u8), ((b"hw_sync_ioctl_create_fence_array\0".as_ptr()) as *const u8), (380 as i32), core::ptr::null_mut::<core::ffi::c_void>(), fd) };
            dma_fence_put((((&raw mut (*(fence_array)).base)) as *mut dma_fence));
            kfree(((fence_array) as *const core::ffi::c_void));
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        dma_fence_put((((&raw mut (*(fence_array)).base)) as *mut dma_fence));
        (data).fence_array_fd = fd;
        if (copy_to_user(((arg) as *mut core::ffi::c_void), (((((&raw mut (data))) as *mut hw_fence_array_sync_create_data)) as *const core::ffi::c_void), (104u64))) != 0 {
            fput((*(sync_file)).file);
            dma_fence_put((((&raw mut (*(fence_array)).base)) as *mut dma_fence));
            ret = ((14 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        fd_install(((fd) as u32), (*(sync_file)).file);
        return (0 as i64);
    } // label: exit
    put_unused_fd(((fd) as u32));
    return ((ret) as i64);
    0 as i64
}

// source line 412
unsafe extern "C" fn hw_sync_ioctl_reg_for_wait(mut obj: *mut hw_sync_obj, mut arg: u64) -> i64 {
    let mut fence: *mut dma_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence);
    let mut ret: i32 = 0 as i32;
    let mut fd: i32 = 0 as i32;
    let mut num_fences: i32 = (1 as i32);
    if (!(_is_valid_client(obj))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (copy_from_user((((((&raw mut (fd))) as *mut i32)) as *mut core::ffi::c_void), ((((arg) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (4u64))) != 0 {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    fence = ((_hw_sync_get_fence(fd)) as *mut dma_fence);
    if (!(!(fence).is_null())) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Invalid fence fd: %d\n\0".as_ptr()) as *const u8), ((b"hw_sync_ioctl_reg_for_wait\0".as_ptr()) as *const u8), (425 as i32), core::ptr::null_mut::<core::ffi::c_void>(), fd) };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    ret = msm_hw_fence_wait_update((*(obj)).client_handle, (((&raw mut (fence))) as *mut *mut dma_fence), ((num_fences) as u32), ((1 as i32)) != 0);
    dma_fence_put(fence);
    return ((ret) as i64);
}

// source line 437
unsafe extern "C" fn hw_sync_ioctl_fence_signal(mut obj: *mut hw_sync_obj, mut arg: u64) -> i64 {
    let mut hw_fence_client: *mut msm_hw_fence_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence_client);
    let mut data: hw_fence_sync_signal_data = core::mem::zeroed::<hw_fence_sync_signal_data>();
    let mut ret: i32 = 0 as i32;
    let mut tx_client: i32 = 0 as i32;
    let mut rx_client: i32 = 0 as i32;
    let mut signal_id: i32 = 0 as i32;
    if (!(_is_valid_client(obj))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    } else {
        if IS_ERR_OR_NULL((((*(obj)).client_handle) as *const core::ffi::c_void)) {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] invalid client handle for the client_id: %d\n\0".as_ptr()) as *const u8), ((b"hw_sync_ioctl_fence_signal\0".as_ptr()) as *const u8), (446 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(obj)).client_id) };
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
    }
    hw_fence_client = (((*(obj)).client_handle) as *mut msm_hw_fence_client);
    if (!(!(hw_fence_client).is_null())) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] invalid client handle\n\0".as_ptr()) as *const u8), ((b"hw_sync_ioctl_fence_signal\0".as_ptr()) as *const u8), (452 as i32), core::ptr::null_mut::<core::ffi::c_void>()) };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (copy_from_user((((((&raw mut (data))) as *mut hw_fence_sync_signal_data)) as *mut core::ffi::c_void), ((((arg) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (16u64))) != 0 {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    ret = msm_hw_fence_update_txq((*(obj)).client_handle, (data).hash, (0 as u64), (data).error_flag);
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] hw fence update txq has failed client_id: %d\n\0".as_ptr()) as *const u8), ((b"hw_sync_ioctl_fence_signal\0".as_ptr()) as *const u8), (461 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(obj)).client_id) };
        return ((ret) as i64);
    }
    signal_id = ((*((((&raw const (dbg_out_clients_signal_map_no_dpu))) as *const hw_fence_out_clients_map)).wrapping_offset(((*(obj)).client_id) as isize))).ipc_signal_id;
    if ((signal_id) < ((0 as i32))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    tx_client = (*(hw_fence_client)).ipc_client_pid;
    rx_client = (*(hw_fence_client)).ipc_client_vid;
    ret = msm_hw_fence_trigger_signal((*(obj)).client_handle, ((tx_client) as u32), ((rx_client) as u32), ((signal_id) as u32));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] hw fence trigger signal has failed\n\0".as_ptr()) as *const u8), ((b"hw_sync_ioctl_fence_signal\0".as_ptr()) as *const u8), (473 as i32), core::ptr::null_mut::<core::ffi::c_void>()) };
        return ((ret) as i64);
    }
    return (0 as i64);
}

// source line 480
unsafe extern "C" fn hw_sync_ioctl_fence_wait(mut obj: *mut hw_sync_obj, mut arg: u64) -> i64 {
    let mut hw_fence_client: *mut msm_hw_fence_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence_client);
    let mut data: hw_fence_sync_wait_data = core::mem::zeroed::<hw_fence_sync_wait_data>();
    let mut fence: *mut dma_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence);
    let mut fd: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut error: u32 = 0 as u32;
    if (!(_is_valid_client(obj))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (copy_from_user((((((&raw mut (data))) as *mut hw_fence_sync_wait_data)) as *mut core::ffi::c_void), ((((arg) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (16u64))) != 0 {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    fd = (data).fence;
    fence = ((_hw_sync_get_fence(fd)) as *mut dma_fence);
    if (!(!(fence).is_null())) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Invalid fence fd: %d\n\0".as_ptr()) as *const u8), ((b"hw_sync_ioctl_fence_wait\0".as_ptr()) as *const u8), (497 as i32), core::ptr::null_mut::<core::ffi::c_void>(), fd) };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    hw_fence_client = (((*(obj)).client_handle) as *mut msm_hw_fence_client);
    if (!(!(hw_fence_client).is_null())) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] invalid client handle for fd:%d\n\0".as_ptr()) as *const u8), ((b"hw_sync_ioctl_fence_wait\0".as_ptr()) as *const u8), (503 as i32), core::ptr::null_mut::<core::ffi::c_void>(), fd) };
        dma_fence_put(fence);
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    ret = hw_fence_debug_wait_val(hw_fence_drv_data, hw_fence_client, fence, (0 as u64), (0 as u64), (data).timeout_ms, (((&raw mut (error))) as *mut u32));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] failed to wait for hw-fence client:%d ctx:%llu seq:%llu\n\0".as_ptr()) as *const u8), ((b"hw_sync_ioctl_fence_wait\0".as_ptr()) as *const u8), (513 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(hw_fence_client)).client_id, (*(fence)).context, (*(fence)).seqno) };
    }
    dma_fence_put(fence);
    return ((ret) as i64);
}

// source line 521
unsafe extern "C" fn hw_sync_ioctl_reset_client(mut obj: *mut hw_sync_obj, mut arg: u64) -> i64 {
    let mut ret: i32 = 0 as i32;
    let mut data: hw_fence_sync_reset_data = core::mem::zeroed::<hw_fence_sync_reset_data>();
    if (!(_is_valid_client(obj))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    } else {
        if IS_ERR_OR_NULL((((*(obj)).client_handle) as *const core::ffi::c_void)) {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] client:%d handle doesn't exists\n\0".as_ptr()) as *const u8), ((b"hw_sync_ioctl_reset_client\0".as_ptr()) as *const u8), (529 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(obj)).client_id) };
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
    }
    if (copy_from_user((((((&raw mut (data))) as *mut hw_fence_sync_reset_data)) as *mut core::ffi::c_void), ((((arg) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (8u64))) != 0 {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    ret = msm_hw_fence_reset_client((*(obj)).client_handle, (data).reset_flag);
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] hw fence reset client has failed\n\0".as_ptr()) as *const u8), ((b"hw_sync_ioctl_reset_client\0".as_ptr()) as *const u8), (538 as i32), core::ptr::null_mut::<core::ffi::c_void>()) };
        return ((ret) as i64);
    }
    return (0 as i64);
}

// source line 556
unsafe extern "C" fn hw_sync_debugfs_ioctl(mut file: *mut file, mut cmd: u32, mut arg: u64) -> i64 {
    let mut obj: *mut hw_sync_obj = (((*(file)).private_data) as *mut hw_sync_obj);
    let mut num: i32 = ((((((cmd) & ((((255 as i32)) as u32)))).wrapping_sub((((2 as i32)) as u32)))) as i32);
    let mut func: Option<unsafe extern "C" fn(*mut hw_sync_obj, u64) -> i64> = (Option::<unsafe extern "C" fn(*mut hw_sync_obj, u64) -> i64>::None);
    if ((((num) as u64)) >= ((18 as u64))) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] invalid ioctl num = %d\n\0".as_ptr()) as *const u8), ((b"hw_sync_debugfs_ioctl\0".as_ptr()) as *const u8), (563 as i32), core::ptr::null_mut::<core::ffi::c_void>(), num) };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    func = (*((((((((&raw const (hw_sync_debugfs_ioctls))) as *const hw_sync_ioctl_def)).wrapping_offset((num) as isize))) as *const hw_sync_ioctl_def))).func;
    if core::hint::unlikely((!((func).is_some()))) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] no function num = %d\n\0".as_ptr()) as *const u8), ((b"hw_sync_debugfs_ioctl\0".as_ptr()) as *const u8), (569 as i32), core::ptr::null_mut::<core::ffi::c_void>(), num) };
        return ((((25 as i32)).wrapping_neg()) as i64);
    }
    return ((func).unwrap_unchecked())(obj, arg);
}

