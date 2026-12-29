// ===========================================================================
// LAYER 1: Module Core Logic — kgsl_sync
// Source: qcom/opensource/graphics-kernel/kgsl_sync.c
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
    pub static kgsl_sync_fence_ops: dma_fence_ops = unsafe { { let mut __init: dma_fence_ops = core::mem::zeroed();
__init.get_driver_name = Some(kgsl_sync_fence_driver_name);
__init.get_timeline_name = Some(kgsl_sync_timeline_name);
__init.enable_signaling = Some(kgsl_enable_signaling);
__init.signaled = Some(kgsl_sync_fence_has_signaled);
__init.wait = Some(dma_fence_default_wait);
__init.release = Some(kgsl_sync_fence_release);
__init } };
    pub static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (300 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
    pub static mut kgsl_synx: synx_hw_fence_descriptor = unsafe { core::mem::zeroed() };
    pub static kgsl_syncsource_fence_ops: dma_fence_ops = unsafe { { let mut __init: dma_fence_ops = core::mem::zeroed();
__init.get_driver_name = Some(kgsl_syncsource_driver_name);
__init.get_timeline_name = Some(kgsl_syncsource_get_timeline_name);
__init.enable_signaling = Some(kgsl_syncsource_enable_signaling);
__init.wait = Some(dma_fence_default_wait);
__init.release = Some(kgsl_syncsource_fence_release);
__init } };
}
use __globals::kgsl_sync_fence_ops;
use __globals::_rs;
use __globals::kgsl_synx;
use __globals::kgsl_syncsource_fence_ops;

// source line 31
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_hw_fence_init(mut device: *mut kgsl_device) -> i32 {
    let mut params: synx_initialization_params = core::mem::zeroed::<synx_initialization_params>();
    (params).id = (((1024 as i32)) as u32);
    (params).ptr = (((&raw mut (kgsl_synx).mem_descriptor)) as *mut synx_queue_desc);
    (kgsl_synx).handle = synx_initialize((((&raw mut (params))) as *mut synx_initialization_params));
    if IS_ERR_OR_NULL((((kgsl_synx).handle) as *const core::ffi::c_void)) {
        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"HW fences not supported: %d\n\0".as_ptr()) as *const u8), PTR_ERR_OR_ZERO((((kgsl_synx).handle) as *const core::ffi::c_void)));
 };
        (kgsl_synx).handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_session);
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 49
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_hw_fence_close(mut device: *mut kgsl_device) {
    synx_uninitialize((kgsl_synx).handle);
}

// source line 54
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_hw_fence_populate_md(mut device: *mut kgsl_device, mut md: *mut kgsl_memdesc) {
    (*(md)).physaddr = ((kgsl_synx).mem_descriptor).dev_addr;
    (*(md)).size = ((kgsl_synx).mem_descriptor).size;
    (*(md)).hostptr = ((kgsl_synx).mem_descriptor).vaddr;
}

// source line 61
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_hw_fence_create(mut device: *mut kgsl_device, mut kfence: *mut kgsl_sync_fence) -> i32 {
    let mut params: synx_create_params = { let mut __init: synx_create_params = core::mem::zeroed();
__init.name = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init };
    let mut ret: i32 = 0 as i32;
    (params).fence = (((((&raw mut (*(kfence)).fence)) as *mut dma_fence)) as *mut core::ffi::c_void);
    (params).h_synx = (((((&raw mut (*(kfence)).hw_fence_index)) as *mut u64)) as *mut u32);
    (params).flags = (((4 as i32)) as u32);
    ret = synx_create((kgsl_synx).handle, (((&raw mut (params))) as *mut synx_create_params));
    if (!((ret) != 0)) {
        return (0 as i32);
    }
    if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"kgsl_hw_fence_create\0".as_ptr()) as *const u8))) != 0 {
        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"Failed to create ctx:%d ts:%d hardware fence:%d\n\0".as_ptr()) as *const u8), (*(kfence)).context_id, (*(kfence)).timestamp, ret);
 };
    }
    return ((22 as i32)).wrapping_neg();
}

// source line 81
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_hw_fence_add_waiter(mut device: *mut kgsl_device, mut fence: *mut dma_fence, mut hash_index: *mut u32) -> i32 {
    let mut params: synx_import_params = core::mem::zeroed::<synx_import_params>();
    let mut handle: u32 = (0 as u32);
    let mut ret: i32 = 0 as i32;
    ((params).indv).fence = ((fence) as *mut core::ffi::c_void);
    (params).r#type = (((1 as i32)) as u32);
    ((params).indv).new_h_synx = (((&raw mut (handle))) as *mut u32);
    ((params).indv).flags = (((8 as i32)) as u32);
    ret = synx_import((kgsl_synx).handle, (((&raw mut (params))) as *mut synx_import_params));
    if (ret) != 0 {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"kgsl_hw_fence_add_waiter\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"Failed to add GMU as waiter ret:%d fence ctx:%llu ts:%llu\n\0".as_ptr()) as *const u8), ret, (*(fence)).context, (*(fence)).seqno);
 };
            }
        }
        return ret;
    }
    ret = synx_release((kgsl_synx).handle, handle);
    if (ret) != 0 {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"kgsl_hw_fence_add_waiter\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"Failed to release wait fences ret:%d fence ctx:%llu ts:%llu\n\0".as_ptr()) as *const u8), ret, (*(fence)).context, (*(fence)).seqno);
 };
            }
        }
    } else {
        if !(hash_index).is_null() {
            (*(hash_index)) = handle;
        }
    }
    return ret;
}

// source line 114
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_hw_fence_tx_slot_available(mut device: *mut kgsl_device, mut hw_fence_count: *const atomic_t) -> bool {
    let mut ptr: *mut core::ffi::c_void = ((kgsl_synx).mem_descriptor).vaddr;
    let mut hdr: *mut synx_hw_fence_hfi_queue_header = (((((ptr) as *mut u8).wrapping_offset(((64u64)) as isize) as *mut core::ffi::c_void)) as *mut synx_hw_fence_hfi_queue_header);
    let mut queue_size_dwords: u32 = (({ let __a: u64 = (((*(hdr)).queue_size) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
    let mut payload_size_dwords: u32 = (({ let __a: u64 = (((*(hdr)).pkt_size) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
    let mut free_dwords: u32 = 0 as u32;
    let mut write_idx: u32 = (*(hdr)).write_index;
    let mut read_idx: u32 = (*(hdr)).read_index;
    let mut reserved_dwords: u32 = ((((atomic_read(hw_fence_count)) as u32)).wrapping_mul(payload_size_dwords));
    free_dwords = (if ((read_idx) <= (write_idx)) { ((queue_size_dwords).wrapping_sub(((write_idx).wrapping_sub(read_idx)))) } else { ((read_idx).wrapping_sub(write_idx)) });
    if ((((free_dwords).wrapping_sub(reserved_dwords))) <= (payload_size_dwords)) {
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 134
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_hw_fence_destroy(mut kfence: *mut kgsl_sync_fence) {
    synx_release((kgsl_synx).handle, (((*(kfence)).hw_fence_index) as u32));
    clear_bit((((31 as i32)) as i64), (((((&raw mut ((*(kfence)).fence).flags)) as *mut u64)) as *mut u64));
}

// source line 145
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_hw_fence_trigger_cpu(mut device: *mut kgsl_device, mut kfence: *mut kgsl_sync_fence) {
    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
let mut rtn: i32 = (((!((!((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut ((*(device)).gmu_core).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((8 as i32)) as u64), (((((&raw mut ((*(device)).gmu_core).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((8 as i32)) as u64), (((((&raw mut ((*(device)).gmu_core).flags)) as *mut u64)) as *const u64))) as i32) })) != 0))))))) as i32);
if core::hint::unlikely((((rtn) != 0) && ((___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"kgsl_hw_fence_trigger_cpu\0".as_ptr()) as *const u8))) != 0))) {
    { let mut __ret_warn_on: i32 = (((!((!((rtn) != 0))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"signaling hw fence via cpu without soccp powered up\n\0".as_ptr()) as *const u8));
    __kabi_asm_msm_kgsl_kgsl_sync_72();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
}
rtn };
    synx_signal((kgsl_synx).handle, (((*(kfence)).hw_fence_index) as u32), (((2 as i32)) as u32));
}

// source line 154
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_hw_fence_signaled(mut fence: *mut dma_fence) -> bool {
    return ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(fence)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((30 as i32)) as u64), (((((&raw mut (*(fence)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((30 as i32)) as u64), (((((&raw mut (*(fence)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0;
}

// source line 159
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_is_hw_fence(mut fence: *mut dma_fence) -> bool {
    return ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(fence)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((31 as i32)) as u64), (((((&raw mut (*(fence)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((31 as i32)) as u64), (((((&raw mut (*(fence)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0;
}

// source line 296
unsafe extern "C" fn kgsl_sync_fence_create(mut context: *mut kgsl_context, mut timestamp: u32) -> *mut kgsl_sync_fence {
    let mut kfence: *mut kgsl_sync_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_sync_fence);
    let mut ktimeline: *mut kgsl_sync_timeline = (*(context)).ktimeline;
    let mut flags: u64 = 0 as u64;
    if (!((kref_get_unless_zero((((&raw mut (*(ktimeline)).kref)) as *mut kref))) != 0)) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_sync_fence);
    }
    kfence = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((112u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((112u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut kgsl_sync_fence);
    if ((kfence) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_sync_fence))) {
        kgsl_sync_timeline_put(ktimeline);
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_sync_fence);
    }
    (*(kfence)).parent = ktimeline;
    (*(kfence)).context_id = (*(context)).id;
    (*(kfence)).timestamp = timestamp;
    dma_fence_init((((&raw mut (*(kfence)).fence)) as *mut dma_fence), (((&raw const (kgsl_sync_fence_ops))) as *const dma_fence_ops), (((&raw mut (*(ktimeline)).lock)) as *mut spinlock), (*(ktimeline)).fence_context, ((timestamp) as u64));
    (*(kfence)).sync_file = sync_file_create((((&raw mut (*(kfence)).fence)) as *mut dma_fence));
    if (((*(kfence)).sync_file) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sync_file))) {
        kgsl_sync_timeline_put(ktimeline);
        { {
}
_dev_err((((*((*(context)).device)).dev) as *const device), ((b"Create sync_file failed\n\0".as_ptr()) as *const u8));
 };
        kfree(((kfence) as *const core::ffi::c_void));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_sync_fence);
    }
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(ktimeline)).lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    list_add_tail((((&raw mut (*(kfence)).child_list)) as *mut list_head), (((&raw mut (*(ktimeline)).child_list_head)) as *mut list_head));
    spin_unlock_irqrestore((((&raw mut (*(ktimeline)).lock)) as *mut spinlock), flags);
    return kfence;
}

// source line 341
unsafe extern "C" fn kgsl_sync_fence_release(mut fence: *mut dma_fence) {
    let mut kfence: *mut kgsl_sync_fence = ((fence) as *mut kgsl_sync_fence);
    if kgsl_is_hw_fence(fence) {
        kgsl_hw_fence_destroy(kfence);
    }
    kgsl_sync_timeline_put((*(kfence)).parent);
    kfree(((kfence) as *const core::ffi::c_void));
}

// source line 353
unsafe extern "C" fn kgsl_sync_fence_has_signaled(mut fence: *mut dma_fence) -> bool {
    let mut kfence: *mut kgsl_sync_fence = ((fence) as *mut kgsl_sync_fence);
    let mut ktimeline: *mut kgsl_sync_timeline = (*(kfence)).parent;
    let mut ts: u32 = (*(kfence)).timestamp;
    return ((timestamp_cmp((*(ktimeline)).last_timestamp, ts)) >= ((0 as i32)));
}

// source line 362
unsafe extern "C" fn kgsl_enable_signaling(mut fence: *mut dma_fence) -> bool {
    return (!(kgsl_sync_fence_has_signaled(fence)));
}

// source line 382
unsafe extern "C" fn kgsl_sync_fence_event_cb(mut device: *mut kgsl_device, mut group: *mut kgsl_event_group, mut r#priv: *mut core::ffi::c_void, mut result: i32) {
    let mut ev: *mut kgsl_sync_fence_event_priv = ((r#priv) as *mut kgsl_sync_fence_event_priv);
    kgsl_sync_timeline_signal((*((*(ev)).context)).ktimeline, (*(ev)).timestamp);
    kgsl_context_put((*(ev)).context);
    kfree(((ev) as *const core::ffi::c_void));
}

// source line 392
unsafe extern "C" fn _add_fence_event(mut device: *mut kgsl_device, mut context: *mut kgsl_context, mut timestamp: u32) -> i32 {
    let mut event: *mut kgsl_sync_fence_event_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_sync_fence_event_priv);
    let mut ret: i32 = 0 as i32;
    event = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof((16u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof((16u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut kgsl_sync_fence_event_priv);
    if ((event) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_sync_fence_event_priv))) {
        return ((12 as i32)).wrapping_neg();
    }
    if (!((_kgsl_context_get(context)) != 0)) {
        kfree(((event) as *const core::ffi::c_void));
        return ((2 as i32)).wrapping_neg();
    }
    (*(event)).context = context;
    (*(event)).timestamp = timestamp;
    ret = kgsl_add_event(device, (((&raw mut (*(context)).events)) as *mut kgsl_event_group), timestamp, Some(kgsl_sync_fence_event_cb), ((event) as *mut core::ffi::c_void));
    if (ret) != 0 {
        kgsl_context_put(context);
        kfree(((event) as *const core::ffi::c_void));
    }
    return ret;
}

// source line 426
unsafe extern "C" fn kgsl_sync_cancel(mut kfence: *mut kgsl_sync_fence) {
    let mut __put_fence: bool = false;
    let mut __flags: u64 = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*((*(kfence)).parent)).lock)) as *mut spinlock)));
    if (!((list_empty((((((&raw mut (*(kfence)).child_list)) as *mut list_head)) as *const list_head))) != 0)) {
        list_del_init((((&raw mut (*(kfence)).child_list)) as *mut list_head));
        __put_fence = true;
    }
    spin_unlock_irqrestore((((&raw mut (*((*(kfence)).parent)).lock)) as *mut spinlock), __flags);
    if __put_fence {
        dma_fence_put((((&raw mut (*(kfence)).fence)) as *mut dma_fence));
    }
}

// source line 449
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_add_fence_event(mut device: *mut kgsl_device, mut context_id: u32, mut timestamp: u32, mut data: *mut core::ffi::c_void, mut len: i32, mut owner: *mut kgsl_device_private) -> i32 {
    let mut r#priv: kgsl_timestamp_event_fence = core::mem::zeroed::<kgsl_timestamp_event_fence>();
    let mut context: *mut kgsl_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context);
    let mut kfence: *mut kgsl_sync_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_sync_fence);
    let mut ret: i32 = 0 as i32;
    let mut cur: u32 = 0 as u32;
    let mut retired: bool = false;
    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    '__lbl_out: {
        kfence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_sync_fence);
        ret = ((22 as i32)).wrapping_neg();
        retired = ((0 as i32)) != 0;
        (r#priv).fence_fd = ((1 as i32)).wrapping_neg();
        if ((((len) as u64)) != ((4u64))) {
            return ((22 as i32)).wrapping_neg();
        }
        context = kgsl_context_get_owner(owner, context_id);
        if ((context) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context))) {
            return ((22 as i32)).wrapping_neg();
        }
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(context)).r#priv)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(context)).r#priv)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(context)).r#priv)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            break '__lbl_out;
        }
        kfence = kgsl_sync_fence_create(context, timestamp);
        if ((kfence) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_sync_fence))) {
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        (r#priv).fence_fd = get_unused_fd_flags((0 as u32));
        if (((r#priv).fence_fd) < ((0 as i32))) {
            {
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"kgsl_add_fence_event\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit((((*(device)).dev) as *const device), ((b"Unable to get a file descriptor: %d\n\0".as_ptr()) as *const u8), (r#priv).fence_fd);
 };
                }
            }
            ret = (r#priv).fence_fd;
            break '__lbl_out;
        }
        kgsl_readtimestamp(device, ((context) as *mut core::ffi::c_void), (((2 as i32)) as u32), (((&raw mut (cur))) as *mut u32));
        retired = ((timestamp_cmp(cur, timestamp)) >= ((0 as i32)));
        if retired {
            ret = (0 as i32);
            kgsl_sync_timeline_signal((*(context)).ktimeline, cur);
        } else {
            ret = _add_fence_event(device, context, timestamp);
            if (ret) != 0 {
                break '__lbl_out;
            }
        }
        if (copy_to_user(data, (((((&raw mut (r#priv))) as *mut kgsl_timestamp_event_fence)) as *const core::ffi::c_void), (4u64))) != 0 {
            ret = ((14 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        if (!(retired)) {
            (((*((*(device)).ftbl)).create_hw_fence).unwrap_unchecked())(device, kfence);
        }
        fd_install((((r#priv).fence_fd) as u32), (*((*(kfence)).sync_file)).file);
    } // label: out
    kgsl_context_put(context);
    if (ret) != 0 {
        if (((r#priv).fence_fd) >= ((0 as i32))) {
            put_unused_fd((((r#priv).fence_fd) as u32));
        }
        if !(kfence).is_null() {
            kgsl_sync_cancel(kfence);
            fput((*((*(kfence)).sync_file)).file);
        }
    }
    return ret;
    0 as i32
}

// source line 586
unsafe extern "C" fn kgsl_sync_fence_driver_name(mut fence: *mut dma_fence) -> *const u8 {
    return ((b"kgsl-timeline\0".as_ptr()) as *const u8);
}

// source line 591
unsafe extern "C" fn kgsl_sync_timeline_name(mut fence: *mut dma_fence) -> *const u8 {
    let mut kfence: *mut kgsl_sync_fence = ((fence) as *mut kgsl_sync_fence);
    let mut ktimeline: *mut kgsl_sync_timeline = (*(kfence)).parent;
    return (((((&raw mut (*(ktimeline)).name)) as *mut u8)) as *const u8);
}

// source line 599
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_sync_timeline_create(mut context: *mut kgsl_context) -> i32 {
    let mut ktimeline: *mut kgsl_sync_timeline = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_sync_timeline);
    if (!((_kgsl_context_get(context)) != 0)) {
        return ((2 as i32)).wrapping_neg();
    }
    ktimeline = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((88u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((88u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut kgsl_sync_timeline);
    if ((ktimeline) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_sync_timeline))) {
        kgsl_context_put(context);
        return ((12 as i32)).wrapping_neg();
    }
    kref_init((((&raw mut (*(ktimeline)).kref)) as *mut kref));
    snprintf((((&raw mut (*(ktimeline)).name)) as *mut u8), (32u64), ((b"%s_%u-%.15s(%d)-%.15s(%d)\0".as_ptr()) as *const u8), (*((*(context)).device)).name, (*(context)).id, (((&raw mut (*((*(get_current())).group_leader)).comm)) as *mut u8), (*((*(get_current())).group_leader)).pid, (((&raw mut (*(get_current())).comm)) as *mut u8), (*(get_current())).pid);
    (*(ktimeline)).fence_context = dma_fence_context_alloc((((1 as i32)) as u32));
    (*(ktimeline)).last_timestamp = (0 as u32);
    INIT_LIST_HEAD((((&raw mut (*(ktimeline)).child_list_head)) as *mut list_head));
    {
        spinlock_check((((&raw mut (*(ktimeline)).lock)) as *mut spinlock));
        (*((((&raw mut (*(ktimeline)).lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
    }
    (*(ktimeline)).device = (*(context)).device;
    (*(ktimeline)).context = context;
    (*(context)).ktimeline = ktimeline;
    return (0 as i32);
}

// source line 637
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_sync_timeline_signal(mut ktimeline: *mut kgsl_sync_timeline, mut timestamp: u32) {
    let mut flags: u64 = 0 as u64;
    let mut kfence: *mut kgsl_sync_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_sync_fence);
    let mut next: *mut kgsl_sync_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_sync_fence);
    if (!((kref_get_unless_zero((((&raw mut (*(ktimeline)).kref)) as *mut kref))) != 0)) {
        return;
    }
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(ktimeline)).lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    if ((timestamp_cmp(timestamp, (*(ktimeline)).last_timestamp)) > ((0 as i32))) {
        (*(ktimeline)).last_timestamp = timestamp;
    }
    {
        { { let __v: *mut kgsl_sync_fence = { {
}
((((((((*((((&raw mut (*(ktimeline)).child_list_head)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((80 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_sync_fence) }; kfence = __v; __v }; { let __v: *mut kgsl_sync_fence = { {
}
(((((((((*(kfence)).child_list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((80 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_sync_fence) }; next = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut kgsl_sync_fence = next; kfence = __v; __v }; { let __v: *mut kgsl_sync_fence = { {
}
(((((((((*(next)).child_list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((80 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_sync_fence) }; next = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(kfence)).child_list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(ktimeline)).child_list_head)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if dma_fence_is_signaled_locked((((&raw mut (*(kfence)).fence)) as *mut dma_fence)) {
                list_del_init((((&raw mut (*(kfence)).child_list)) as *mut list_head));
                dma_fence_put((((&raw mut (*(kfence)).fence)) as *mut dma_fence));
            }
        }
    }
    spin_unlock_irqrestore((((&raw mut (*(ktimeline)).lock)) as *mut spinlock), flags);
    kgsl_sync_timeline_put(ktimeline);
}

// source line 662
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_sync_timeline_detach(mut ktimeline: *mut kgsl_sync_timeline) {
    let mut flags: u64 = 0 as u64;
    let mut context: *mut kgsl_context = (*(ktimeline)).context;
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(ktimeline)).lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    (*(ktimeline)).context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context);
    spin_unlock_irqrestore((((&raw mut (*(ktimeline)).lock)) as *mut spinlock), flags);
    kgsl_context_put(context);
}

// source line 674
unsafe extern "C" fn kgsl_sync_timeline_destroy(mut kref: *mut kref) {
    let mut ktimeline: *mut kgsl_sync_timeline = { {
}
(((((((kref) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_sync_timeline) };
    kfree(((ktimeline) as *const core::ffi::c_void));
}

// source line 682
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_sync_timeline_put(mut ktimeline: *mut kgsl_sync_timeline) {
    if !(ktimeline).is_null() {
        kref_put((((&raw mut (*(ktimeline)).kref)) as *mut kref), Some(kgsl_sync_timeline_destroy));
    }
}

// source line 697
unsafe extern "C" fn kgsl_sync_fence_callback(mut fence: *mut dma_fence, mut cb: *mut dma_fence_cb) {
    let mut kcb: *mut kgsl_sync_fence_cb = ((cb) as *mut kgsl_sync_fence_cb);
    (((*(kcb)).func).unwrap_unchecked())((*(kcb)).r#priv);
}

// source line 705
#[unsafe(no_mangle)]
pub unsafe extern "C" fn is_kgsl_fence(mut f: *mut dma_fence) -> bool {
    if (((*(f)).ops) == ((((&raw const (kgsl_sync_fence_ops))) as *const dma_fence_ops))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 713
unsafe extern "C" fn kgsl_count_hw_fences(mut event: *mut kgsl_drawobj_sync_event, mut fence: *mut dma_fence) {
    let mut syncobj: *mut kgsl_drawobj_sync = (*(event)).syncobj;
    let mut max_hw_fence: u32 = (*((*(event)).device)).max_syncobj_hw_fence_count;
    if ((((((*(syncobj)).flags) as u64)) & ((1 as u64)))) != 0 {
        return;
    }
    if (!(kgsl_is_hw_fence(fence))) {
        if (!(dma_fence_is_signaled(fence))) {
            { let __lp = ((&raw mut (*(syncobj)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as u64)) as u32))); *__lp = __nv; __nv };
        }
        return;
    }
    if (!(!((*(syncobj)).hw_fences).is_null())) {
        (*(syncobj)).hw_fences = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof(((max_hw_fence) as u64), (16u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof(((max_hw_fence) as u64), (16u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut kgsl_drawobj_sync_hw_fence);
        if (!(!((*(syncobj)).hw_fences).is_null())) {
            { let __lp = ((&raw mut (*(syncobj)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as u64)) as u32))); *__lp = __nv; __nv };
            return;
        }
    }
    if (((*(syncobj)).num_hw_fence) < (max_hw_fence)) {
        ((*((*(syncobj)).hw_fences).wrapping_offset(({ let __lp = ((&raw mut (*(syncobj)).num_hw_fence)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize))).fence = fence;
    } else {
        { let __lp = ((&raw mut (*(syncobj)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as u64)) as u32))); *__lp = __nv; __nv };
    }
}

// source line 745
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_get_fence_name(mut f: *mut dma_fence, mut name: *mut u8, mut max_size: u32) {
    __rcu_read_lock();
    scnprintf(name, ((max_size) as u64), ((b"%s %s: %llu\0".as_ptr()) as *const u8), dma_fence_driver_name(f), dma_fence_timeline_name(f), (*(f)).seqno);
    __rcu_read_unlock();
}

// source line 750
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_get_fence_info(mut event: *mut kgsl_drawobj_sync_event) {
    let mut num_fences: u32 = 0 as u32;
    let mut fence: *mut dma_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence);
    let mut fences: *mut *mut dma_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut dma_fence);
    let mut array: *mut dma_fence_array = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence_array);
    let mut info_ptr: *mut event_fence_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut event_fence_info);
    let mut i: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut f: *mut dma_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence);
    let mut fi: *mut fence_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fence_info);
    '__lbl_count: {
        info_ptr = (((*(event)).r#priv) as *mut event_fence_info);
        fence = (*((*(event)).handle)).fence;
        array = to_dma_fence_array(fence);
        if ((array) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence_array))) {
            num_fences = (*(array)).num_fences;
            fences = (*(array)).fences;
        } else {
            num_fences = (((1 as i32)) as u32);
            fences = (((&raw mut (fence))) as *mut *mut dma_fence);
        }
        if (!(!(info_ptr).is_null())) {
            break '__lbl_count;
        }
        (*(info_ptr)).fences = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof(((num_fences) as u64), (74u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof(((num_fences) as u64), (74u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut fence_info);
        if (((*(info_ptr)).fences) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut fence_info))) {
            break '__lbl_count;
        }
        (*(info_ptr)).num_fences = ((num_fences) as i32);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (num_fences))) { break '__kf_loop_1; }
                f = (*(fences).wrapping_offset((i) as isize));
                fi = (((((*(info_ptr)).fences).wrapping_offset((i) as isize))) as *mut fence_info);
                kgsl_get_fence_name(f, (((&raw mut (*(fi)).name)) as *mut u8), (((74u64)) as u32));
                kgsl_count_hw_fences(event, f);
            }
        }
        return;
    } // label: count
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (num_fences))) { break '__kf_loop_2; }
            kgsl_count_hw_fences(event, (*(fences).wrapping_offset((i) as isize)));
        }
    }
}

// source line 794
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_sync_fence_async_wait(mut fd: i32, mut func: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> bool>, mut r#priv: *mut core::ffi::c_void) -> *mut kgsl_sync_fence_cb {
    let mut kcb: *mut kgsl_sync_fence_cb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_sync_fence_cb);
    let mut fence: *mut dma_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence);
    let mut status: i32 = 0 as i32;
    fence = sync_file_get_fence(fd);
    if ((fence) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence))) {
        return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut kgsl_sync_fence_cb);
    }
    kcb = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((48u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((48u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut kgsl_sync_fence_cb);
    if ((kcb) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_sync_fence_cb))) {
        dma_fence_put(fence);
        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut kgsl_sync_fence_cb);
    }
    (*(kcb)).fence = fence;
    (*(kcb)).r#priv = r#priv;
    (*(kcb)).func = func;
    status = dma_fence_add_callback(fence, (((&raw mut (*(kcb)).fence_cb)) as *mut dma_fence_cb), Some(kgsl_sync_fence_callback));
    if (status) != 0 {
        kfree(((kcb) as *const core::ffi::c_void));
        if (!(dma_fence_is_signaled(fence))) {
            kcb = ((__kforge_err_ptr((((status) as i64)) as i64)) as *mut kgsl_sync_fence_cb);
        } else {
            kcb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_sync_fence_cb);
        }
        dma_fence_put(fence);
    }
    return kcb;
}

// source line 835
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_sync_fence_async_cancel(mut kcb: *mut kgsl_sync_fence_cb) {
    if ((kcb) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_sync_fence_cb))) {
        return;
    }
    dma_fence_remove_callback((*(kcb)).fence, (((&raw mut (*(kcb)).fence_cb)) as *mut dma_fence_cb));
}

// source line 860
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_ioctl_syncsource_create(mut dev_priv: *mut kgsl_device_private, mut cmd: u32, mut data: *mut core::ffi::c_void) -> i64 {
    let mut syncsource: *mut kgsl_syncsource = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_syncsource);
    let mut param: *mut kgsl_syncsource_create = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_syncsource_create);
    let mut ret: i32 = 0 as i32;
    let mut id: i32 = 0 as i32;
    let mut private: *mut kgsl_process_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_process_private);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        syncsource = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_syncsource);
        param = ((data) as *mut kgsl_syncsource_create);
        ret = ((22 as i32)).wrapping_neg();
        id = (0 as i32);
        private = (*(dev_priv)).process_priv;
        if (!((kgsl_process_private_get(private)) != 0)) {
            return ((ret) as i64);
        }
        syncsource = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((72u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((72u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut kgsl_syncsource);
        if ((syncsource) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_syncsource))) {
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        kref_init((((&raw mut (*(syncsource)).refcount)) as *mut kref));
        snprintf((((&raw mut (*(syncsource)).name)) as *mut u8), (32u64), ((b"kgsl-syncsource-pid-%d\0".as_ptr()) as *const u8), (*((*(get_current())).group_leader)).pid);
        (*(syncsource)).private = private;
        INIT_LIST_HEAD((((&raw mut (*(syncsource)).child_list_head)) as *mut list_head));
        {
            spinlock_check((((&raw mut (*(syncsource)).lock)) as *mut spinlock));
            (*((((&raw mut (*(syncsource)).lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
        }
        idr_preload((3264 as u32));
        spin_lock((((&raw mut (*(private)).syncsource_lock)) as *mut spinlock));
        id = idr_alloc((((&raw mut (*(private)).syncsource_idr)) as *mut idr), ((syncsource) as *mut core::ffi::c_void), (1 as i32), (0 as i32), (10240 as u32));
        if ((id) > ((0 as i32))) {
            (*(syncsource)).id = id;
            (*(param)).id = ((id) as u32);
            ret = (0 as i32);
        } else {
            ret = id;
        }
        spin_unlock((((&raw mut (*(private)).syncsource_lock)) as *mut spinlock));
        idr_preload_end();
    } // label: out
    if (ret) != 0 {
        kgsl_process_private_put(private);
        kfree(((syncsource) as *const core::ffi::c_void));
    }
    return ((ret) as i64);
    0 as i64
}

// source line 909
unsafe extern "C" fn kgsl_syncsource_get(mut private: *mut kgsl_process_private, mut id: i32) -> *mut kgsl_syncsource {
    let mut result: i32 = (0 as i32);
    let mut syncsource: *mut kgsl_syncsource = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_syncsource);
    spin_lock((((&raw mut (*(private)).syncsource_lock)) as *mut spinlock));
    syncsource = ((idr_find((((((&raw mut (*(private)).syncsource_idr)) as *mut idr)) as *const idr), ((id) as u64))) as *mut kgsl_syncsource);
    if !(syncsource).is_null() {
        result = kref_get_unless_zero((((&raw mut (*(syncsource)).refcount)) as *mut kref));
    }
    spin_unlock((((&raw mut (*(private)).syncsource_lock)) as *mut spinlock));
    return (if (result) != 0 { syncsource } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_syncsource) });
}

// source line 925
unsafe extern "C" fn kgsl_syncsource_destroy(mut kref: *mut kref) {
    let mut syncsource: *mut kgsl_syncsource = { {
}
(((((((kref) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_syncsource) };
    let mut private: *mut kgsl_process_private = (*(syncsource)).private;
    kgsl_process_private_put(private);
    kfree(((syncsource) as *const core::ffi::c_void));
}

// source line 939
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_syncsource_put(mut syncsource: *mut kgsl_syncsource) {
    if !(syncsource).is_null() {
        kref_put((((&raw mut (*(syncsource)).refcount)) as *mut kref), Some(kgsl_syncsource_destroy));
    }
}

// source line 945
unsafe extern "C" fn kgsl_syncsource_cleanup(mut private: *mut kgsl_process_private, mut syncsource: *mut kgsl_syncsource) {
    let mut sfence: *mut kgsl_syncsource_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_syncsource_fence);
    let mut next: *mut kgsl_syncsource_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_syncsource_fence);
    let mut flags: u64 = 0 as u64;
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(syncsource)).lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    {
        { { let __v: *mut kgsl_syncsource_fence = { {
}
((((((((*((((&raw mut (*(syncsource)).child_list_head)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_syncsource_fence) }; sfence = __v; __v }; { let __v: *mut kgsl_syncsource_fence = { {
}
(((((((((*(sfence)).child_list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_syncsource_fence) }; next = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut kgsl_syncsource_fence = next; sfence = __v; __v }; { let __v: *mut kgsl_syncsource_fence = { {
}
(((((((((*(next)).child_list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_syncsource_fence) }; next = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(sfence)).child_list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(syncsource)).child_list_head)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            dma_fence_signal_locked((((&raw mut (*(sfence)).fence)) as *mut dma_fence));
            list_del_init((((&raw mut (*(sfence)).child_list)) as *mut list_head));
        }
    }
    spin_unlock_irqrestore((((&raw mut (*(syncsource)).lock)) as *mut spinlock), flags);
    kgsl_syncsource_put(syncsource);
}

// source line 966
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_ioctl_syncsource_destroy(mut dev_priv: *mut kgsl_device_private, mut cmd: u32, mut data: *mut core::ffi::c_void) -> i64 {
    let mut param: *mut kgsl_syncsource_destroy = ((data) as *mut kgsl_syncsource_destroy);
    let mut syncsource: *mut kgsl_syncsource = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_syncsource);
    let mut private: *mut kgsl_process_private = (*(dev_priv)).process_priv;
    spin_lock((((&raw mut (*(private)).syncsource_lock)) as *mut spinlock));
    syncsource = ((idr_find((((((&raw mut (*(private)).syncsource_idr)) as *mut idr)) as *const idr), (((*(param)).id) as u64))) as *mut kgsl_syncsource);
    if ((syncsource) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_syncsource))) {
        spin_unlock((((&raw mut (*(private)).syncsource_lock)) as *mut spinlock));
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (((*(syncsource)).id) != ((0 as i32))) {
        idr_remove((((&raw mut (*(private)).syncsource_idr)) as *mut idr), (((*(syncsource)).id) as u64));
        (*(syncsource)).id = (0 as i32);
    }
    spin_unlock((((&raw mut (*(private)).syncsource_lock)) as *mut spinlock));
    kgsl_syncsource_cleanup(private, syncsource);
    return (0 as i64);
}

// source line 991
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_ioctl_syncsource_create_fence(mut dev_priv: *mut kgsl_device_private, mut cmd: u32, mut data: *mut core::ffi::c_void) -> i64 {
    let mut param: *mut kgsl_syncsource_create_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_syncsource_create_fence);
    let mut syncsource: *mut kgsl_syncsource = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_syncsource);
    let mut ret: i32 = 0 as i32;
    let mut sfence: *mut kgsl_syncsource_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_syncsource_fence);
    let mut sync_file: *mut sync_file = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sync_file);
    let mut fd: i32 = 0 as i32;
    let mut flags: u64 = 0 as u64;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        param = ((data) as *mut kgsl_syncsource_create_fence);
        syncsource = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_syncsource);
        ret = ((22 as i32)).wrapping_neg();
        sfence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_syncsource_fence);
        sync_file = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sync_file);
        fd = ((1 as i32)).wrapping_neg();
        syncsource = kgsl_syncsource_get((*(dev_priv)).process_priv, (((*(param)).id) as i32));
        if ((syncsource) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_syncsource))) {
            break '__lbl_out;
        }
        sfence = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((88u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((88u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut kgsl_syncsource_fence);
        if ((sfence) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_syncsource_fence))) {
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        (*(sfence)).parent = syncsource;
        dma_fence_init((((&raw mut (*(sfence)).fence)) as *mut dma_fence), (((&raw const (kgsl_syncsource_fence_ops))) as *const dma_fence_ops), (((&raw mut (*(syncsource)).lock)) as *mut spinlock), dma_fence_context_alloc((((1 as i32)) as u32)), (((1 as i32)) as u64));
        sync_file = sync_file_create((((&raw mut (*(sfence)).fence)) as *mut dma_fence));
        if ((sync_file) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sync_file))) {
            { {
}
_dev_err((((*((*(dev_priv)).device)).dev) as *const device), ((b"Create sync_file failed\n\0".as_ptr()) as *const u8));
 };
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        fd = get_unused_fd_flags((0 as u32));
        if ((fd) < ((0 as i32))) {
            ret = ((9 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        ret = (0 as i32);
        fd_install(((fd) as u32), (*(sync_file)).file);
        (*(param)).fence_fd = fd;
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(syncsource)).lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        list_add_tail((((&raw mut (*(sfence)).child_list)) as *mut list_head), (((&raw mut (*(syncsource)).child_list_head)) as *mut list_head));
        spin_unlock_irqrestore((((&raw mut (*(syncsource)).lock)) as *mut spinlock), flags);
    } // label: out
    if !(sync_file).is_null() {
        dma_fence_put((((&raw mut (*(sfence)).fence)) as *mut dma_fence));
    }
    if (ret) != 0 {
        if !(sync_file).is_null() {
            fput((*(sync_file)).file);
        } else {
            if !(sfence).is_null() {
                dma_fence_put((((&raw mut (*(sfence)).fence)) as *mut dma_fence));
            } else {
                kgsl_syncsource_put(syncsource);
            }
        }
    }
    return ((ret) as i64);
    0 as i64
}

// source line 1066
unsafe extern "C" fn kgsl_syncsource_signal(mut syncsource: *mut kgsl_syncsource, mut fence: *mut dma_fence) -> i32 {
    let mut sfence: *mut kgsl_syncsource_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_syncsource_fence);
    let mut next: *mut kgsl_syncsource_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_syncsource_fence);
    let mut ret: i32 = ((22 as i32)).wrapping_neg();
    let mut flags: u64 = 0 as u64;
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(syncsource)).lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    {
        { { let __v: *mut kgsl_syncsource_fence = { {
}
((((((((*((((&raw mut (*(syncsource)).child_list_head)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_syncsource_fence) }; sfence = __v; __v }; { let __v: *mut kgsl_syncsource_fence = { {
}
(((((((((*(sfence)).child_list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_syncsource_fence) }; next = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut kgsl_syncsource_fence = next; sfence = __v; __v }; { let __v: *mut kgsl_syncsource_fence = { {
}
(((((((((*(next)).child_list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_syncsource_fence) }; next = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(sfence)).child_list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(syncsource)).child_list_head)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((fence) == ((((&raw mut (*(sfence)).fence)) as *mut dma_fence))) {
                dma_fence_signal_locked(fence);
                list_del_init((((&raw mut (*(sfence)).child_list)) as *mut list_head));
                ret = (0 as i32);
                break '__kf_loop_1;
            }
        }
    }
    spin_unlock_irqrestore((((&raw mut (*(syncsource)).lock)) as *mut spinlock), flags);
    return ret;
}

// source line 1091
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_ioctl_syncsource_signal_fence(mut dev_priv: *mut kgsl_device_private, mut cmd: u32, mut data: *mut core::ffi::c_void) -> i64 {
    let mut ret: i32 = 0 as i32;
    let mut param: *mut kgsl_syncsource_signal_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_syncsource_signal_fence);
    let mut syncsource: *mut kgsl_syncsource = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_syncsource);
    let mut fence: *mut dma_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence);
    '__lbl_out: {
        ret = ((22 as i32)).wrapping_neg();
        param = ((data) as *mut kgsl_syncsource_signal_fence);
        syncsource = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_syncsource);
        fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence);
        syncsource = kgsl_syncsource_get((*(dev_priv)).process_priv, (((*(param)).id) as i32));
        if ((syncsource) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_syncsource))) {
            break '__lbl_out;
        }
        fence = sync_file_get_fence((*(param)).fence_fd);
        if ((fence) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence))) {
            ret = ((9 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        ret = kgsl_syncsource_signal(syncsource, fence);
    } // label: out
    if !(fence).is_null() {
        dma_fence_put(fence);
    }
    if !(syncsource).is_null() {
        kgsl_syncsource_put(syncsource);
    }
    return ((ret) as i64);
    0 as i64
}

// source line 1119
unsafe extern "C" fn kgsl_syncsource_fence_release(mut fence: *mut dma_fence) {
    let mut sfence: *mut kgsl_syncsource_fence = ((fence) as *mut kgsl_syncsource_fence);
    kgsl_syncsource_signal((*(sfence)).parent, fence);
    kgsl_syncsource_put((*(sfence)).parent);
    kfree(((sfence) as *const core::ffi::c_void));
}

// source line 1133
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_syncsource_process_release_syncsources(mut private: *mut kgsl_process_private) {
    let mut syncsource: *mut kgsl_syncsource = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_syncsource);
    let mut next: i32 = (0 as i32);
    '__kf_loop_1: while ((1 as i32)) != 0 {
        spin_lock((((&raw mut (*(private)).syncsource_lock)) as *mut spinlock));
        syncsource = ((idr_get_next((((&raw mut (*(private)).syncsource_idr)) as *mut idr), (((&raw mut (next))) as *mut i32))) as *mut kgsl_syncsource);
        if ((syncsource) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_syncsource))) {
            spin_unlock((((&raw mut (*(private)).syncsource_lock)) as *mut spinlock));
            break '__kf_loop_1;
        }
        if (((*(syncsource)).id) != ((0 as i32))) {
            idr_remove((((&raw mut (*(private)).syncsource_idr)) as *mut idr), (((*(syncsource)).id) as u64));
            (*(syncsource)).id = (0 as i32);
        }
        spin_unlock((((&raw mut (*(private)).syncsource_lock)) as *mut spinlock));
        kgsl_syncsource_cleanup(private, syncsource);
        next = ((next).wrapping_add((1 as i32)));
    }
}

// source line 1159
unsafe extern "C" fn kgsl_syncsource_get_timeline_name(mut fence: *mut dma_fence) -> *const u8 {
    let mut sfence: *mut kgsl_syncsource_fence = ((fence) as *mut kgsl_syncsource_fence);
    let mut syncsource: *mut kgsl_syncsource = (*(sfence)).parent;
    return (((((&raw mut (*(syncsource)).name)) as *mut u8)) as *const u8);
}

// source line 1168
unsafe extern "C" fn kgsl_syncsource_enable_signaling(mut fence: *mut dma_fence) -> bool {
    return ((1 as i32)) != 0;
}

// source line 1173
unsafe extern "C" fn kgsl_syncsource_driver_name(mut fence: *mut dma_fence) -> *const u8 {
    return ((b"kgsl-syncsource-timeline\0".as_ptr()) as *const u8);
}

