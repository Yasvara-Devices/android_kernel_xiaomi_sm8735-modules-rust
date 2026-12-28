// ===========================================================================
// LAYER 1: Module Core Logic — kgsl
// Source: qcom/opensource/graphics-kernel/kgsl.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_msm_kgsl_t0_trace_gpu_work_period"]
    fn trace_gpu_work_period(gpu_id: u32, uid: u32, start_time_ns: u64, end_time_ns: u64, total_active_duration_ns: u64);
    #[link_name = "__kabi_wrap_msm_kgsl_t0_trace_kgsl_aux_command"]
    fn trace_kgsl_aux_command(drawctxt_id: u32, numcmds: u32, flags: u32, timestamp: u32);
    #[link_name = "__kabi_wrap_msm_kgsl_t0_trace_kgsl_constraint"]
    fn trace_kgsl_constraint(device: *mut kgsl_device, r#type: u32, value: u32, on: u32);
    #[link_name = "__kabi_wrap_msm_kgsl_t0_trace_kgsl_context_create"]
    fn trace_kgsl_context_create(device: *mut kgsl_device, context: *mut kgsl_context, flags: u32);
    #[link_name = "__kabi_wrap_msm_kgsl_t0_trace_kgsl_context_destroy"]
    fn trace_kgsl_context_destroy(device: *mut kgsl_device, context: *mut kgsl_context);
    #[link_name = "__kabi_wrap_msm_kgsl_t0_trace_kgsl_context_detach"]
    fn trace_kgsl_context_detach(device: *mut kgsl_device, context: *mut kgsl_context);
    #[link_name = "__kabi_wrap_msm_kgsl_t0_trace_kgsl_mem_alloc"]
    fn trace_kgsl_mem_alloc(mem_entry: *mut kgsl_mem_entry);
    #[link_name = "__kabi_wrap_msm_kgsl_t0_trace_kgsl_mem_free"]
    fn trace_kgsl_mem_free(mem_entry: *mut kgsl_mem_entry);
    #[link_name = "__kabi_wrap_msm_kgsl_t0_trace_kgsl_mem_map"]
    fn trace_kgsl_mem_map(mem_entry: *mut kgsl_mem_entry, fd: i32);
    #[link_name = "__kabi_wrap_msm_kgsl_t0_trace_kgsl_mem_mmap"]
    fn trace_kgsl_mem_mmap(mem_entry: *mut kgsl_mem_entry, useraddr: u64);
    #[link_name = "__kabi_wrap_msm_kgsl_t0_trace_kgsl_mem_sync_cache"]
    fn trace_kgsl_mem_sync_cache(mem_entry: *mut kgsl_mem_entry, offset: u64, length: u64, op: u32);
    #[link_name = "__kabi_wrap_msm_kgsl_t0_trace_kgsl_mem_sync_full_cache"]
    fn trace_kgsl_mem_sync_full_cache(num_bufs: u32, bulk_size: u64);
    #[link_name = "__kabi_wrap_msm_kgsl_t0_trace_kgsl_mem_timestamp_free"]
    fn trace_kgsl_mem_timestamp_free(device: *mut kgsl_device, mem_entry: *mut kgsl_mem_entry, id: u32, curr_ts: u32, free_ts: u32);
    #[link_name = "__kabi_wrap_msm_kgsl_t0_trace_kgsl_mem_timestamp_queue"]
    fn trace_kgsl_mem_timestamp_queue(device: *mut kgsl_device, mem_entry: *mut kgsl_mem_entry, id: u32, curr_ts: u32, free_ts: u32);
    #[link_name = "__kabi_wrap_msm_kgsl_t0_trace_kgsl_readtimestamp"]
    fn trace_kgsl_readtimestamp(device: *mut kgsl_device, context_id: u32, r#type: u32, timestamp: u32);
    #[link_name = "__kabi_wrap_msm_kgsl_t0_trace_kgsl_waittimestamp_entry"]
    fn trace_kgsl_waittimestamp_entry(device: *mut kgsl_device, context_id: u32, curr_ts: u32, wait_ts: u32, timeout: u32);
    #[link_name = "__kabi_wrap_msm_kgsl_t0_trace_kgsl_waittimestamp_exit"]
    fn trace_kgsl_waittimestamp_exit(device: *mut kgsl_device, curr_ts: u32, result: i32);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut kgsl_dmabuf_list: list_head = unsafe { { let mut __init: list_head = core::mem::zeroed();
__init.next = (((&raw mut (kgsl_dmabuf_list))) as *mut list_head);
__init.prev = (((&raw mut (kgsl_dmabuf_list))) as *mut list_head);
__init } };
    pub static mut kgsl_dmabuf_lock: spinlock = unsafe { { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init } };
    pub static kgsl_gpumem_vm_ops: vm_operations_struct = unsafe { { let mut __init: vm_operations_struct = core::mem::zeroed();
__init.open = Some(kgsl_gpumem_vm_open);
__init.fault = Some(kgsl_gpumem_vm_fault);
__init.close = Some(kgsl_gpumem_vm_close);
__init } };
    pub static mut memfree_lock: spinlock = unsafe { { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init } };
    pub static mut memfree: __anon_rec_2ea7bfa1e2f8 = unsafe { core::mem::zeroed() };
    pub static kgsl_dmabuf_ops: kgsl_memdesc_ops = unsafe { { let mut __init: kgsl_memdesc_ops = core::mem::zeroed();
__init.free = Some(kgsl_destroy_ion);
__init.put_gpuaddr = Some(kgsl_unmap_and_put_gpuaddr);
__init } };
    pub static kgsl_property_funcs: [__anon_rec_ca4274045f57; 9] = unsafe { { let mut __init: [__anon_rec_ca4274045f57; 9] = core::mem::zeroed();
__init[0].r#type = (8 as i32);
__init[0].func = Some(kgsl_prop_version);
__init[1].r#type = (9 as i32);
__init[1].func = Some(kgsl_prop_gpu_reset_stat);
__init[2].r#type = (35 as i32);
__init[2].func = Some(kgsl_prop_secure_buf_alignment);
__init[3].r#type = (36 as i32);
__init[3].func = Some(kgsl_prop_secure_ctxt_support);
__init[4].r#type = (39 as i32);
__init[4].func = Some(kgsl_prop_query_capabilities);
__init[5].r#type = (40 as i32);
__init[5].func = Some(kgsl_get_ctxt_properties);
__init[6].r#type = (44 as i32);
__init[6].func = Some(kgsl_get_gpu_va64_size);
__init[7].r#type = (49 as i32);
__init[7].func = Some(kgsl_get_gpu_secure_va_size);
__init[8].r#type = (50 as i32);
__init[8].func = Some(kgsl_get_gpu_secure_va_inuse);
__init } };
    pub static kgsl_usermem_ops: kgsl_memdesc_ops = unsafe { { let mut __init: kgsl_memdesc_ops = core::mem::zeroed();
__init.free = Some(kgsl_destroy_anon);
__init.put_gpuaddr = Some(kgsl_unmap_and_put_gpuaddr);
__init } };
    pub static kgsl_memstore_vm_ops: vm_operations_struct = unsafe { { let mut __init: vm_operations_struct = core::mem::zeroed();
__init.fault = Some(kgsl_memstore_vm_fault);
__init } };
    pub static kgsl_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.release = Some(kgsl_release);
__init.open = Some(kgsl_open);
__init.mmap = Some(kgsl_mmap);
__init.read = Some(kgsl_read);
__init.get_unmapped_area = Some(kgsl_get_unmapped_area);
__init.unlocked_ioctl = Some(kgsl_ioctl);
__init.compat_ioctl = Some(kgsl_compat_ioctl);
__init } };
    #[unsafe(no_mangle)]
    pub static mut kgsl_driver: kgsl_driver = unsafe { { let mut __init: kgsl_driver = core::mem::zeroed();
__init.process_mutex.owner.counter = (0 as i64);
__init.process_mutex.wait_lock.raw_lock.val.counter = (0 as i32);
__init.process_mutex.first_waiter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mutex_waiter);
__init.proclist_lock.raw_lock.cnts.counter = (0 as i32);
__init.proclist_lock.raw_lock.wait_lock.val.counter = (0 as i32);
__init.ptlock.rlock.raw_lock.val.counter = (0 as i32);
__init.wp_list_lock.rlock.raw_lock.val.counter = (0 as i32);
__init.devlock.owner.counter = (0 as i64);
__init.devlock.wait_lock.raw_lock.val.counter = (0 as i32);
__init.devlock.first_waiter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mutex_waiter);
__init.full_cache_threshold = (((16777216 as i32)) as u32);
__init.stats.vmalloc.counter = (0 as i64);
__init.stats.vmalloc_max.counter = (0 as i64);
__init.stats.page_alloc.counter = (0 as i64);
__init.stats.page_alloc_max.counter = (0 as i64);
__init.stats.coherent.counter = (0 as i64);
__init.stats.coherent_max.counter = (0 as i64);
__init.stats.secure.counter = (0 as i64);
__init.stats.secure_max.counter = (0 as i64);
__init.stats.mapped.counter = (0 as i64);
__init.stats.mapped_max.counter = (0 as i64);
__init } };
    pub static kgsl_gpu_sysfs_ops: sysfs_ops = unsafe { { let mut __init: sysfs_ops = core::mem::zeroed();
__init.show = Some(kgsl_gpu_sysfs_attr_show);
__init.store = Some(kgsl_gpu_sysfs_attr_store);
__init } };
    pub static mut kgsl_gpu_sysfs_ktype: kobj_type = unsafe { { let mut __init: kobj_type = core::mem::zeroed();
__init.sysfs_ops = (((&raw const (kgsl_gpu_sysfs_ops))) as *const sysfs_ops);
__init.release = Some(kgsl_gpu_sysfs_release);
__init } };
}
use __globals::kgsl_dmabuf_list;
use __globals::kgsl_dmabuf_lock;
use __globals::kgsl_gpumem_vm_ops;
use __globals::memfree_lock;
use __globals::memfree;
use __globals::kgsl_dmabuf_ops;
use __globals::kgsl_property_funcs;
use __globals::kgsl_usermem_ops;
use __globals::kgsl_memstore_vm_ops;
use __globals::kgsl_fops;
pub use __globals::kgsl_driver;
use __globals::kgsl_gpu_sysfs_ops;
use __globals::kgsl_gpu_sysfs_ktype;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_kgsl_gpu_frame_count: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad kgsl_gpu_frame_count ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_kgsl_add_rcu_notifier: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad kgsl_add_rcu_notifier ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_kgsl_del_rcu_notifier: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad kgsl_del_rcu_notifier ; .previous");

// source line 120
#[inline(always)]
unsafe extern "C" fn match_memfree_addr(mut entry: *mut memfree_entry, mut ptname: i32, mut gpuaddr: u64) -> bool {
    return (((((((*(entry)).ptname) == (ptname))) && ((((*(entry)).size) > ((0 as u64)))))) && (((((gpuaddr) >= ((*(entry)).gpuaddr))) && (((gpuaddr) < ((((*(entry)).gpuaddr).wrapping_add((*(entry)).size))))))));
}

// source line 128
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_memfree_find_entry(mut ptname: i32, mut gpuaddr: *mut u64, mut size: *mut u64, mut flags: *mut u64, mut pid: *mut i32) -> i32 {
    let mut ptr: i32 = 0 as i32;
    if (((memfree).list) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut memfree_entry))) {
        return (0 as i32);
    }
    spin_lock((((&raw mut (memfree_lock))) as *mut spinlock));
    ptr = (((memfree).head).wrapping_sub((1 as i32)));
    if ((ptr) < ((0 as i32))) {
        ptr = (511 as i32);
    }
    '__kf_loop_1: while ((ptr) != ((memfree).tail)) {
        let mut entry: *mut memfree_entry = (((((memfree).list).wrapping_offset((ptr) as isize))) as *mut memfree_entry);
        if match_memfree_addr(entry, ptname, (*(gpuaddr))) {
            (*(gpuaddr)) = (*(entry)).gpuaddr;
            (*(flags)) = (*(entry)).flags;
            (*(size)) = (*(entry)).size;
            (*(pid)) = (*(entry)).pid;
            spin_unlock((((&raw mut (memfree_lock))) as *mut spinlock));
            return (1 as i32);
        }
        ptr = ((ptr).wrapping_sub((1 as i32)));
        if ((ptr) < ((0 as i32))) {
            ptr = (511 as i32);
        }
    }
    spin_unlock((((&raw mut (memfree_lock))) as *mut spinlock));
    return (0 as i32);
}

// source line 166
unsafe extern "C" fn kgsl_memfree_purge(mut pagetable: *mut kgsl_pagetable, mut gpuaddr: u64, mut size: u64) {
    let mut ptname: i32 = (((if !(pagetable).is_null() { (*(pagetable)).name } else { (0 as u32) })) as i32);
    let mut i: i32 = 0 as i32;
    if (((memfree).list) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut memfree_entry))) {
        return;
    }
    spin_lock((((&raw mut (memfree_lock))) as *mut spinlock));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((512 as i32)))) { break '__kf_loop_1; }
            let mut entry: *mut memfree_entry = (((((memfree).list).wrapping_offset((i) as isize))) as *mut memfree_entry);
            if (((((*(entry)).ptname) != (ptname))) || ((((*(entry)).size) == ((0 as u64))))) {
                continue '__kf_loop_1;
            }
            if ((((gpuaddr) > ((*(entry)).gpuaddr))) && (((gpuaddr) < ((((*(entry)).gpuaddr).wrapping_add((*(entry)).size)))))) {
                (*(entry)).size = ((gpuaddr).wrapping_sub((*(entry)).gpuaddr));
            } else {
                if ((gpuaddr) <= ((*(entry)).gpuaddr)) {
                    if ((((((gpuaddr).wrapping_add(size))) > ((*(entry)).gpuaddr))) && (((((gpuaddr).wrapping_add(size))) < ((((*(entry)).gpuaddr).wrapping_add((*(entry)).size)))))) {
                        (*(entry)).gpuaddr = ((gpuaddr).wrapping_add(size));
                    } else {
                        if ((((gpuaddr).wrapping_add(size))) >= ((((*(entry)).gpuaddr).wrapping_add((*(entry)).size)))) {
                            (*(entry)).size = (0 as u64);
                        }
                    }
                }
            }
        }
    }
    spin_unlock((((&raw mut (memfree_lock))) as *mut spinlock));
}

// source line 200
unsafe extern "C" fn kgsl_memfree_add(mut pid: i32, mut ptname: i32, mut gpuaddr: u64, mut size: u64, mut flags: u64) {
    let mut entry: *mut memfree_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut memfree_entry);
    if (((memfree).list) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut memfree_entry))) {
        return;
    }
    spin_lock((((&raw mut (memfree_lock))) as *mut spinlock));
    entry = (((((memfree).list).wrapping_offset(((memfree).head) as isize))) as *mut memfree_entry);
    (*(entry)).pid = pid;
    (*(entry)).ptname = ptname;
    (*(entry)).gpuaddr = gpuaddr;
    (*(entry)).size = size;
    (*(entry)).flags = flags;
    (memfree).head = { let __a: i32 = (((memfree).head).wrapping_add((1 as i32))); let __b: i32 = (512 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b };
    if (((memfree).head) == ((memfree).tail)) {
        (memfree).tail = { let __a: i32 = (((memfree).tail).wrapping_add((1 as i32))); let __b: i32 = (512 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b };
    }
    spin_unlock((((&raw mut (memfree_lock))) as *mut spinlock));
}

// source line 227
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_readtimestamp(mut device: *mut kgsl_device, mut r#priv: *mut core::ffi::c_void, mut r#type: u32, mut timestamp: *mut u32) -> i32 {
    if !(device).is_null() {
        return (((*((*(device)).ftbl)).readtimestamp).unwrap_unchecked())(device, r#priv, r#type, timestamp);
    }
    return ((22 as i32)).wrapping_neg();
}

// source line 237
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_context_type(mut r#type: i32) -> *const u8 {
    if ((r#type) == ((1 as i32))) {
        return ((b"GL\0".as_ptr()) as *const u8);
    } else {
        if ((r#type) == ((2 as i32))) {
            return ((b"CL\0".as_ptr()) as *const u8);
        } else {
            if ((r#type) == ((3 as i32))) {
                return ((b"C2D\0".as_ptr()) as *const u8);
            } else {
                if ((r#type) == ((4 as i32))) {
                    return ((b"RS\0".as_ptr()) as *const u8);
                } else {
                    if ((r#type) == ((5 as i32))) {
                        return ((b"VK\0".as_ptr()) as *const u8);
                    }
                }
            }
        }
    }
    return ((b"ANY\0".as_ptr()) as *const u8);
}

// source line 253
unsafe extern "C" fn kgsl_mem_entry_create() -> *mut kgsl_mem_entry {
    let mut entry: *mut kgsl_mem_entry = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((376u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((376u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut kgsl_mem_entry);
    if ((entry) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry))) {
        kref_init((((&raw mut (*(entry)).refcount)) as *mut kref));
        kref_get((((&raw mut (*(entry)).refcount)) as *mut kref));
        atomic_set((((&raw mut (*(entry)).map_count)) as *mut atomic_t), (0 as i32));
        atomic_set((((&raw mut (*(entry)).vbo_count)) as *mut atomic_t), (0 as i32));
    }
    return entry;
}

// source line 268
unsafe extern "C" fn add_dmabuf_list(mut __loc_metadata: *mut kgsl_dma_buf_meta) {
    let mut device: *mut kgsl_device = ((dev_get_drvdata((((*((*(__loc_metadata)).attach)).dev) as *const device))) as *mut kgsl_device);
    let mut dle: *mut dmabuf_list_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dmabuf_list_entry);
    let mut page: *mut page = sg_page((*((*(__loc_metadata)).table)).sgl);
    spin_lock((((&raw mut (kgsl_dmabuf_lock))) as *mut spinlock));
    {
        dle = { {
}
((((((((*((((&raw mut (kgsl_dmabuf_list))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dmabuf_list_entry) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut dmabuf_list_entry = { {
}
(((((((((*(dle)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dmabuf_list_entry) }; dle = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(dle)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (kgsl_dmabuf_list))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(dle)).firstpage) == (page)) {
                (*(__loc_metadata)).dle = dle;
                list_add((((&raw mut (*(__loc_metadata)).node)) as *mut list_head), (((&raw mut (*(dle)).dmabuf_list)) as *mut list_head));
                spin_unlock((((&raw mut (kgsl_dmabuf_lock))) as *mut spinlock));
                return;
            }
        }
    }
    dle = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((40u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((40u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut dmabuf_list_entry);
    if !(dle).is_null() {
        (*(dle)).firstpage = page;
        INIT_LIST_HEAD((((&raw mut (*(dle)).dmabuf_list)) as *mut list_head));
        list_add((((&raw mut (*(dle)).node)) as *mut list_head), (((&raw mut (kgsl_dmabuf_list))) as *mut list_head));
        (*(__loc_metadata)).dle = dle;
        list_add((((&raw mut (*(__loc_metadata)).node)) as *mut list_head), (((&raw mut (*(dle)).dmabuf_list)) as *mut list_head));
        kgsl_trace_gpu_mem_total(device, ((((*((*(__loc_metadata)).entry)).memdesc).size) as i64));
    }
    spin_unlock((((&raw mut (kgsl_dmabuf_lock))) as *mut spinlock));
}

// source line 308
unsafe extern "C" fn remove_dmabuf_list(mut __loc_metadata: *mut kgsl_dma_buf_meta) {
    let mut device: *mut kgsl_device = ((dev_get_drvdata((((*((*(__loc_metadata)).attach)).dev) as *const device))) as *mut kgsl_device);
    let mut dle: *mut dmabuf_list_entry = (*(__loc_metadata)).dle;
    if (!(!(dle).is_null())) {
        return;
    }
    spin_lock((((&raw mut (kgsl_dmabuf_lock))) as *mut spinlock));
    list_del((((&raw mut (*(__loc_metadata)).node)) as *mut list_head));
    if (list_empty((((((&raw mut (*(dle)).dmabuf_list)) as *mut list_head)) as *const list_head))) != 0 {
        list_del((((&raw mut (*(dle)).node)) as *mut list_head));
        kfree(((dle) as *const core::ffi::c_void));
        kgsl_trace_gpu_mem_total(device, (((((*((*(__loc_metadata)).entry)).memdesc).size).wrapping_neg()) as i64));
    }
    spin_unlock((((&raw mut (kgsl_dmabuf_lock))) as *mut spinlock));
}

// source line 328
unsafe extern "C" fn kgsl_destroy_ion(mut memdesc: *mut kgsl_memdesc) {
    let mut entry: *mut kgsl_mem_entry = { {
}
(((((((memdesc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_mem_entry) };
    let mut __loc_metadata: *mut kgsl_dma_buf_meta = (((*(entry)).priv_data) as *mut kgsl_dma_buf_meta);
    if ((((((atomic_read((((((&raw mut (*(memdesc)).r#priv)) as *mut atomic_t)) as *const atomic_t))) as u64)) & ((8 as u64)))) != ((0 as u64))) {
        return;
    }
    if ((__loc_metadata) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_dma_buf_meta))) {
        remove_dmabuf_list(__loc_metadata);
        dma_buf_unmap_attachment_unlocked((*(__loc_metadata)).attach, (*(memdesc)).sgt, (0 as u32));
        dma_buf_detach((*(__loc_metadata)).dmabuf, (*(__loc_metadata)).attach);
        dma_buf_put((*(__loc_metadata)).dmabuf);
        kfree(((__loc_metadata) as *const core::ffi::c_void));
    }
    (*(memdesc)).sgt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table);
    (*(entry)).priv_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
}

// source line 360
unsafe extern "C" fn kgsl_destroy_anon(mut memdesc: *mut kgsl_memdesc) {
    let mut i: i32 = (0 as i32);
    let mut j: i32 = 0 as i32;
    let mut sg: *mut scatterlist = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scatterlist);
    let mut page: *mut page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut page);
    if ((((((atomic_read((((((&raw mut (*(memdesc)).r#priv)) as *mut atomic_t)) as *const atomic_t))) as u64)) & ((8 as u64)))) != ((0 as u64))) {
        return;
    }
    {
        { { let __v: i32 = (0 as i32); i = __v; __v }; { let __v: *mut scatterlist = (*((*(memdesc)).sgt)).sgl; sg = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __v: *mut scatterlist = sg_next(sg); sg = __v; __v } }; }
            if !(((((i) as u32)) < ((*((*(memdesc)).sgt)).nents))) { break '__kf_loop_1; }
            page = sg_page(sg);
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as u32)) < ((((*(sg)).length) >> (((12 as i32)) as u32))))) { break '__kf_loop_2; }
                    if (!(((((*(memdesc)).flags) & ((16777216 as u64)))) != 0)) {
                        set_page_dirty_lock((page).wrapping_offset((j) as isize));
                    }
                    put_page((page).wrapping_offset((j) as isize));
                }
            }
        }
    }
    sg_free_table((*(memdesc)).sgt);
    kfree((((*(memdesc)).sgt) as *const core::ffi::c_void));
    (*(memdesc)).sgt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table);
}

// source line 394
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_mem_entry_destroy(mut kref: *mut kref) {
    let mut entry: *mut kgsl_mem_entry = { {
}
(((((((kref) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_mem_entry) };
    let mut memtype: u32 = 0 as u32;
    if ((entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry))) {
        return;
    }
    memtype = kgsl_memdesc_usermem_type((((((&raw mut (*(entry)).memdesc)) as *mut kgsl_memdesc)) as *const kgsl_memdesc));
    if (!((((((*(entry)).memdesc).flags) & ((17179869184 as u64)))) != 0)) {
        atomic64_sub(((((*(entry)).memdesc).size) as i64), (((&raw mut ((*((((&raw mut (*((*(entry)).r#priv)).stats)) as *mut __anon_rec_f0e69463cffa)).wrapping_offset((memtype) as isize))).cur)) as *mut atomic64_t));
    }
    kgsl_mem_entry_detach_process(entry);
    if ((memtype) != ((0 as u32))) {
        atomic_long_sub(((((*(entry)).memdesc).size) as i64), (((&raw mut ((kgsl_driver).stats).mapped)) as *mut atomic64_t));
    }
    kgsl_sharedmem_free((((&raw mut (*(entry)).memdesc)) as *mut kgsl_memdesc));
    kfree(((entry) as *const core::ffi::c_void));
}

// source line 428
unsafe extern "C" fn _deferred_destroy(mut work: *mut work_struct) {
    let mut entry: *mut kgsl_mem_entry = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((336 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_mem_entry) };
    kgsl_mem_entry_destroy((((&raw mut (*(entry)).refcount)) as *mut kref));
}

// source line 436
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_mem_entry_destroy_deferred(mut kref: *mut kref) {
    let mut entry: *mut kgsl_mem_entry = { {
}
(((((((kref) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_mem_entry) };
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        {
            __init_work((((&raw mut (*(entry)).work)) as *mut work_struct), (0 as i32));
            (*((((&raw mut (*(entry)).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(entry)).work)) as *mut work_struct))).entry)) as *mut list_head));
            (*((((&raw mut (*(entry)).work)) as *mut work_struct))).func = Some(_deferred_destroy);
        }
    }
    queue_work((kgsl_driver).lockless_workqueue, (((&raw mut (*(entry)).work)) as *mut work_struct));
}

// source line 446
unsafe extern "C" fn _deferred_context_destroy(mut work: *mut work_struct) {
    let mut context: *mut kgsl_context = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((336 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_context) };
    kgsl_context_destroy((((&raw mut (*(context)).refcount)) as *mut kref));
}

// source line 454
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_context_destroy_deferred(mut kref: *mut kref) {
    let mut context: *mut kgsl_context = { {
}
(((((((kref) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_context) };
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        {
            __init_work((((&raw mut (*(context)).deferred_destroy_ws)) as *mut work_struct), (0 as i32));
            (*((((&raw mut (*(context)).deferred_destroy_ws)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(context)).deferred_destroy_ws)) as *mut work_struct))).entry)) as *mut list_head));
            (*((((&raw mut (*(context)).deferred_destroy_ws)) as *mut work_struct))).func = Some(_deferred_context_destroy);
        }
    }
    queue_work((kgsl_driver).lockless_workqueue, (((&raw mut (*(context)).deferred_destroy_ws)) as *mut work_struct));
}

// source line 464
unsafe extern "C" fn kgsl_mem_entry_commit_process(mut entry: *mut kgsl_mem_entry) {
    if (!(!(entry).is_null())) {
        return;
    }
    spin_lock((((&raw mut (*((*(entry)).r#priv)).mem_lock)) as *mut spinlock));
    idr_replace((((&raw mut (*((*(entry)).r#priv)).mem_idr)) as *mut idr), ((entry) as *mut core::ffi::c_void), (((*(entry)).id) as u64));
    spin_unlock((((&raw mut (*((*(entry)).r#priv)).mem_lock)) as *mut spinlock));
}

// source line 474
unsafe extern "C" fn kgsl_mem_entry_attach_to_process(mut device: *mut kgsl_device, mut process: *mut kgsl_process_private, mut entry: *mut kgsl_mem_entry) -> i32 {
    let mut memdesc: *mut kgsl_memdesc = (((&raw mut (*(entry)).memdesc)) as *mut kgsl_memdesc);
    let mut ret: i32 = 0 as i32;
    let mut id: i32 = 0 as i32;
    ret = kgsl_process_private_get(process);
    if (!((ret) != 0)) {
        return ((9 as i32)).wrapping_neg();
    }
    if (((!(kgsl_memdesc_use_cpu_map(((memdesc) as *const kgsl_memdesc))))) && (((kgsl_mmu_get_mmutype(device)) != ((((1 as i32)) as u32))))) {
        let mut pagetable: *mut kgsl_pagetable = (if (((kgsl_memdesc_is_secured(((memdesc) as *const kgsl_memdesc))) as i32)) != 0 { ((*(device)).mmu).securepagetable } else { (*(process)).pagetable });
        ret = kgsl_mmu_get_gpuaddr(pagetable, memdesc);
        if (ret) != 0 {
            kgsl_process_private_put(process);
            return ret;
        }
    }
    idr_preload((3264 as u32));
    spin_lock((((&raw mut (*(process)).mem_lock)) as *mut spinlock));
    id = idr_alloc((((&raw mut (*(process)).mem_idr)) as *mut idr), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (1 as i32), (0 as i32), (10240 as u32));
    spin_unlock((((&raw mut (*(process)).mem_lock)) as *mut spinlock));
    idr_preload_end();
    if ((id) < ((0 as i32))) {
        if (!(kgsl_memdesc_use_cpu_map(((memdesc) as *const kgsl_memdesc)))) {
            kgsl_mmu_put_gpuaddr((*(memdesc)).pagetable, memdesc);
        }
        kgsl_process_private_put(process);
        return id;
    }
    (*(entry)).id = ((id) as u32);
    (*(entry)).r#priv = process;
    return (0 as i32);
}

// source line 524
unsafe extern "C" fn kgsl_mem_entry_attach_and_map(mut device: *mut kgsl_device, mut process: *mut kgsl_process_private, mut entry: *mut kgsl_mem_entry) -> i32 {
    let mut memdesc: *mut kgsl_memdesc = (((&raw mut (*(entry)).memdesc)) as *mut kgsl_memdesc);
    let mut ret: i32 = kgsl_mem_entry_attach_to_process(device, process, entry);
    if (ret) != 0 {
        return ret;
    }
    if ((*(memdesc)).gpuaddr) != 0 {
        ret = kgsl_mmu_map((*(memdesc)).pagetable, memdesc);
        if (ret) != 0 {
            kgsl_mem_entry_detach_process(entry);
            return ret;
        }
    }
    kgsl_memfree_purge((*(memdesc)).pagetable, (*(memdesc)).gpuaddr, (*(memdesc)).size);
    return ret;
}

// source line 556
unsafe extern "C" fn kgsl_mem_entry_detach_process(mut entry: *mut kgsl_mem_entry) {
    if ((entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry))) {
        return;
    }
    spin_lock((((&raw mut (*((*(entry)).r#priv)).mem_lock)) as *mut spinlock));
    if (((*(entry)).id) != ((0 as u32))) {
        idr_remove((((&raw mut (*((*(entry)).r#priv)).mem_idr)) as *mut idr), (((*(entry)).id) as u64));
    }
    (*(entry)).id = (0 as u32);
    spin_unlock((((&raw mut (*((*(entry)).r#priv)).mem_lock)) as *mut spinlock));
    kgsl_sharedmem_put_gpuaddr((((&raw mut (*(entry)).memdesc)) as *mut kgsl_memdesc));
    if ((((((atomic_read((((((&raw mut ((*(entry)).memdesc).r#priv)) as *mut atomic_t)) as *const atomic_t))) as u64)) & ((2048 as u64)))) != ((0 as u64))) {
        atomic_sub(((((*(entry)).memdesc).page_count) as i32), (((&raw mut (*((*(entry)).r#priv)).unpinned_page_count)) as *mut atomic_t));
    }
    kgsl_process_private_put((*(entry)).r#priv);
    (*(entry)).r#priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_process_private);
}

// source line 584
unsafe extern "C" fn kgsl_context_debug_info(mut device: *mut kgsl_device) {
    let mut context: *mut kgsl_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context);
    let mut p: *mut kgsl_process_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_process_private);
    let mut next: i32 = 0 as i32;
    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (3000 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
    if (!((___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"kgsl_context_debug_info\0".as_ptr()) as *const u8))) != 0)) {
        return;
    }
    { {
}
_dev_info((((*(device)).dev) as *const device), ((b"KGSL active contexts:\n\0".as_ptr()) as *const u8));
 };
    { {
}
_dev_info((((*(device)).dev) as *const device), ((b"pid      process         total    attached   detached\n\0".as_ptr()) as *const u8));
 };
    _raw_read_lock((((&raw mut (kgsl_driver).proclist_lock)) as *mut rwlock));
    _raw_read_lock((((&raw mut (*(device)).context_lock)) as *mut rwlock));
    {
        p = { {
}
((((((((*((((&raw mut (kgsl_driver).process_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((80 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_process_private) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut kgsl_process_private = { {
}
(((((((((*(p)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((80 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_process_private) }; p = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(p)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (kgsl_driver).process_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            let mut total_contexts: i32 = (0 as i32);
            let mut num_detached: i32 = (0 as i32);
            {
                next = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = next; let __nv = __old.wrapping_add((((1 as u32)) as i32)); next = __nv; __nv }; }
                    if !((({ let __v: *mut kgsl_context = ((idr_get_next((((&raw mut (*(device)).context_idr)) as *mut idr), (((&raw mut (next))) as *mut i32))) as *mut kgsl_context); context = __v; __v }) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context)))) { break '__kf_loop_2; }
                    if (((*(context)).proc_priv) == (p)) {
                        { let __old = total_contexts; let __nv = (__old).wrapping_add(1); total_contexts = __nv; __old };
                        if kgsl_context_detached(context) {
                            { let __old = num_detached; let __nv = (__old).wrapping_add(1); num_detached = __nv; __old };
                        }
                    }
                }
            }
            { {
}
_dev_info((((*(device)).dev) as *const device), ((b"%-8u %-15.15s %-8d %-10d %-10d\n\0".as_ptr()) as *const u8), pid_nr((*(p)).pid), (((&raw mut (*(p)).comm)) as *mut u8), total_contexts, ((total_contexts).wrapping_sub(num_detached)), num_detached);
 };
        }
    }
    _raw_read_unlock((((&raw mut (*(device)).context_lock)) as *mut rwlock));
    _raw_read_unlock((((&raw mut (kgsl_driver).proclist_lock)) as *mut rwlock));
}

// source line 637
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_context_dump(mut context: *mut kgsl_context) {
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    if ((_kgsl_context_get(context)) == ((0 as i32))) {
        return;
    }
    device = (*(context)).device;
    if kgsl_context_detached(context) {
        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"  context[%u]: context detached\n\0".as_ptr()) as *const u8), (*(context)).id);
 };
    } else {
        if ((((match ((*((*(device)).ftbl)).drawctxt_dump) { Some(__f) => __f as usize, None => 0usize }) as u64)) != ((0 as u64))) {
            (((*((*(device)).ftbl)).drawctxt_dump).unwrap_unchecked())(device, context);
        }
    }
    kgsl_context_put(context);
}

// source line 656
unsafe extern "C" fn _kgsl_get_context_id(mut device: *mut kgsl_device) -> i32 {
    let mut id: i32 = 0 as i32;
    idr_preload((3264 as u32));
    _raw_write_lock((((&raw mut (*(device)).context_lock)) as *mut rwlock));
    id = idr_alloc((((&raw mut (*(device)).context_idr)) as *mut idr), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (1 as i32), (((812 as u64)) as i32), (10240 as u32));
    _raw_write_unlock((((&raw mut (*(device)).context_lock)) as *mut rwlock));
    idr_preload_end();
    return id;
}

// source line 684
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_context_init(mut dev_priv: *mut kgsl_device_private, mut context: *mut kgsl_context) -> i32 {
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut ret: i32 = 0 as i32;
    let mut id: i32 = 0 as i32;
    let mut proc_priv: *mut kgsl_process_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_process_private);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_out: {
        device = (*(dev_priv)).device;
        ret = (0 as i32);
        proc_priv = (*(dev_priv)).process_priv;
        spin_lock((((&raw mut (*(proc_priv)).ctxt_count_lock)) as *mut spinlock));
        if ((atomic_read((((((&raw mut (*(proc_priv)).ctxt_count)) as *mut atomic_t)) as *const atomic_t))) > ((200 as i32))) {
            { {
}
_dev_err((((*(device)).dev) as *const device), ((b"Per process context limit reached for pid %u\n\0".as_ptr()) as *const u8), pid_nr((*(proc_priv)).pid));
 };
            spin_unlock((((&raw mut (*(proc_priv)).ctxt_count_lock)) as *mut spinlock));
            kgsl_context_debug_info(device);
            return ((28 as i32)).wrapping_neg();
        }
        atomic_inc((((&raw mut (*(proc_priv)).ctxt_count)) as *mut atomic_t));
        spin_unlock((((&raw mut (*(proc_priv)).ctxt_count_lock)) as *mut spinlock));
        id = _kgsl_get_context_id(device);
        if ((id) == (((28 as i32)).wrapping_neg())) {
            kthread_flush_worker((*(device)).events_worker);
            id = _kgsl_get_context_id(device);
        }
        if ((id) < ((0 as i32))) {
            if ((id) == (((28 as i32)).wrapping_neg())) {
                { {
}
_dev_warn((((*(device)).dev) as *const device), ((b"cannot have more than %zu contexts due to memstore limitation\n\0".as_ptr()) as *const u8), (813 as u64));
 };
                kgsl_context_debug_info(device);
            }
            atomic_dec((((&raw mut (*(proc_priv)).ctxt_count)) as *mut atomic_t));
            return id;
        }
        (*(context)).id = ((id) as u32);
        {
            __mutex_init((((&raw mut (*(context)).fault_lock)) as *mut mutex), ((b"&context->fault_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
        }
        INIT_LIST_HEAD((((&raw mut (*(context)).faults)) as *mut list_head));
        kref_init((((&raw mut (*(context)).refcount)) as *mut kref));
        if (!((kgsl_process_private_get(proc_priv)) != 0)) {
            ret = ((9 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        (*(context)).device = device;
        (*(context)).dev_priv = dev_priv;
        (*(context)).proc_priv = proc_priv;
        (*(context)).tid = task_pid_nr(get_current());
        ret = kgsl_sync_timeline_create(context);
        if (ret) != 0 {
            kgsl_process_private_put(proc_priv);
            break '__lbl_out;
        }
        kgsl_add_event_group(device, (((&raw mut (*(context)).events)) as *mut kgsl_event_group), context, Some(kgsl_readtimestamp), ((context) as *mut core::ffi::c_void), ((b"context-%d\0".as_ptr()) as *const u8), id);
    } // label: out
    if (ret) != 0 {
        atomic_dec((((&raw mut (*(proc_priv)).ctxt_count)) as *mut atomic_t));
        _raw_write_lock((((&raw mut (*(device)).context_lock)) as *mut rwlock));
        idr_remove((((&raw mut (*(device)).context_idr)) as *mut idr), ((id) as u64));
        _raw_write_unlock((((&raw mut (*(device)).context_lock)) as *mut rwlock));
    }
    return ret;
    0 as i32
}

// source line 771
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_free_faults(mut context: *mut kgsl_context) {
    let mut p: *mut kgsl_fault_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_fault_node);
    let mut tmp: *mut kgsl_fault_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_fault_node);
    if (!(((((*(context)).flags) & ((((1073741824 as i32)) as u32)))) != 0)) {
        return;
    }
    {
        { { let __v: *mut kgsl_fault_node = { {
}
((((((((*((((&raw mut (*(context)).faults)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_fault_node) }; p = __v; __v }; { let __v: *mut kgsl_fault_node = { {
}
(((((((((*(p)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_fault_node) }; tmp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut kgsl_fault_node = tmp; p = __v; __v }; { let __v: *mut kgsl_fault_node = { {
}
(((((((((*(tmp)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_fault_node) }; tmp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(p)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(context)).faults)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            list_del((((&raw mut (*(p)).node)) as *mut list_head));
            kfree((((*(p)).r#priv) as *const core::ffi::c_void));
            kfree(((p) as *const core::ffi::c_void));
        }
    }
}

// source line 796
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_context_detach(mut context: *mut kgsl_context) {
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    if ((context) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context))) {
        return;
    }
    device = (*(context)).device;
    (((*((*(device)).ftbl)).dequeue_recurring_cmd).unwrap_unchecked())(device, context);
    if test_and_set_bit((((1 as i32)) as i64), (((((&raw mut (*(context)).r#priv)) as *mut u64)) as *mut u64)) {
        return;
    }
    trace_kgsl_context_detach(device, context);
    (((*((*((*(context)).device)).ftbl)).drawctxt_detach).unwrap_unchecked())(context);
    kgsl_cancel_events(device, (((&raw mut (*(context)).events)) as *mut kgsl_event_group));
    kgsl_del_event_group(device, (((&raw mut (*(context)).events)) as *mut kgsl_event_group));
    kgsl_sync_timeline_detach((*(context)).ktimeline);
    kgsl_context_put(context);
}

// source line 833
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_context_destroy(mut kref: *mut kref) {
    let mut context: *mut kgsl_context = { {
}
(((((((kref) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_context) };
    let mut device: *mut kgsl_device = (*(context)).device;
    trace_kgsl_context_destroy(device, context);
    {
        if core::hint::unlikely((!(kgsl_context_detached(context)))) {
            __kabi_asm_msm_kgsl_kgsl_1();
            {
                {
                }
                core::hint::unreachable_unchecked();
            }
        }
    }
    kgsl_free_faults(context);
    kgsl_sync_timeline_put((*(context)).ktimeline);
    _raw_write_lock((((&raw mut (*(device)).context_lock)) as *mut rwlock));
    if (((*(context)).id) != ((4294967295 as u32))) {
        kgsl_sharedmem_writel((((*(device)).memstore) as *const kgsl_memdesc), (((((*(context)).id) as u64)).wrapping_mul((40u64))), (0 as u32));
        kgsl_sharedmem_writel((((*(device)).memstore) as *const kgsl_memdesc), (((((((*(context)).id) as u64)).wrapping_mul((40u64)))).wrapping_add((8 as u64))), (0 as u32));
        if (((*(context)).id) == ((((*(device)).pwrctrl).constraint).owner_id)) {
            trace_kgsl_constraint(device, (((*(device)).pwrctrl).constraint).r#type, ((*(device)).pwrctrl).active_pwrlevel, (0 as u32));
            (((*(device)).pwrctrl).constraint).r#type = (0 as u32);
        }
        atomic_dec((((&raw mut (*((*(context)).proc_priv)).ctxt_count)) as *mut atomic_t));
        idr_remove((((&raw mut (*(device)).context_idr)) as *mut idr), (((*(context)).id) as u64));
        (*(context)).id = (4294967295 as u32);
    }
    _raw_write_unlock((((&raw mut (*(device)).context_lock)) as *mut rwlock));
    kgsl_process_private_put((*(context)).proc_priv);
    (((*((*(device)).ftbl)).drawctxt_destroy).unwrap_unchecked())(context);
}

// source line 878
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_get_device(mut dev_idx: i32) -> *mut kgsl_device {
    let mut i: i32 = 0 as i32;
    let mut ret: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    mutex_lock((((&raw mut (kgsl_driver).devlock)) as *mut mutex));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((1 as u64)))) { break '__kf_loop_1; }
            if ((!((*((((&raw mut (kgsl_driver).devp)) as *mut *mut kgsl_device)).wrapping_offset((i) as isize))).is_null()) && ((((*((*((((&raw mut (kgsl_driver).devp)) as *mut *mut kgsl_device)).wrapping_offset((i) as isize)))).id) == (((dev_idx) as u32))))) {
                ret = (*((((&raw mut (kgsl_driver).devp)) as *mut *mut kgsl_device)).wrapping_offset((i) as isize));
                break '__kf_loop_1;
            }
        }
    }
    mutex_unlock((((&raw mut (kgsl_driver).devlock)) as *mut mutex));
    return ret;
}

// source line 896
unsafe extern "C" fn kgsl_get_minor(mut minor: i32) -> *mut kgsl_device {
    let mut ret: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    if ((((minor) < ((0 as i32)))) || (((((minor) as u64)) >= ((1 as u64))))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    }
    mutex_lock((((&raw mut (kgsl_driver).devlock)) as *mut mutex));
    ret = (*((((&raw mut (kgsl_driver).devp)) as *mut *mut kgsl_device)).wrapping_offset((minor) as isize));
    mutex_unlock((((&raw mut (kgsl_driver).devlock)) as *mut mutex));
    return ret;
}

// source line 916
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_check_timestamp(mut device: *mut kgsl_device, mut context: *mut kgsl_context, mut timestamp: u32) -> bool {
    let mut ts_processed: u32 = 0 as u32;
    kgsl_readtimestamp(device, ((context) as *mut core::ffi::c_void), (((2 as i32)) as u32), (((&raw mut (ts_processed))) as *mut u32));
    return ((timestamp_cmp(ts_processed, timestamp)) >= ((0 as i32)));
}

// source line 927
unsafe extern "C" fn kgsl_work_period_release(mut kref: *mut kref) {
    let mut wp: *mut gpu_work_period = { {
}
(((((((kref) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut gpu_work_period) };
    spin_lock((((&raw mut (kgsl_driver).wp_list_lock)) as *mut spinlock));
    if (!((list_empty((((((&raw mut (*(wp)).list)) as *mut list_head)) as *const list_head))) != 0)) {
        list_del_init((((&raw mut (*(wp)).list)) as *mut list_head));
    }
    spin_unlock((((&raw mut (kgsl_driver).wp_list_lock)) as *mut spinlock));
    kfree(((wp) as *const core::ffi::c_void));
}

// source line 940
unsafe extern "C" fn kgsl_put_work_period(mut wp: *mut gpu_work_period) {
    if (!(IS_ERR_OR_NULL(((wp) as *const core::ffi::c_void)))) {
        kref_put((((&raw mut (*(wp)).refcount)) as *mut kref), Some(kgsl_work_period_release));
    }
}

// source line 955
unsafe extern "C" fn kgsl_destroy_process_private(mut kref: *mut kref) {
    let mut private: *mut kgsl_process_private = { {
}
(((((((kref) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((44 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_process_private) };
    kgsl_put_work_period((*(private)).period);
    mutex_lock((((&raw mut (kgsl_driver).process_mutex)) as *mut mutex));
    debugfs_remove((*(private)).debug_root);
    kobject_put((((&raw mut (*(private)).kobj_memtype)) as *mut kobject));
    kobject_put((((&raw mut (*(private)).kobj)) as *mut kobject));
    if (((*((*(private)).pagetable)).name) != ((0 as u32))) {
        kgsl_mmu_detach_pagetable((*(private)).pagetable);
    }
    _raw_write_lock((((&raw mut (kgsl_driver).proclist_lock)) as *mut rwlock));
    list_del((((&raw mut (*(private)).list)) as *mut list_head));
    _raw_write_unlock((((&raw mut (kgsl_driver).proclist_lock)) as *mut rwlock));
    mutex_unlock((((&raw mut (kgsl_driver).process_mutex)) as *mut mutex));
    kfree((((*(private)).cmdline) as *const core::ffi::c_void));
    put_pid((*(private)).pid);
    mmdrop((*(private)).mm);
    idr_destroy((((&raw mut (*(private)).mem_idr)) as *mut idr));
    idr_destroy((((&raw mut (*(private)).syncsource_idr)) as *mut idr));
    if (((*((*(private)).pagetable)).name) != ((0 as u32))) {
        kgsl_mmu_putpagetable((*(private)).pagetable);
    }
    kfree(((private) as *const core::ffi::c_void));
}

// source line 998
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_process_private_put(mut private: *mut kgsl_process_private) {
    if !(private).is_null() {
        kref_put((((&raw mut (*(private)).refcount)) as *mut kref), Some(kgsl_destroy_process_private));
    }
}

// source line 1010
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_process_private_find(mut pid: i32) -> *mut kgsl_process_private {
    let mut p: *mut kgsl_process_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_process_private);
    let mut private: *mut kgsl_process_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_process_private);
    _raw_read_lock((((&raw mut (kgsl_driver).proclist_lock)) as *mut rwlock));
    {
        p = { {
}
((((((((*((((&raw mut (kgsl_driver).process_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((80 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_process_private) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut kgsl_process_private = { {
}
(((((((((*(p)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((80 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_process_private) }; p = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(p)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (kgsl_driver).process_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((pid_nr((*(p)).pid)) == (pid)) {
                if (kgsl_process_private_get(p)) != 0 {
                    private = p;
                }
                break '__kf_loop_1;
            }
        }
    }
    _raw_read_unlock((((&raw mut (kgsl_driver).proclist_lock)) as *mut rwlock));
    return private;
}

// source line 1027
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_work_period_update(mut device: *mut kgsl_device, mut period: *mut gpu_work_period, mut active: u64) {
    spin_lock((((&raw mut (*(device)).work_period_lock)) as *mut spinlock));
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(period)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(period)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(period)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        { let __lp = ((&raw mut (*(period)).active)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(active); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(period)).cmds)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    spin_unlock((((&raw mut (*(device)).work_period_lock)) as *mut spinlock));
}

// source line 1038
unsafe extern "C" fn _defer_work_period_put(mut work: *mut work_struct) {
    let mut wp: *mut gpu_work_period = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut gpu_work_period) };
    kgsl_put_work_period(wp);
}

// source line 1048
unsafe extern "C" fn _log_gpu_work_events(mut work: *mut work_struct) {
    let mut device: *mut kgsl_device = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((6544 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_device) };
    let mut wp: *mut gpu_work_period = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gpu_work_period);
    let mut active_time: u64 = 0 as u64;
    let mut restart: bool = ((0 as i32)) != 0;
    spin_lock((((&raw mut (*(device)).work_period_lock)) as *mut spinlock));
    ((*(device)).gpu_period).end = ktime_get_ns();
    spin_lock((((&raw mut (kgsl_driver).wp_list_lock)) as *mut spinlock));
    {
        wp = { {
}
((((((((*((((&raw mut (kgsl_driver).wp_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut gpu_work_period) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut gpu_work_period = { {
}
(((((((((*(wp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut gpu_work_period) }; wp = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(wp)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (kgsl_driver).wp_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wp)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(wp)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(wp)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                continue '__kf_loop_1;
            }
            active_time = (((*(wp)).active).wrapping_mul((((10000 as i32)) as u64)));
            { let mut __base: u32 = (((192 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = active_time; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
active_time = { let __a: u64 = active_time; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem };
            active_time = { let mut __UNIQUE_ID_x__900: u64 = active_time;
let mut __UNIQUE_ID_y__901: u64 = ((((*(device)).gpu_period).end).wrapping_sub(((*(device)).gpu_period).begin));
(if ((__UNIQUE_ID_x__900) < (__UNIQUE_ID_y__901)) { __UNIQUE_ID_x__900 } else { __UNIQUE_ID_y__901 }) };
            if (active_time) != 0 {
                trace_gpu_work_period((((1 as i32)) as u32), (*(wp)).uid, ((*(device)).gpu_period).begin, ((*(device)).gpu_period).end, active_time);
            }
            (*(wp)).active = (0 as u64);
            (*(wp)).cmds = (0 as u32);
            atomic_set((((&raw mut (*(wp)).frames)) as *mut atomic_t), (0 as i32));
            {
                {
                }
                core::arch::asm!("dmb ishst", options(nostack));
            }
            if (!((atomic_read((((((&raw mut (*(wp)).active_cmds)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
                (if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wp)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { { generic___clear_bit((0 as u64), (((((&raw mut (*(wp)).flags)) as *mut u64)) as *mut u64)); } } else { { generic___clear_bit((0 as u64), (((((&raw mut (*(wp)).flags)) as *mut u64)) as *mut u64)); } });
                queue_work((kgsl_driver).lockless_workqueue, (((&raw mut (*(wp)).defer_ws)) as *mut work_struct));
            } else {
                restart = ((1 as i32)) != 0;
            }
        }
    }
    spin_unlock((((&raw mut (kgsl_driver).wp_list_lock)) as *mut spinlock));
    if restart {
        mod_timer((((&raw mut (*(device)).work_period_timer)) as *mut timer_list), ((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_add(msecs_to_jiffies((((900 as i32)) as u32)))));
        ((*(device)).gpu_period).begin = ((*(device)).gpu_period).end;
    } else {
        memset((((((&raw mut (*(device)).gpu_period)) as *mut __anon_rec_18bc5087d746)) as *mut core::ffi::c_void), (0 as i32), (16u64));
        (if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(device)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { { generic___clear_bit((0 as u64), (((((&raw mut (*(device)).flags)) as *mut u64)) as *mut u64)); } } else { { generic___clear_bit((0 as u64), (((((&raw mut (*(device)).flags)) as *mut u64)) as *mut u64)); } });
    }
    spin_unlock((((&raw mut (*(device)).work_period_lock)) as *mut spinlock));
}

// source line 1116
unsafe extern "C" fn kgsl_work_period_timer(mut t: *mut timer_list) {
    let mut device: *mut kgsl_device = { {
}
(((((((t) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((6496 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_device) };
    queue_work((kgsl_driver).lockless_workqueue, (((&raw mut (*(device)).work_period_ws)) as *mut work_struct));
}

// source line 1123
unsafe extern "C" fn kgsl_get_work_period(mut uid: u32) -> *mut gpu_work_period {
    let mut wp: *mut gpu_work_period = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gpu_work_period);
    spin_lock((((&raw mut (kgsl_driver).wp_list_lock)) as *mut spinlock));
    {
        wp = { {
}
((((((((*((((&raw mut (kgsl_driver).wp_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut gpu_work_period) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut gpu_work_period = { {
}
(((((((((*(wp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut gpu_work_period) }; wp = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(wp)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (kgsl_driver).wp_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((((uid) == ((*(wp)).uid))) && ((kref_get_unless_zero((((&raw mut (*(wp)).refcount)) as *mut kref))) != 0)) {
                spin_unlock((((&raw mut (kgsl_driver).wp_list_lock)) as *mut spinlock));
                return wp;
            }
        }
    }
    wp = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((96u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((96u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut gpu_work_period);
    if (!(!(wp).is_null())) {
        spin_unlock((((&raw mut (kgsl_driver).wp_list_lock)) as *mut spinlock));
        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut gpu_work_period);
    }
    kref_init((((&raw mut (*(wp)).refcount)) as *mut kref));
    (*(wp)).uid = uid;
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        {
            __init_work((((&raw mut (*(wp)).defer_ws)) as *mut work_struct), (0 as i32));
            (*((((&raw mut (*(wp)).defer_ws)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(wp)).defer_ws)) as *mut work_struct))).entry)) as *mut list_head));
            (*((((&raw mut (*(wp)).defer_ws)) as *mut work_struct))).func = Some(_defer_work_period_put);
        }
    }
    list_add((((&raw mut (*(wp)).list)) as *mut list_head), (((&raw mut (kgsl_driver).wp_list)) as *mut list_head));
    spin_unlock((((&raw mut (kgsl_driver).wp_list_lock)) as *mut spinlock));
    return wp;
}

// source line 1150
unsafe extern "C" fn kgsl_process_private_new(mut device: *mut kgsl_device) -> *mut kgsl_process_private {
    let mut private: *mut kgsl_process_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_process_private);
    let mut cur_pid: *mut pid = get_task_pid((*(get_current())).group_leader, (0 as u32));
    {
        private = { {
}
((((((((*((((&raw mut (kgsl_driver).process_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((80 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_process_private) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut kgsl_process_private = { {
}
(((((((((*(private)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((80 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_process_private) }; private = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(private)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (kgsl_driver).process_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(private)).pid) == (cur_pid)) {
                if (!((kgsl_process_private_get(private)) != 0)) {
                    private = ((__kforge_err_ptr((((((17 as i32)).wrapping_neg()) as i64)) as i64)) as *mut kgsl_process_private);
                } else {
                    mutex_lock((((&raw mut (*(private)).private_mutex)) as *mut mutex));
                    { let __lp = ((&raw mut (*(private)).fd_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    mutex_unlock((((&raw mut (*(private)).private_mutex)) as *mut mutex));
                }
                put_pid(cur_pid);
                return private;
            }
        }
    }
    private = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((584u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((584u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut kgsl_process_private);
    if ((private) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_process_private))) {
        put_pid(cur_pid);
        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut kgsl_process_private);
    }
    (*(private)).period = kgsl_get_work_period(({ (*((*(get_current())).cred)).uid }).val);
    if __kforge_is_err((((*(private)).period) as *const core::ffi::c_void)) {
        let mut err: i32 = ((__kforge_ptr_err((((*(private)).period) as *const core::ffi::c_void))) as i32);
        kfree(((private) as *const core::ffi::c_void));
        return ((__kforge_err_ptr((((err) as i64)) as i64)) as *mut kgsl_process_private);
    }
    kref_init((((&raw mut (*(private)).refcount)) as *mut kref));
    (*(private)).fd_count = (1 as i32);
    (*(private)).pid = cur_pid;
    (*(private)).mm = (*(get_current())).mm;
    mmgrab((*(get_current())).mm);
    { {
    {
    }
}
{ let mut __dst: *mut u8 = (((&raw mut (*(private)).comm)) as *mut u8);
let mut __src: *const u8 = (((((&raw mut (*((*(get_current())).group_leader)).comm)) as *mut u8)) as *const u8);
let mut __count: u64 = (16 as u64);
let mut __wrote: i64 = sized_strscpy(__dst, __src, __count);
if ((((__wrote) >= ((0 as i64)))) && (((((__wrote) as u64)) < (__count)))) {
    memset(((((__dst).wrapping_offset((__wrote) as isize)).wrapping_offset(((1 as i32)) as isize)) as *mut core::ffi::c_void), (0 as i32), ((((__count).wrapping_sub(((__wrote) as u64)))).wrapping_sub((((1 as i32)) as u64))));
}
__wrote };
(((&raw mut (*(private)).comm)) as *mut u8) };
    (*(private)).cmdline = kstrdup_quotable_cmdline(get_current(), (3264 as u32));
    {
        spinlock_check((((&raw mut (*(private)).mem_lock)) as *mut spinlock));
        (*((((&raw mut (*(private)).mem_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
    }
    {
        spinlock_check((((&raw mut (*(private)).syncsource_lock)) as *mut spinlock));
        (*((((&raw mut (*(private)).syncsource_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
    }
    {
        spinlock_check((((&raw mut (*(private)).ctxt_count_lock)) as *mut spinlock));
        (*((((&raw mut (*(private)).ctxt_count_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(private)).private_mutex)) as *mut mutex), ((b"&private->private_mutex\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    idr_init((((&raw mut (*(private)).mem_idr)) as *mut idr));
    idr_init((((&raw mut (*(private)).syncsource_idr)) as *mut idr));
    kgsl_reclaim_proc_private_init(private);
    (*(private)).pagetable = kgsl_mmu_getpagetable((((&raw mut (*(device)).mmu)) as *mut kgsl_mmu), ((pid_nr(cur_pid)) as u64));
    if __kforge_is_err((((*(private)).pagetable) as *const core::ffi::c_void)) {
        let mut err: i32 = ((__kforge_ptr_err((((*(private)).pagetable) as *const core::ffi::c_void))) as i32);
        kgsl_put_work_period((*(private)).period);
        idr_destroy((((&raw mut (*(private)).mem_idr)) as *mut idr));
        idr_destroy((((&raw mut (*(private)).syncsource_idr)) as *mut idr));
        put_pid((*(private)).pid);
        mmdrop((*(private)).mm);
        kfree(((private) as *const core::ffi::c_void));
        private = ((__kforge_err_ptr((((err) as i64)) as i64)) as *mut kgsl_process_private);
        return private;
    }
    kgsl_process_init_sysfs(device, private);
    kgsl_process_init_debugfs(private);
    _raw_write_lock((((&raw mut (kgsl_driver).proclist_lock)) as *mut rwlock));
    list_add((((&raw mut (*(private)).list)) as *mut list_head), (((&raw mut (kgsl_driver).process_list)) as *mut list_head));
    _raw_write_unlock((((&raw mut (kgsl_driver).proclist_lock)) as *mut rwlock));
    return private;
}

// source line 1243
unsafe extern "C" fn process_release_memory(mut private: *mut kgsl_process_private) {
    let mut entry: *mut kgsl_mem_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry);
    let mut next: i32 = (0 as i32);
    '__kf_loop_1: while ((1 as i32)) != 0 {
        spin_lock((((&raw mut (*(private)).mem_lock)) as *mut spinlock));
        entry = ((idr_get_next((((&raw mut (*(private)).mem_idr)) as *mut idr), (((&raw mut (next))) as *mut i32))) as *mut kgsl_mem_entry);
        if ((entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry))) {
            spin_unlock((((&raw mut (*(private)).mem_lock)) as *mut spinlock));
            break '__kf_loop_1;
        }
        if (!(((*(entry)).pending_free) != 0)) {
            (*(entry)).pending_free = (1 as i32);
            spin_unlock((((&raw mut (*(private)).mem_lock)) as *mut spinlock));
            kgsl_mem_entry_put(entry);
        } else {
            spin_unlock((((&raw mut (*(private)).mem_lock)) as *mut spinlock));
        }
        next = ((next).wrapping_add((1 as i32)));
    }
}

// source line 1272
unsafe extern "C" fn kgsl_process_private_close(mut dev_priv: *mut kgsl_device_private, mut private: *mut kgsl_process_private) {
    mutex_lock((((&raw mut (*(private)).private_mutex)) as *mut mutex));
    if (({ let __lp = ((&raw mut (*(private)).fd_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __nv }) > ((0 as i32))) {
        mutex_unlock((((&raw mut (*(private)).private_mutex)) as *mut mutex));
        kgsl_process_private_put(private);
        return;
    }
    process_release_memory(private);
    kgsl_syncsource_process_release_syncsources(private);
    mutex_unlock((((&raw mut (*(private)).private_mutex)) as *mut mutex));
    kgsl_process_private_put(private);
}

// source line 1297
unsafe extern "C" fn _process_private_open(mut device: *mut kgsl_device) -> *mut kgsl_process_private {
    let mut private: *mut kgsl_process_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_process_private);
    mutex_lock((((&raw mut (kgsl_driver).process_mutex)) as *mut mutex));
    private = kgsl_process_private_new(device);
    mutex_unlock((((&raw mut (kgsl_driver).process_mutex)) as *mut mutex));
    return private;
}

// source line 1309
unsafe extern "C" fn kgsl_process_private_open(mut device: *mut kgsl_device) -> *mut kgsl_process_private {
    let mut private: *mut kgsl_process_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_process_private);
    let mut i: i32 = 0 as i32;
    private = _process_private_open(device);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((PTR_ERR_OR_ZERO(((private) as *const core::ffi::c_void))) == (((17 as i32)).wrapping_neg()))) && (((i) < ((50 as i32)))))) { break '__kf_loop_1; }
            usleep_range((((10 as i32)) as u64), (((100 as i32)) as u64));
            private = _process_private_open(device);
        }
    }
    return private;
}

// source line 1330
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_gpu_frame_count(mut pid: i32, mut frame_count: *mut u64) -> i32 {
    let mut p: *mut kgsl_process_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_process_private);
    if (!(!(frame_count).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    p = kgsl_process_private_find(pid);
    if (!(!(p).is_null())) {
        return ((2 as i32)).wrapping_neg();
    }
    (*(frame_count)) = ((atomic64_read((((((&raw mut (*(p)).frame_count)) as *mut atomic64_t)) as *const atomic64_t))) as u64);
    kgsl_process_private_put(p);
    return (0 as i32);
}

// source line 1348
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_add_rcu_notifier(mut nb: *mut notifier_block) -> i32 {
    let mut device: *mut kgsl_device = kgsl_get_device((0 as i32));
    if (!(!(device).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    return srcu_notifier_chain_register((((&raw mut (*(device)).nh)) as *mut srcu_notifier_head), nb);
}

// source line 1359
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_del_rcu_notifier(mut nb: *mut notifier_block) -> i32 {
    let mut device: *mut kgsl_device = kgsl_get_device((0 as i32));
    if (!(!(device).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    return srcu_notifier_chain_unregister((((&raw mut (*(device)).nh)) as *mut srcu_notifier_head), nb);
}

// source line 1370
unsafe extern "C" fn kgsl_close_device(mut device: *mut kgsl_device) -> i32 {
    let mut result: i32 = (0 as i32);
    mutex_lock((((&raw mut (*(device)).file_mutex)) as *mut mutex));
    if (((*(device)).open_count) == ((1 as i32))) {
        mutex_lock((((&raw mut (*(device)).mutex)) as *mut mutex));
        result = (((*((*(device)).ftbl)).last_close).unwrap_unchecked())(device);
        mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
    }
    { let __lp = ((&raw mut (*(device)).open_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    mutex_unlock((((&raw mut (*(device)).file_mutex)) as *mut mutex));
    return result;
}

// source line 1397
unsafe extern "C" fn device_release_contexts(mut dev_priv: *mut kgsl_device_private) {
    let mut device: *mut kgsl_device = (*(dev_priv)).device;
    let mut context: *mut kgsl_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context);
    let mut next: i32 = (0 as i32);
    let mut result: i32 = (0 as i32);
    '__kf_loop_1: while ((1 as i32)) != 0 {
        _raw_read_lock((((&raw mut (*(device)).context_lock)) as *mut rwlock));
        context = ((idr_get_next((((&raw mut (*(device)).context_idr)) as *mut idr), (((&raw mut (next))) as *mut i32))) as *mut kgsl_context);
        if ((context) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context))) {
            _raw_read_unlock((((&raw mut (*(device)).context_lock)) as *mut rwlock));
            break '__kf_loop_1;
        } else {
            if (((*(context)).dev_priv) == (dev_priv)) {
                result = _kgsl_context_get(context);
            }
        }
        _raw_read_unlock((((&raw mut (*(device)).context_lock)) as *mut rwlock));
        if (result) != 0 {
            kgsl_context_detach(context);
            kgsl_context_put(context);
            result = (0 as i32);
        }
        next = ((next).wrapping_add((1 as i32)));
    }
}

// source line 1430
unsafe extern "C" fn kgsl_release(mut inodep: *mut inode, mut filep: *mut file) -> i32 {
    let mut dev_priv: *mut kgsl_device_private = (((*(filep)).private_data) as *mut kgsl_device_private);
    let mut device: *mut kgsl_device = (*(dev_priv)).device;
    let mut result: i32 = 0 as i32;
    (*(filep)).private_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    device_release_contexts(dev_priv);
    kgsl_process_private_close(dev_priv, (*(dev_priv)).process_priv);
    (((*((*(device)).ftbl)).device_private_destroy).unwrap_unchecked())(dev_priv);
    result = kgsl_close_device(device);
    pm_runtime_put((((&raw mut (*((*(device)).pdev)).dev)) as *mut device));
    return result;
}

// source line 1453
unsafe extern "C" fn kgsl_open_device(mut device: *mut kgsl_device) -> i32 {
    let mut result: i32 = 0 as i32;
    '__lbl_out: {
        result = (0 as i32);
        mutex_lock((((&raw mut (*(device)).file_mutex)) as *mut mutex));
        if (((*(device)).open_count) == ((0 as i32))) {
            mutex_lock((((&raw mut (*(device)).mutex)) as *mut mutex));
            result = (((*((*(device)).ftbl)).first_open).unwrap_unchecked())(device);
            mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
            if (result) != 0 {
                break '__lbl_out;
            }
        }
        { let __lp = ((&raw mut (*(device)).open_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    } // label: out
    mutex_unlock((((&raw mut (*(device)).file_mutex)) as *mut mutex));
    return result;
    0 as i32
}

// source line 1472
unsafe extern "C" fn kgsl_open(mut inodep: *mut inode, mut filep: *mut file) -> i32 {
    let mut result: i32 = 0 as i32;
    let mut dev_priv: *mut kgsl_device_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device_private);
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut minor: u32 = 0 as u32;
    '__lbl_err: {
        minor = iminor(((inodep) as *const inode));
        device = kgsl_get_minor(((minor) as i32));
        if ((device) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device))) {
            { {
}
_printk(((b"\x013kgsl: No device found\n\0".as_ptr()) as *const u8)) };
            return ((19 as i32)).wrapping_neg();
        }
        result = pm_runtime_get_sync((((&raw mut (*((*(device)).pdev)).dev)) as *mut device));
        if ((result) < ((0 as i32))) {
            { {
}
_dev_err((((*(device)).dev) as *const device), ((b"Runtime PM: Unable to wake up the device, rc = %d\n\0".as_ptr()) as *const u8), result);
 };
            return result;
        }
        result = (0 as i32);
        dev_priv = (((*((*(device)).ftbl)).device_private_create).unwrap_unchecked())();
        if ((dev_priv) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device_private))) {
            result = ((12 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        (*(dev_priv)).device = device;
        (*(filep)).private_data = ((dev_priv) as *mut core::ffi::c_void);
        result = kgsl_open_device(device);
        if (result) != 0 {
            break '__lbl_err;
        }
        (*(dev_priv)).process_priv = kgsl_process_private_open(device);
        if __kforge_is_err((((*(dev_priv)).process_priv) as *const core::ffi::c_void)) {
            result = ((__kforge_ptr_err((((*(dev_priv)).process_priv) as *const core::ffi::c_void))) as i32);
            kgsl_close_device(device);
            break '__lbl_err;
        }
    } // label: err
    if (result) != 0 {
        (*(filep)).private_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        kfree(((dev_priv) as *const core::ffi::c_void));
        pm_runtime_put((((&raw mut (*((*(device)).pdev)).dev)) as *mut device));
    }
    return result;
    0 as i32
}

// source line 1542
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_sharedmem_find(mut private: *mut kgsl_process_private, mut gpuaddr: u64) -> *mut kgsl_mem_entry {
    let mut id: i32 = 0 as i32;
    let mut entry: *mut kgsl_mem_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry);
    let mut ret: *mut kgsl_mem_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry);
    if (!(!(private).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry);
    }
    if (((!(kgsl_mmu_gpuaddr_in_range((*(private)).pagetable, gpuaddr, (0 as u64))))) && ((!(kgsl_mmu_gpuaddr_in_range((*((*((*(private)).pagetable)).mmu)).securepagetable, gpuaddr, (0 as u64)))))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry);
    }
    spin_lock((((&raw mut (*(private)).mem_lock)) as *mut spinlock));
    {
        id = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = id; let __nv = __old.wrapping_add((((1 as u32)) as i32)); id = __nv; __nv }; }
            if !((({ let __v: *mut kgsl_mem_entry = ((idr_get_next((((&raw mut (*(private)).mem_idr)) as *mut idr), (((&raw mut (id))) as *mut i32))) as *mut kgsl_mem_entry); entry = __v; __v }) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry)))) { break '__kf_loop_1; }
            if ((((gpuaddr) >= ((*((((&raw mut (*(entry)).memdesc)) as *mut kgsl_memdesc))).gpuaddr))) && (((gpuaddr) < ((((*((((&raw mut (*(entry)).memdesc)) as *mut kgsl_memdesc))).gpuaddr).wrapping_add((*((((&raw mut (*(entry)).memdesc)) as *mut kgsl_memdesc))).size)))))) {
                if (!(((*(entry)).pending_free) != 0)) {
                    ret = kgsl_mem_entry_get(entry);
                }
                break '__kf_loop_1;
            }
        }
    }
    spin_unlock((((&raw mut (*(private)).mem_lock)) as *mut spinlock));
    return ret;
}

// source line 1569
unsafe extern "C" fn kgsl_sharedmem_find_id_flags(mut process: *mut kgsl_process_private, mut id: u32, mut flags: u64) -> *mut kgsl_mem_entry {
    let mut entry: *mut kgsl_mem_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry);
    let mut ret: *mut kgsl_mem_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry);
    spin_lock((((&raw mut (*(process)).mem_lock)) as *mut spinlock));
    entry = ((idr_find((((((&raw mut (*(process)).mem_idr)) as *mut idr)) as *const idr), ((id) as u64))) as *mut kgsl_mem_entry);
    if !(entry).is_null() {
        if (((!(((*(entry)).pending_free) != 0))) && (((((flags) & (((*(entry)).memdesc).flags))) == (flags)))) {
            ret = kgsl_mem_entry_get(entry);
        }
    }
    spin_unlock((((&raw mut (*(process)).mem_lock)) as *mut spinlock));
    return ret;
}

// source line 1596
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_sharedmem_find_id(mut process: *mut kgsl_process_private, mut id: u32) -> *mut kgsl_mem_entry {
    return kgsl_sharedmem_find_id_flags(process, id, (0 as u64));
}

// source line 1605
#[inline(always)]
unsafe extern "C" fn kgsl_mem_entry_unset_pend(mut entry: *mut kgsl_mem_entry) {
    if ((entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry))) {
        return;
    }
    spin_lock((((&raw mut (*((*(entry)).r#priv)).mem_lock)) as *mut spinlock));
    (*(entry)).pending_free = (0 as i32);
    spin_unlock((((&raw mut (*((*(entry)).r#priv)).mem_lock)) as *mut spinlock));
}

// source line 1624
#[inline(always)]
unsafe extern "C" fn kgsl_mem_entry_set_pend(mut entry: *mut kgsl_mem_entry) -> bool {
    let mut ret: bool = ((0 as i32)) != 0;
    if ((entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry))) {
        return ((0 as i32)) != 0;
    }
    spin_lock((((&raw mut (*((*(entry)).r#priv)).mem_lock)) as *mut spinlock));
    if (!(((*(entry)).pending_free) != 0)) {
        (*(entry)).pending_free = (1 as i32);
        ret = ((1 as i32)) != 0;
    }
    spin_unlock((((&raw mut (*((*(entry)).r#priv)).mem_lock)) as *mut spinlock));
    return ret;
}

// source line 1640
unsafe extern "C" fn kgsl_get_ctxt_fault_stats(mut context: *mut kgsl_context, mut ctxt_property: *mut kgsl_context_property) -> i32 {
    let mut fault_stats: kgsl_context_property_fault = core::mem::zeroed::<kgsl_context_property_fault>();
    let mut copy: u64 = 0 as u64;
    if (((*(ctxt_property)).size) == ((0 as u32))) {
        (*(ctxt_property)).size = (((8u64)) as u32);
        return (0 as i32);
    }
    memset((((((&raw mut (fault_stats))) as *mut kgsl_context_property_fault)) as *mut core::ffi::c_void), (0 as i32), (8u64));
    copy = { let mut __UNIQUE_ID_x__906: u64 = (((*(ctxt_property)).size) as u64);
let mut __UNIQUE_ID_y__907: u64 = (8u64);
(if ((__UNIQUE_ID_x__906) < (__UNIQUE_ID_y__907)) { __UNIQUE_ID_x__906 } else { __UNIQUE_ID_y__907 }) };
    (fault_stats).faults = (((*(context)).total_fault_count) as i32);
    (fault_stats).timestamp = (*(context)).last_faulted_cmd_ts;
    if (copy_to_user({ (1 as i32);
(((*(ctxt_property)).data) as *mut core::ffi::c_void) }, (((((&raw mut (fault_stats))) as *mut kgsl_context_property_fault)) as *const core::ffi::c_void), copy)) != 0 {
        return ((14 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 1670
unsafe extern "C" fn kgsl_get_ctxt_properties(mut dev_priv: *mut kgsl_device_private, mut param: *mut kgsl_device_getproperty) -> i64 {
    let mut ctxt_property: kgsl_context_property = core::mem::zeroed::<kgsl_context_property>();
    let mut context: *mut kgsl_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context);
    let mut copy: u64 = 0 as u64;
    let mut ret: i64 = 0 as i64;
    if (((*(param)).sizebytes) == ((0 as u64))) {
        (*(param)).sizebytes = (24u64);
        return (0 as i64);
    }
    memset((((((&raw mut (ctxt_property))) as *mut kgsl_context_property)) as *mut core::ffi::c_void), (0 as i32), (24u64));
    copy = { let mut __UNIQUE_ID_x__908: u64 = (*(param)).sizebytes;
let mut __UNIQUE_ID_y__909: u64 = (24u64);
(if ((__UNIQUE_ID_x__908) < (__UNIQUE_ID_y__909)) { __UNIQUE_ID_x__908 } else { __UNIQUE_ID_y__909 }) };
    if (copy_from_user((((((&raw mut (ctxt_property))) as *mut kgsl_context_property)) as *mut core::ffi::c_void), (((*(param)).value) as *const core::ffi::c_void), copy)) != 0 {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    if (((ctxt_property).r#type) == ((0 as u32))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    context = kgsl_context_get_owner(dev_priv, (ctxt_property).contextid);
    if (!(!(context).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (((ctxt_property).r#type) == ((((1 as i32)) as u32))) {
        ret = ((kgsl_get_ctxt_fault_stats(context, (((&raw mut (ctxt_property))) as *mut kgsl_context_property))) as i64);
    } else {
        ret = ((((95 as i32)).wrapping_neg()) as i64);
    }
    kgsl_context_put(context);
    return ret;
}

// source line 1715
unsafe extern "C" fn kgsl_prop_version(mut dev_priv: *mut kgsl_device_private, mut param: *mut kgsl_device_getproperty) -> i64 {
    let mut version: kgsl_version = { let mut __init: kgsl_version = core::mem::zeroed();
__init.drv_major = (((3 as i32)) as u32);
__init.drv_minor = (((14 as i32)) as u32);
__init.dev_major = (((3 as i32)) as u32);
__init.dev_minor = (((1 as i32)) as u32);
__init };
    if (((*(param)).sizebytes) != ((16u64))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (copy_to_user((*(param)).value, (((((&raw mut (version))) as *mut kgsl_version)) as *const core::ffi::c_void), (16u64))) != 0 {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    return (0 as i64);
}

// source line 1735
unsafe extern "C" fn kgsl_prop_gpu_reset_stat(mut dev_priv: *mut kgsl_device_private, mut param: *mut kgsl_device_getproperty) -> i64 {
    let mut id: u32 = 0 as u32;
    let mut context: *mut kgsl_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context);
    if (((*(param)).sizebytes) != ((4u64))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (copy_from_user((((((&raw mut (id))) as *mut u32)) as *mut core::ffi::c_void), (((*(param)).value) as *const core::ffi::c_void), (4u64))) != 0 {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    context = kgsl_context_get_owner(dev_priv, id);
    if (!(!(context).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    id = (*(context)).reset_status;
    (*(context)).reset_status = (0 as u32);
    kgsl_context_put(context);
    if (copy_to_user((*(param)).value, (((((&raw mut (id))) as *mut u32)) as *const core::ffi::c_void), (4u64))) != 0 {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    return (0 as i64);
}

// source line 1767
unsafe extern "C" fn kgsl_prop_secure_buf_alignment(mut dev_priv: *mut kgsl_device_private, mut param: *mut kgsl_device_getproperty) -> i64 {
    let mut align: u32 = (((4096 as u64)) as u32);
    if (((*(param)).sizebytes) != ((4u64))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (copy_to_user((*(param)).value, (((((&raw mut (align))) as *mut u32)) as *const core::ffi::c_void), (4u64))) != 0 {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    return (0 as i64);
}

// source line 1781
unsafe extern "C" fn kgsl_prop_secure_ctxt_support(mut dev_priv: *mut kgsl_device_private, mut param: *mut kgsl_device_getproperty) -> i64 {
    let mut secure: u32 = 0 as u32;
    if (((*(param)).sizebytes) != ((4u64))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    secure = (((if (((((*((*(dev_priv)).device)).mmu).secured) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) as u32);
    if (copy_to_user((*(param)).value, (((((&raw mut (secure))) as *mut u32)) as *const core::ffi::c_void), (4u64))) != 0 {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    return (0 as i64);
}

// source line 1797
unsafe extern "C" fn kgsl_query_caps_properties(mut device: *mut kgsl_device, mut caps: *mut kgsl_capabilities) -> i32 {
    let mut props: kgsl_capabilities_properties = core::mem::zeroed::<kgsl_capabilities_properties>();
    let mut copy: u64 = 0 as u64;
    let mut count: u32 = 0 as u32;
    let mut local: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut ret: i32 = 0 as i32;
    let mut __UNIQUE_ID_x__910: u64 = 0 as u64;
    let mut __UNIQUE_ID_y__911: u64 = 0 as u64;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_done: {
        if (((*(caps)).size) == ((0 as u64))) {
            (*(caps)).size = (16u64);
            return (0 as i32);
        }
        memset((((((&raw mut (props))) as *mut kgsl_capabilities_properties)) as *mut core::ffi::c_void), (0 as i32), (16u64));
        copy = { let mut __UNIQUE_ID_x__910: u64 = (*(caps)).size;
let mut __UNIQUE_ID_y__911: u64 = (16u64);
(if ((__UNIQUE_ID_x__910) < (__UNIQUE_ID_y__911)) { __UNIQUE_ID_x__910 } else { __UNIQUE_ID_y__911 }) };
        if (copy_from_user((((((&raw mut (props))) as *mut kgsl_capabilities_properties)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(caps)).data) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), copy)) != 0 {
            return ((14 as i32)).wrapping_neg();
        }
        count = ((kgsl_query_property_list(device, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32), (0 as u32))) as u32);
        if (((props).count) == ((0 as u32))) {
            (props).count = count;
            break '__lbl_done;
        }
        if (((props).count) < (count)) {
            count = (props).count;
        }
        local = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof(((count) as u64), (4u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof(((count) as u64), (4u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u32);
        if (!(!(local).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        (props).count = ((kgsl_query_property_list(device, local, count)) as u32);
        ret = ((copy_to_user({ (1 as i32);
(((props).list) as *mut core::ffi::c_void) }, ((local) as *const core::ffi::c_void), (((((props).count) as u64)).wrapping_mul((4u64))))) as i32);
        kfree(((local) as *const core::ffi::c_void));
        if (ret) != 0 {
            return ((14 as i32)).wrapping_neg();
        }
    } // label: done
    if (copy_to_user({ (1 as i32);
(((*(caps)).data) as *mut core::ffi::c_void) }, (((((&raw mut (props))) as *mut kgsl_capabilities_properties)) as *const core::ffi::c_void), copy)) != 0 {
        return ((14 as i32)).wrapping_neg();
    }
    return (0 as i32);
    0 as i32
}

// source line 1857
unsafe extern "C" fn kgsl_prop_query_capabilities(mut dev_priv: *mut kgsl_device_private, mut param: *mut kgsl_device_getproperty) -> i64 {
    let mut caps: kgsl_capabilities = core::mem::zeroed::<kgsl_capabilities>();
    let mut ret: i64 = 0 as i64;
    let mut copy: u64 = 0 as u64;
    if (((*(param)).sizebytes) == ((0 as u64))) {
        (*(param)).sizebytes = (24u64);
        return (0 as i64);
    }
    memset((((((&raw mut (caps))) as *mut kgsl_capabilities)) as *mut core::ffi::c_void), (0 as i32), (24u64));
    copy = { let mut __UNIQUE_ID_x__912: u64 = (*(param)).sizebytes;
let mut __UNIQUE_ID_y__913: u64 = (24u64);
(if ((__UNIQUE_ID_x__912) < (__UNIQUE_ID_y__913)) { __UNIQUE_ID_x__912 } else { __UNIQUE_ID_y__913 }) };
    if (copy_from_user((((((&raw mut (caps))) as *mut kgsl_capabilities)) as *mut core::ffi::c_void), (((*(param)).value) as *const core::ffi::c_void), copy)) != 0 {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    if (((caps).querytype) == ((0 as u32))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (((caps).querytype) == ((((1 as i32)) as u32))) {
        ret = ((kgsl_query_caps_properties((*(dev_priv)).device, (((&raw mut (caps))) as *mut kgsl_capabilities))) as i64);
    } else {
        return ((((95 as i32)).wrapping_neg()) as i64);
    }
    if (copy_to_user((*(param)).value, (((((&raw mut (caps))) as *mut kgsl_capabilities)) as *const core::ffi::c_void), copy)) != 0 {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    return ret;
}

// source line 1897
unsafe extern "C" fn kgsl_get_gpu_va64_size(mut dev_priv: *mut kgsl_device_private, mut param: *mut kgsl_device_getproperty) -> i64 {
    let mut va_size: u64 = (274877906944 as u64);
    if (((*(param)).sizebytes) != ((8u64))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (copy_to_user((*(param)).value, (((((&raw mut (va_size))) as *mut u64)) as *const core::ffi::c_void), (8u64))) != 0 {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    return (0 as i64);
}

// source line 1911
unsafe extern "C" fn kgsl_get_gpu_secure_va_size(mut dev_priv: *mut kgsl_device_private, mut param: *mut kgsl_device_getproperty) -> i64 {
    let mut size: u64 = (((if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*((((&raw mut (*((*(dev_priv)).device)).mmu)) as *mut kgsl_mmu))).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*((((&raw mut (*((*(dev_priv)).device)).mmu)) as *mut kgsl_mmu))).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*((((&raw mut (*((*(dev_priv)).device)).mmu)) as *mut kgsl_mmu))).features)) as *mut u64)) as *const u64))) as i32) })) != 0 { (4294963200 as u32) } else { (((268435456 as i32)) as u32) })) as u64);
    if (((*(param)).sizebytes) != ((8u64))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (copy_to_user((*(param)).value, (((((&raw mut (size))) as *mut u64)) as *const core::ffi::c_void), (8u64))) != 0 {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    return (0 as i64);
}

// source line 1925
unsafe extern "C" fn kgsl_get_gpu_secure_va_inuse(mut dev_priv: *mut kgsl_device_private, mut param: *mut kgsl_device_getproperty) -> i64 {
    let mut val: u64 = 0 as u64;
    if (((*(param)).sizebytes) != ((8u64))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    val = ((atomic_long_read((((((&raw mut ((kgsl_driver).stats).secure)) as *mut atomic64_t)) as *const atomic64_t))) as u64);
    if (copy_to_user((*(param)).value, (((((&raw mut (val))) as *mut u64)) as *const core::ffi::c_void), (8u64))) != 0 {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    return (0 as i64);
}

// source line 1958
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_ioctl_device_getproperty(mut dev_priv: *mut kgsl_device_private, mut cmd: u32, mut data: *mut core::ffi::c_void) -> i64 {
    let mut device: *mut kgsl_device = (*(dev_priv)).device;
    let mut param: *mut kgsl_device_getproperty = ((data) as *mut kgsl_device_getproperty);
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((9 as u64)))) { break '__kf_loop_1; }
            if (((*(param)).r#type) == (((((*((((&raw const (kgsl_property_funcs))) as *const __anon_rec_ca4274045f57)).wrapping_offset((i) as isize))).r#type) as u32))) {
                return ((((*((((&raw const (kgsl_property_funcs))) as *const __anon_rec_ca4274045f57)).wrapping_offset((i) as isize))).func).unwrap_unchecked())(dev_priv, param);
            }
        }
    }
    return (((((*((*(device)).ftbl)).getproperty).unwrap_unchecked())(device, param)) as i64);
}

// source line 1976
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_query_property_list(mut device: *mut kgsl_device, mut list: *mut u32, mut count: u32) -> i32 {
    let mut num: i32 = (0 as i32);
    if (!(!(list).is_null())) {
        num = (((9 as u64)) as i32);
        if ((*((*(device)).ftbl)).query_property_list).is_some() {
            { let __old = num; let __nv = __old.wrapping_add((((*((*(device)).ftbl)).query_property_list).unwrap_unchecked())(device, list, count)); num = __nv; __nv };
        }
        return num;
    }
    {
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = num; let __nv = (__old).wrapping_add(1); num = __nv; __old }; }
            if !(((((((num) as u32)) < (count))) && (((((num) as u64)) < ((9 as u64)))))) { break '__kf_loop_1; }
            (*(list).wrapping_offset((num) as isize)) = ((((*((((&raw const (kgsl_property_funcs))) as *const __anon_rec_ca4274045f57)).wrapping_offset((num) as isize))).r#type) as u32);
        }
    }
    if ((*((*(device)).ftbl)).query_property_list).is_some() {
        { let __old = num; let __nv = __old.wrapping_add((((*((*(device)).ftbl)).query_property_list).unwrap_unchecked())(device, ((((list).wrapping_offset((num) as isize))) as *mut u32), ((count).wrapping_sub(((num) as u32))))); num = __nv; __nv };
    }
    return num;
}

// source line 2000
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_ioctl_device_setproperty(mut dev_priv: *mut kgsl_device_private, mut cmd: u32, mut data: *mut core::ffi::c_void) -> i64 {
    let mut result: i32 = (0 as i32);
    let mut param: *mut kgsl_device_getproperty = ((data) as *mut kgsl_device_getproperty);
    if ((*((*((*(dev_priv)).device)).ftbl)).setproperty).is_some() {
        result = (((*((*((*(dev_priv)).device)).ftbl)).setproperty).unwrap_unchecked())(dev_priv, (*(param)).r#type, (*(param)).value, (((*(param)).sizebytes) as u32));
    }
    return ((result) as i64);
}

// source line 2020
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_ioctl_device_waittimestamp_ctxtid(mut dev_priv: *mut kgsl_device_private, mut cmd: u32, mut data: *mut core::ffi::c_void) -> i64 {
    let mut param: *mut kgsl_device_waittimestamp_ctxtid = ((data) as *mut kgsl_device_waittimestamp_ctxtid);
    let mut device: *mut kgsl_device = (*(dev_priv)).device;
    let mut result: i64 = ((((22 as i32)).wrapping_neg()) as i64);
    let mut temp_cur_ts: u32 = (0 as u32);
    let mut context: *mut kgsl_context = kgsl_context_get_owner(dev_priv, (*(param)).context_id);
    if ((context) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context))) {
        return result;
    }
    kgsl_readtimestamp(device, ((context) as *mut core::ffi::c_void), (((2 as i32)) as u32), (((&raw mut (temp_cur_ts))) as *mut u32));
    trace_kgsl_waittimestamp_entry(device, (*(context)).id, temp_cur_ts, (*(param)).timestamp, (*(param)).timeout);
    result = (((((*((*(device)).ftbl)).waittimestamp).unwrap_unchecked())(device, context, (*(param)).timestamp, (*(param)).timeout)) as i64);
    kgsl_readtimestamp(device, ((context) as *mut core::ffi::c_void), (((2 as i32)) as u32), (((&raw mut (temp_cur_ts))) as *mut u32));
    trace_kgsl_waittimestamp_exit(device, temp_cur_ts, ((result) as i32));
    kgsl_context_put(context);
    return result;
}

// source line 2052
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_ioctl_rb_issueibcmds(mut dev_priv: *mut kgsl_device_private, mut cmd: u32, mut data: *mut core::ffi::c_void) -> i64 {
    let mut param: *mut kgsl_ringbuffer_issueibcmds = ((data) as *mut kgsl_ringbuffer_issueibcmds);
    let mut device: *mut kgsl_device = (*(dev_priv)).device;
    let mut context: *mut kgsl_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context);
    let mut drawobj: *mut kgsl_drawobj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj);
    let mut cmdobj: *mut kgsl_drawobj_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj_cmd);
    let mut result: i64 = ((((22 as i32)).wrapping_neg()) as i64);
    if ((((*(param)).flags) & ((((1026 as i32)) as u32)))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if ((((((*(param)).flags) & ((((4 as i32)) as u32)))) != 0) && ((((((*(param)).numibs) == ((0 as u32)))) || ((((*(param)).numibs) > ((((2000 as i32)) as u32))))))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    context = kgsl_context_get_owner(dev_priv, (*(param)).drawctxt_id);
    if ((context) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    cmdobj = kgsl_drawobj_cmd_create(device, context, (*(param)).flags, (((1 as u64)) as u32));
    if __kforge_is_err(((cmdobj) as *const core::ffi::c_void)) {
        kgsl_context_put(context);
        return __kforge_ptr_err(((cmdobj) as *const core::ffi::c_void));
    }
    drawobj = (((&raw mut (*(cmdobj)).base)) as *mut kgsl_drawobj);
    if ((((*(param)).flags) & ((((4 as i32)) as u32)))) != 0 {
        result = ((kgsl_drawobj_cmd_add_ibdesc_list(device, cmdobj, (((*(param)).ibdesc_addr) as *mut core::ffi::c_void), (((*(param)).numibs) as i32))) as i64);
    } else {
        let mut ibdesc: kgsl_ibdesc = core::mem::zeroed::<kgsl_ibdesc>();
        (ibdesc).gpuaddr = (*(param)).ibdesc_addr;
        (ibdesc).sizedwords = (((*(param)).numibs) as u64);
        (ibdesc).ctrl = (0 as u32);
        result = ((kgsl_drawobj_cmd_add_ibdesc(device, cmdobj, (((&raw mut (ibdesc))) as *mut kgsl_ibdesc))) as i64);
    }
    if ((result) == ((0 as i64))) {
        result = ((kgsl_reclaim_to_pinned_state((*(dev_priv)).process_priv)) as i64);
    }
    if ((result) == ((0 as i64))) {
        result = (((((*((*(device)).ftbl)).queue_cmds).unwrap_unchecked())(dev_priv, context, (((&raw mut (drawobj))) as *mut *mut kgsl_drawobj), (((1 as i32)) as u32), (((&raw mut (*(param)).timestamp)) as *mut u32))) as i64);
    }
    if (((result) != 0) && (((result) != (((((71 as i32)).wrapping_neg()) as i64))))) {
        kgsl_drawobj_destroy(drawobj);
    }
    kgsl_context_put(context);
    return result;
}

// source line 2119
unsafe extern "C" fn _process_command_input(mut device: *mut kgsl_device, mut flags: u32, mut numcmds: u32, mut numobjs: u32, mut numsyncs: u32) -> u32 {
    if ((((((numcmds) > ((((2000 as i32)) as u32)))) || (((numobjs) > ((((2000 as i32)) as u32)))))) || (((numsyncs) > ((((32 as i32)) as u32))))) {
        return (0 as u32);
    }
    if (((flags) & ((((2 as i32)) as u32)))) != 0 {
        return (((2 as u64)) as u32);
    } else {
        if (((flags) & ((((1024 as i32)) as u32)))) != 0 {
            return (((4 as u64)) as u32);
        }
    }
    if (((numsyncs) != 0) && ((numcmds) != 0)) {
        return (((5 as u64)) as u32);
    } else {
        if (numsyncs) != 0 {
            return (((4 as u64)) as u32);
        } else {
            if (numcmds) != 0 {
                return (((1 as u64)) as u32);
            } else {
                if ((numcmds) == ((0 as u32))) {
                    return (((2 as u64)) as u32);
                }
            }
        }
    }
    return (0 as u32);
}

// source line 2154
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_ioctl_submit_commands(mut dev_priv: *mut kgsl_device_private, mut cmd: u32, mut data: *mut core::ffi::c_void) -> i64 {
    let mut param: *mut kgsl_submit_commands = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_submit_commands);
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut context: *mut kgsl_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context);
    let mut drawobj: [*mut kgsl_drawobj; 2] = core::mem::zeroed::<[*mut kgsl_drawobj; 2]>();
    let mut r#type: u32 = 0 as u32;
    let mut result: i64 = 0 as i64;
    let mut i: u32 = 0 as u32;
    let mut syncobj: *mut kgsl_drawobj_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj_sync);
    let mut cmdobj: *mut kgsl_drawobj_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj_cmd);
    '__lbl_done: {
        param = ((data) as *mut kgsl_submit_commands);
        device = (*(dev_priv)).device;
        i = (0 as u32);
        r#type = _process_command_input(device, (*(param)).flags, (*(param)).numcmds, (0 as u32), (*(param)).numsyncs);
        if (!((r#type) != 0)) {
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        context = kgsl_context_get_owner(dev_priv, (*(param)).context_id);
        if ((context) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context))) {
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        if (((((r#type) as u64)) & ((4 as u64)))) != 0 {
            syncobj = kgsl_drawobj_sync_create(device, context);
            if __kforge_is_err(((syncobj) as *const core::ffi::c_void)) {
                result = __kforge_ptr_err(((syncobj) as *const core::ffi::c_void));
                break '__lbl_done;
            }
            (*((((&raw mut (drawobj))) as *mut *mut kgsl_drawobj)).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize)) = (((&raw mut (*(syncobj)).base)) as *mut kgsl_drawobj);
            result = ((kgsl_drawobj_sync_add_syncpoints(device, syncobj, (((*(param)).synclist) as *mut core::ffi::c_void), (((*(param)).numsyncs) as i32))) as i64);
            if (result) != 0 {
                break '__lbl_done;
            }
            if (!(((((((*(syncobj)).flags) as u64)) & ((1 as u64)))) != 0)) {
                { let __lp = ((&raw mut (*(syncobj)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as u64)) as u32))); *__lp = __nv; __nv };
            }
        }
        if (((((r#type) as u64)) & ((3 as u64)))) != 0 {
            cmdobj = kgsl_drawobj_cmd_create(device, context, (*(param)).flags, r#type);
            if __kforge_is_err(((cmdobj) as *const core::ffi::c_void)) {
                result = __kforge_ptr_err(((cmdobj) as *const core::ffi::c_void));
                break '__lbl_done;
            }
            (*((((&raw mut (drawobj))) as *mut *mut kgsl_drawobj)).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize)) = (((&raw mut (*(cmdobj)).base)) as *mut kgsl_drawobj);
            result = ((kgsl_drawobj_cmd_add_ibdesc_list(device, cmdobj, (((*(param)).cmdlist) as *mut core::ffi::c_void), (((*(param)).numcmds) as i32))) as i64);
            if (result) != 0 {
                break '__lbl_done;
            }
            if (((*(cmdobj)).profiling_buf_entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry))) {
                { let __lp = ((&raw mut (*((((&raw mut (*(cmdobj)).base)) as *mut kgsl_drawobj))).flags)) as *mut u64; let __old = *__lp; let __nv = (__old & ((!((((16 as i32)) as u64))))); *__lp = __nv; __nv };
            }
            if (((((r#type) as u64)) & ((1 as u64)))) != 0 {
                result = ((kgsl_reclaim_to_pinned_state((*(dev_priv)).process_priv)) as i64);
                if (result) != 0 {
                    break '__lbl_done;
                }
            }
        }
        result = (((((*((*(device)).ftbl)).queue_cmds).unwrap_unchecked())(dev_priv, context, (((&raw mut (drawobj))) as *mut *mut kgsl_drawobj), i, (((&raw mut (*(param)).timestamp)) as *mut u32))) as i64);
    } // label: done
    if (((result) != 0) && (((result) != (((((71 as i32)).wrapping_neg()) as i64))))) {
        '__kf_loop_1: while ({ let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }) != 0 {
            kgsl_drawobj_destroy((*((((&raw mut (drawobj))) as *mut *mut kgsl_drawobj)).wrapping_offset((i) as isize)));
        }
    }
    kgsl_context_put(context);
    return result;
    0 as i64
}

// source line 2239
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_ioctl_gpu_command(mut dev_priv: *mut kgsl_device_private, mut cmd: u32, mut data: *mut core::ffi::c_void) -> i64 {
    let mut param: *mut kgsl_gpu_command = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_gpu_command);
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut context: *mut kgsl_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context);
    let mut drawobj: [*mut kgsl_drawobj; 2] = core::mem::zeroed::<[*mut kgsl_drawobj; 2]>();
    let mut r#type: u32 = 0 as u32;
    let mut result: i64 = 0 as i64;
    let mut i: u32 = 0 as u32;
    let mut syncobj: *mut kgsl_drawobj_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj_sync);
    let mut cmdobj: *mut kgsl_drawobj_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj_cmd);
    '__lbl_done: {
        param = ((data) as *mut kgsl_gpu_command);
        device = (*(dev_priv)).device;
        i = (0 as u32);
        r#type = _process_command_input(device, (((*(param)).flags) as u32), (*(param)).numcmds, (*(param)).numobjs, (*(param)).numsyncs);
        if (!((r#type) != 0)) {
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        context = kgsl_context_get_owner(dev_priv, (*(param)).context_id);
        if ((context) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context))) {
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        if (((((r#type) as u64)) & ((4 as u64)))) != 0 {
            syncobj = kgsl_drawobj_sync_create(device, context);
            if __kforge_is_err(((syncobj) as *const core::ffi::c_void)) {
                result = __kforge_ptr_err(((syncobj) as *const core::ffi::c_void));
                break '__lbl_done;
            }
            (*((((&raw mut (drawobj))) as *mut *mut kgsl_drawobj)).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize)) = (((&raw mut (*(syncobj)).base)) as *mut kgsl_drawobj);
            result = ((kgsl_drawobj_sync_add_synclist(device, syncobj, { (1 as i32);
(((*(param)).synclist) as *mut core::ffi::c_void) }, (*(param)).syncsize, (*(param)).numsyncs)) as i64);
            if (result) != 0 {
                break '__lbl_done;
            }
            if (!(((((((*(syncobj)).flags) as u64)) & ((1 as u64)))) != 0)) {
                { let __lp = ((&raw mut (*(syncobj)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as u64)) as u32))); *__lp = __nv; __nv };
            }
        }
        if (((((r#type) as u64)) & ((3 as u64)))) != 0 {
            cmdobj = kgsl_drawobj_cmd_create(device, context, (((*(param)).flags) as u32), r#type);
            if __kforge_is_err(((cmdobj) as *const core::ffi::c_void)) {
                result = __kforge_ptr_err(((cmdobj) as *const core::ffi::c_void));
                break '__lbl_done;
            }
            (*((((&raw mut (drawobj))) as *mut *mut kgsl_drawobj)).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize)) = (((&raw mut (*(cmdobj)).base)) as *mut kgsl_drawobj);
            result = ((kgsl_drawobj_cmd_add_cmdlist(device, cmdobj, { (1 as i32);
(((*(param)).cmdlist) as *mut core::ffi::c_void) }, (*(param)).cmdsize, (*(param)).numcmds)) as i64);
            if (result) != 0 {
                break '__lbl_done;
            }
            result = ((kgsl_drawobj_cmd_add_memlist(device, cmdobj, { (1 as i32);
(((*(param)).objlist) as *mut core::ffi::c_void) }, (*(param)).objsize, (*(param)).numobjs)) as i64);
            if (result) != 0 {
                break '__lbl_done;
            }
            if (((*(cmdobj)).profiling_buf_entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry))) {
                { let __lp = ((&raw mut (*((((&raw mut (*(cmdobj)).base)) as *mut kgsl_drawobj))).flags)) as *mut u64; let __old = *__lp; let __nv = (__old & ((!((((16 as i32)) as u64))))); *__lp = __nv; __nv };
            }
            if (((((r#type) as u64)) & ((1 as u64)))) != 0 {
                result = ((kgsl_reclaim_to_pinned_state((*(dev_priv)).process_priv)) as i64);
                if (result) != 0 {
                    break '__lbl_done;
                }
            }
        }
        result = (((((*((*(device)).ftbl)).queue_cmds).unwrap_unchecked())(dev_priv, context, (((&raw mut (drawobj))) as *mut *mut kgsl_drawobj), i, (((&raw mut (*(param)).timestamp)) as *mut u32))) as i64);
    } // label: done
    if (((result) != 0) && (((result) != (((((71 as i32)).wrapping_neg()) as i64))))) {
        '__kf_loop_1: while ({ let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }) != 0 {
            kgsl_drawobj_destroy((*((((&raw mut (drawobj))) as *mut *mut kgsl_drawobj)).wrapping_offset((i) as isize)));
        }
    }
    kgsl_context_put(context);
    return result;
    0 as i64
}

// source line 2333
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_ioctl_gpu_aux_command(mut dev_priv: *mut kgsl_device_private, mut cmd: u32, mut data: *mut core::ffi::c_void) -> i64 {
    let mut param: *mut kgsl_gpu_aux_command = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_gpu_aux_command);
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut context: *mut kgsl_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context);
    let mut drawobjs: *mut *mut kgsl_drawobj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut kgsl_drawobj);
    let mut cmdlist: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut count: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    let mut index: i32 = 0 as i32;
    let mut ret: i64 = 0 as i64;
    let mut generic: kgsl_gpu_aux_command_generic = core::mem::zeroed::<kgsl_gpu_aux_command_generic>();
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut syncobj: *mut kgsl_drawobj_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj_sync);
    let mut tsobj: *mut kgsl_drawobj_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj_sync);
    let mut bindobj: *mut kgsl_drawobj_bind = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj_bind);
    let mut queued: u32 = 0 as u32;
    let mut timelineobj: *mut kgsl_drawobj_timeline = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj_timeline);
    let mut markerobj: *mut kgsl_drawobj_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj_cmd);
    '__lbl_err: {
        param = ((data) as *mut kgsl_gpu_aux_command);
        device = (*(dev_priv)).device;
        index = (0 as i32);
        if (((*(param)).numcmds) != ((((1 as i32)) as u32))) {
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        if (!(((((*(param)).flags) & ((((3 as i32)) as u64)))) != 0)) {
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        if ((((((*(param)).flags) & ((((1024 as i32)) as u64)))) != 0) && ((((*(param)).numsyncs) > ((((32 as i32)) as u32))))) {
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        context = kgsl_context_get_owner(dev_priv, (*(param)).context_id);
        if (!(!(context).is_null())) {
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        count = (((if ((((*(param)).flags) & ((((1024 as i32)) as u64)))) != 0 { (3 as i32) } else { (2 as i32) })) as u32);
        drawobjs = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kvmalloc_array_node_noprof(((count) as u64), (8u64), (77248 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kvmalloc_array_node_noprof(((count) as u64), (8u64), (77248 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut *mut kgsl_drawobj);
        if (!(!(drawobjs).is_null())) {
            kgsl_context_put(context);
            return ((((12 as i32)).wrapping_neg()) as i64);
        }
        trace_kgsl_aux_command((*(context)).id, (*(param)).numcmds, (((*(param)).flags) as u32), (*(param)).timestamp);
        if ((((*(param)).flags) & ((((1024 as i32)) as u64)))) != 0 {
            syncobj = kgsl_drawobj_sync_create(device, context);
            if __kforge_is_err(((syncobj) as *const core::ffi::c_void)) {
                ret = __kforge_ptr_err(((syncobj) as *const core::ffi::c_void));
                break '__lbl_err;
            }
            (*(drawobjs).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (((&raw mut (*(syncobj)).base)) as *mut kgsl_drawobj);
            ret = ((kgsl_drawobj_sync_add_synclist(device, syncobj, { (1 as i32);
(((*(param)).synclist) as *mut core::ffi::c_void) }, (*(param)).syncsize, (*(param)).numsyncs)) as i64);
            if (ret) != 0 {
                break '__lbl_err;
            }
        }
        cmdlist = { (1 as i32);
(((*(param)).cmdlist) as *mut core::ffi::c_void) };
        if (copy_struct_from_user((((((&raw mut (generic))) as *mut kgsl_gpu_aux_command_generic)) as *mut core::ffi::c_void), (24u64), ((cmdlist) as *const core::ffi::c_void), (((*(param)).cmdsize) as u64))) != 0 {
            ret = ((((14 as i32)).wrapping_neg()) as i64);
            break '__lbl_err;
        }
        if (((generic).r#type) == ((((1 as i32)) as u32))) {
            kgsl_readtimestamp(device, ((context) as *mut core::ffi::c_void), (((3 as i32)) as u32), (((&raw mut (queued))) as *mut u32));
            tsobj = kgsl_drawobj_create_timestamp_syncobj(device, context, queued);
            if __kforge_is_err(((tsobj) as *const core::ffi::c_void)) {
                ret = __kforge_ptr_err(((tsobj) as *const core::ffi::c_void));
                break '__lbl_err;
            }
            (*(drawobjs).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (((&raw mut (*(tsobj)).base)) as *mut kgsl_drawobj);
            bindobj = kgsl_drawobj_bind_create(device, context);
            if __kforge_is_err(((bindobj) as *const core::ffi::c_void)) {
                ret = __kforge_ptr_err(((bindobj) as *const core::ffi::c_void));
                break '__lbl_err;
            }
            (*(drawobjs).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (((&raw mut (*(bindobj)).base)) as *mut kgsl_drawobj);
            ret = ((kgsl_drawobj_add_bind(dev_priv, bindobj, cmdlist, (((*(param)).cmdsize) as u64))) as i64);
            if (ret) != 0 {
                break '__lbl_err;
            }
        } else {
            if (((generic).r#type) == ((((2 as i32)) as u32))) {
                timelineobj = kgsl_drawobj_timeline_create(device, context);
                if __kforge_is_err(((timelineobj) as *const core::ffi::c_void)) {
                    ret = __kforge_ptr_err(((timelineobj) as *const core::ffi::c_void));
                    break '__lbl_err;
                }
                (*(drawobjs).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (((&raw mut (*(timelineobj)).base)) as *mut kgsl_drawobj);
                ret = ((kgsl_drawobj_add_timeline(dev_priv, timelineobj, cmdlist, (((*(param)).cmdsize) as u64))) as i64);
                if (ret) != 0 {
                    break '__lbl_err;
                }
                markerobj = kgsl_drawobj_cmd_create(device, context, (((2 as i32)) as u32), (((2 as u64)) as u32));
                if __kforge_is_err(((markerobj) as *const core::ffi::c_void)) {
                    ret = __kforge_ptr_err(((markerobj) as *const core::ffi::c_void));
                    break '__lbl_err;
                }
                (*(drawobjs).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (((&raw mut (*(markerobj)).base)) as *mut kgsl_drawobj);
            } else {
                ret = ((((22 as i32)).wrapping_neg()) as i64);
                break '__lbl_err;
            }
        }
        ret = (((((*((*(device)).ftbl)).queue_cmds).unwrap_unchecked())(dev_priv, context, drawobjs, ((index) as u32), (((&raw mut (*(param)).timestamp)) as *mut u32))) as i64);
    } // label: err
    kgsl_context_put(context);
    if (((ret) != 0) && (((ret) != (((((71 as i32)).wrapping_neg()) as i64))))) {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (count))) { break '__kf_loop_1; }
                kgsl_drawobj_destroy((*(drawobjs).wrapping_offset((i) as isize)));
            }
        }
    }
    kvfree(((drawobjs) as *const core::ffi::c_void));
    return ret;
    0 as i64
}

// source line 2499
unsafe extern "C" fn _process_recurring_input(mut device: *mut kgsl_device, mut flags: u32, mut numcmds: u32, mut numobjs: u32) -> u32 {
    if ((((numcmds) > ((((2000 as i32)) as u32)))) || (((numobjs) > ((((2000 as i32)) as u32))))) {
        return (0 as u32);
    }
    if (((((flags) & ((((2 as i32)) as u32)))) != 0) || ((((flags) & ((((1024 as i32)) as u32)))) != 0)) {
        return (0 as u32);
    }
    if (numcmds) != 0 {
        return (((1 as u64)) as u32);
    }
    return (0 as u32);
}

// source line 2517
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_ioctl_recurring_command(mut dev_priv: *mut kgsl_device_private, mut cmd: u32, mut data: *mut core::ffi::c_void) -> i64 {
    let mut param: *mut kgsl_recurring_command = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_recurring_command);
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut context: *mut kgsl_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context);
    let mut drawobj: *mut kgsl_drawobj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj);
    let mut cmdobj: *mut kgsl_drawobj_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj_cmd);
    let mut r#type: u32 = 0 as u32;
    let mut result: i64 = 0 as i64;
    '__lbl_done: {
        param = ((data) as *mut kgsl_recurring_command);
        device = (*(dev_priv)).device;
        context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context);
        drawobj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj);
        cmdobj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj_cmd);
        if (!(((((*(param)).flags) & ((((3145728 as i32)) as u64)))) != 0)) {
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        context = kgsl_context_get_owner(dev_priv, (*(param)).context_id);
        if ((context) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context))) {
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        r#type = _process_recurring_input(device, (((*(param)).flags) as u32), (*(param)).numcmds, (*(param)).numobjs);
        if (!((r#type) != 0)) {
            kgsl_context_put(context);
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        cmdobj = kgsl_drawobj_cmd_create(device, context, (((*(param)).flags) as u32), r#type);
        if __kforge_is_err(((cmdobj) as *const core::ffi::c_void)) {
            result = __kforge_ptr_err(((cmdobj) as *const core::ffi::c_void));
            break '__lbl_done;
        }
        drawobj = (((&raw mut (*(cmdobj)).base)) as *mut kgsl_drawobj);
        { let __lp = ((&raw mut (*(drawobj)).flags)) as *mut u64; let __old = *__lp; let __nv = (__old & ((!((((16 as i32)) as u64))))); *__lp = __nv; __nv };
        result = ((kgsl_drawobj_cmd_add_cmdlist(device, cmdobj, { (1 as i32);
(((*(param)).cmdlist) as *mut core::ffi::c_void) }, (*(param)).cmdsize, (*(param)).numcmds)) as i64);
        if (result) != 0 {
            break '__lbl_done;
        }
        result = ((kgsl_drawobj_cmd_add_memlist(device, cmdobj, { (1 as i32);
(((*(param)).objlist) as *mut core::ffi::c_void) }, (*(param)).objsize, (*(param)).numobjs)) as i64);
        if (result) != 0 {
            break '__lbl_done;
        }
        if ((((*(drawobj)).flags) & ((((2097152 as i32)) as u64)))) != 0 {
            result = (((((*((*(device)).ftbl)).dequeue_recurring_cmd).unwrap_unchecked())(device, context)) as i64);
            if (!((result) != 0)) {
                kgsl_drawobj_destroy(drawobj);
            }
        } else {
            result = (((((*((*(device)).ftbl)).queue_recurring_cmd).unwrap_unchecked())(dev_priv, context, drawobj)) as i64);
        }
    } // label: done
    if (((result) != 0) && (((result) != (((((71 as i32)).wrapping_neg()) as i64))))) {
        kgsl_drawobj_destroy(drawobj);
    }
    kgsl_context_put(context);
    return result;
    0 as i64
}

// source line 2587
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_ioctl_cmdstream_readtimestamp_ctxtid(mut dev_priv: *mut kgsl_device_private, mut cmd: u32, mut data: *mut core::ffi::c_void) -> i64 {
    let mut param: *mut kgsl_cmdstream_readtimestamp_ctxtid = ((data) as *mut kgsl_cmdstream_readtimestamp_ctxtid);
    let mut device: *mut kgsl_device = (*(dev_priv)).device;
    let mut context: *mut kgsl_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context);
    let mut result: i64 = ((((22 as i32)).wrapping_neg()) as i64);
    context = kgsl_context_get_owner(dev_priv, (*(param)).context_id);
    if !(context).is_null() {
        result = ((kgsl_readtimestamp(device, ((context) as *mut core::ffi::c_void), (*(param)).r#type, (((&raw mut (*(param)).timestamp)) as *mut u32))) as i64);
        trace_kgsl_readtimestamp(device, (*(context)).id, (*(param)).r#type, (*(param)).timestamp);
    }
    kgsl_context_put(context);
    return result;
}

// source line 2610
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_ioctl_drawctxt_create(mut dev_priv: *mut kgsl_device_private, mut cmd: u32, mut data: *mut core::ffi::c_void) -> i64 {
    let mut result: i32 = 0 as i32;
    let mut param: *mut kgsl_drawctxt_create = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawctxt_create);
    let mut context: *mut kgsl_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context);
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    '__lbl_done: {
        result = (0 as i32);
        param = ((data) as *mut kgsl_drawctxt_create);
        context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context);
        device = (*(dev_priv)).device;
        context = (((*((*(device)).ftbl)).drawctxt_create).unwrap_unchecked())(dev_priv, (((&raw mut (*(param)).flags)) as *mut u32));
        if __kforge_is_err(((context) as *const core::ffi::c_void)) {
            result = ((__kforge_ptr_err(((context) as *const core::ffi::c_void))) as i32);
            break '__lbl_done;
        }
        trace_kgsl_context_create(device, context, (*(param)).flags);
        _raw_write_lock((((&raw mut (*(device)).context_lock)) as *mut rwlock));
        idr_replace((((&raw mut (*(device)).context_idr)) as *mut idr), ((context) as *mut core::ffi::c_void), (((*(context)).id) as u64));
        (*(param)).drawctxt_id = (*(context)).id;
        _raw_write_unlock((((&raw mut (*(device)).context_lock)) as *mut rwlock));
    } // label: done
    return ((result) as i64);
    0 as i64
}

// source line 2635
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_ioctl_drawctxt_destroy(mut dev_priv: *mut kgsl_device_private, mut cmd: u32, mut data: *mut core::ffi::c_void) -> i64 {
    let mut param: *mut kgsl_drawctxt_destroy = ((data) as *mut kgsl_drawctxt_destroy);
    let mut context: *mut kgsl_context = kgsl_context_get_owner(dev_priv, (*(param)).drawctxt_id);
    if ((context) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    kgsl_context_detach(context);
    kgsl_context_put(context);
    return (0 as i64);
}

// source line 2651
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gpumem_free_entry(mut entry: *mut kgsl_mem_entry) -> i64 {
    if (!(kgsl_mem_entry_set_pend(entry))) {
        return ((((16 as i32)).wrapping_neg()) as i64);
    }
    trace_kgsl_mem_free(entry);
    kgsl_memfree_add(pid_nr((*((*(entry)).r#priv)).pid), (((if !(((*(entry)).memdesc).pagetable).is_null() { (*(((*(entry)).memdesc).pagetable)).name } else { (0 as u32) })) as i32), ((*(entry)).memdesc).gpuaddr, ((*(entry)).memdesc).size, ((*(entry)).memdesc).flags);
    kgsl_mem_entry_put(entry);
    return (0 as i64);
}

// source line 2668
unsafe extern "C" fn gpumem_free_func(mut device: *mut kgsl_device, mut group: *mut kgsl_event_group, mut r#priv: *mut core::ffi::c_void, mut ret: i32) {
    let mut context: *mut kgsl_context = (*(group)).context;
    let mut entry: *mut kgsl_mem_entry = ((r#priv) as *mut kgsl_mem_entry);
    let mut timestamp: u32 = 0 as u32;
    kgsl_readtimestamp(device, ((context) as *mut core::ffi::c_void), (((2 as i32)) as u32), (((&raw mut (timestamp))) as *mut u32));
    trace_kgsl_mem_timestamp_free(device, entry, (if ((context) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context))) { (*(context)).id } else { (0 as u32) }), timestamp, (0 as u32));
    kgsl_memfree_add(pid_nr((*((*(entry)).r#priv)).pid), (((if !(((*(entry)).memdesc).pagetable).is_null() { (*(((*(entry)).memdesc).pagetable)).name } else { (0 as u32) })) as i32), ((*(entry)).memdesc).gpuaddr, ((*(entry)).memdesc).size, ((*(entry)).memdesc).flags);
    kgsl_mem_entry_put_deferred(entry);
}

// source line 2689
unsafe extern "C" fn gpumem_free_entry_on_timestamp(mut device: *mut kgsl_device, mut entry: *mut kgsl_mem_entry, mut context: *mut kgsl_context, mut timestamp: u32) -> i64 {
    let mut ret: i32 = 0 as i32;
    let mut temp: u32 = 0 as u32;
    if (!(kgsl_mem_entry_set_pend(entry))) {
        return ((((16 as i32)).wrapping_neg()) as i64);
    }
    kgsl_readtimestamp(device, ((context) as *mut core::ffi::c_void), (((2 as i32)) as u32), (((&raw mut (temp))) as *mut u32));
    trace_kgsl_mem_timestamp_queue(device, entry, (*(context)).id, temp, timestamp);
    ret = kgsl_add_event(device, (((&raw mut (*(context)).events)) as *mut kgsl_event_group), timestamp, Some(gpumem_free_func), ((entry) as *mut core::ffi::c_void));
    if (ret) != 0 {
        kgsl_mem_entry_unset_pend(entry);
    }
    return ((ret) as i64);
}

// source line 2711
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_ioctl_sharedmem_free(mut dev_priv: *mut kgsl_device_private, mut cmd: u32, mut data: *mut core::ffi::c_void) -> i64 {
    let mut param: *mut kgsl_sharedmem_free = ((data) as *mut kgsl_sharedmem_free);
    let mut private: *mut kgsl_process_private = (*(dev_priv)).process_priv;
    let mut entry: *mut kgsl_mem_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry);
    let mut ret: i64 = 0 as i64;
    entry = kgsl_sharedmem_find(private, (*(param)).gpuaddr);
    if ((entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    ret = gpumem_free_entry(entry);
    kgsl_mem_entry_put(entry);
    return ret;
}

// source line 2729
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_ioctl_gpumem_free_id(mut dev_priv: *mut kgsl_device_private, mut cmd: u32, mut data: *mut core::ffi::c_void) -> i64 {
    let mut param: *mut kgsl_gpumem_free_id = ((data) as *mut kgsl_gpumem_free_id);
    let mut private: *mut kgsl_process_private = (*(dev_priv)).process_priv;
    let mut entry: *mut kgsl_mem_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry);
    let mut ret: i64 = 0 as i64;
    entry = kgsl_sharedmem_find_id(private, (*(param)).id);
    if ((entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    ret = gpumem_free_entry(entry);
    kgsl_mem_entry_put(entry);
    return ret;
}

// source line 2747
unsafe extern "C" fn gpuobj_free_on_timestamp(mut dev_priv: *mut kgsl_device_private, mut entry: *mut kgsl_mem_entry, mut param: *mut kgsl_gpuobj_free) -> i64 {
    let mut event: kgsl_gpu_event_timestamp = core::mem::zeroed::<kgsl_gpu_event_timestamp>();
    let mut context: *mut kgsl_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context);
    let mut ret: i64 = 0 as i64;
    if (copy_struct_from_user((((((&raw mut (event))) as *mut kgsl_gpu_event_timestamp)) as *mut core::ffi::c_void), (8u64), (({ (1 as i32);
(((*(param)).r#priv) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (((*(param)).len) as u64))) != 0 {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    if (((event).context_id) == ((0 as u32))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    context = kgsl_context_get_owner(dev_priv, (event).context_id);
    if ((context) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    ret = gpumem_free_entry_on_timestamp((*(dev_priv)).device, entry, context, (event).timestamp);
    kgsl_context_put(context);
    return ret;
}

// source line 2772
unsafe extern "C" fn gpuobj_free_fence_func(mut r#priv: *mut core::ffi::c_void) -> bool {
    let mut entry: *mut kgsl_mem_entry = ((r#priv) as *mut kgsl_mem_entry);
    trace_kgsl_mem_free(entry);
    kgsl_memfree_add(pid_nr((*((*(entry)).r#priv)).pid), (((if !(((*(entry)).memdesc).pagetable).is_null() { (*(((*(entry)).memdesc).pagetable)).name } else { (0 as u32) })) as i32), ((*(entry)).memdesc).gpuaddr, ((*(entry)).memdesc).size, ((*(entry)).memdesc).flags);
    kgsl_mem_entry_put_deferred(entry);
    return ((1 as i32)) != 0;
}

// source line 2787
unsafe extern "C" fn gpuobj_free_on_fence(mut dev_priv: *mut kgsl_device_private, mut entry: *mut kgsl_mem_entry, mut param: *mut kgsl_gpuobj_free) -> i64 {
    let mut handle: *mut kgsl_sync_fence_cb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_sync_fence_cb);
    let mut event: kgsl_gpu_event_fence = core::mem::zeroed::<kgsl_gpu_event_fence>();
    if (!(kgsl_mem_entry_set_pend(entry))) {
        return ((((16 as i32)).wrapping_neg()) as i64);
    }
    if (copy_struct_from_user((((((&raw mut (event))) as *mut kgsl_gpu_event_fence)) as *mut core::ffi::c_void), (4u64), (({ (1 as i32);
(((*(param)).r#priv) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (((*(param)).len) as u64))) != 0 {
        kgsl_mem_entry_unset_pend(entry);
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    if (((event).fd) < ((0 as i32))) {
        kgsl_mem_entry_unset_pend(entry);
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    handle = kgsl_sync_fence_async_wait((event).fd, Some(gpuobj_free_fence_func), ((entry) as *mut core::ffi::c_void));
    if __kforge_is_err(((handle) as *const core::ffi::c_void)) {
        kgsl_mem_entry_unset_pend(entry);
        return __kforge_ptr_err(((handle) as *const core::ffi::c_void));
    }
    if ((handle) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_sync_fence_cb))) {
        gpuobj_free_fence_func(((entry) as *mut core::ffi::c_void));
    }
    return (0 as i64);
}

// source line 2821
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_ioctl_gpuobj_free(mut dev_priv: *mut kgsl_device_private, mut cmd: u32, mut data: *mut core::ffi::c_void) -> i64 {
    let mut param: *mut kgsl_gpuobj_free = ((data) as *mut kgsl_gpuobj_free);
    let mut private: *mut kgsl_process_private = (*(dev_priv)).process_priv;
    let mut entry: *mut kgsl_mem_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry);
    let mut ret: i64 = 0 as i64;
    entry = kgsl_sharedmem_find_id(private, (*(param)).id);
    if ((entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (!(((((*(param)).flags) & ((((1 as i32)) as u64)))) != 0)) {
        ret = gpumem_free_entry(entry);
    } else {
        if (((*(param)).r#type) == ((((1 as i32)) as u32))) {
            ret = gpuobj_free_on_timestamp(dev_priv, entry, param);
        } else {
            if (((*(param)).r#type) == ((((2 as i32)) as u32))) {
                ret = gpuobj_free_on_fence(dev_priv, entry, param);
            } else {
                ret = ((((22 as i32)).wrapping_neg()) as i64);
            }
        }
    }
    kgsl_mem_entry_put(entry);
    return ret;
}

// source line 2847
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_ioctl_cmdstream_freememontimestamp_ctxtid(mut dev_priv: *mut kgsl_device_private, mut cmd: u32, mut data: *mut core::ffi::c_void) -> i64 {
    let mut param: *mut kgsl_cmdstream_freememontimestamp_ctxtid = ((data) as *mut kgsl_cmdstream_freememontimestamp_ctxtid);
    let mut context: *mut kgsl_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context);
    let mut entry: *mut kgsl_mem_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry);
    let mut ret: i64 = ((((22 as i32)).wrapping_neg()) as i64);
    if (((*(param)).r#type) != ((((2 as i32)) as u32))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    context = kgsl_context_get_owner(dev_priv, (*(param)).context_id);
    if ((context) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    entry = kgsl_sharedmem_find((*(dev_priv)).process_priv, (*(param)).gpuaddr);
    if ((entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry))) {
        kgsl_context_put(context);
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    ret = gpumem_free_entry_on_timestamp((*(dev_priv)).device, entry, context, (*(param)).timestamp);
    kgsl_mem_entry_put(entry);
    kgsl_context_put(context);
    return ret;
}

// source line 2879
unsafe extern "C" fn _vma_is_cached(mut vma: *mut vm_area_struct) -> bool {
    let mut pgprot_val: u64 = ((*(vma)).vm_page_prot).pgprot;
    if ((((pgprot_val) != (({ let mut __init: pgprot_t = core::mem::zeroed();
__init.pgprot = ((((((*(vma)).vm_page_prot).pgprot) & ((!((28 as u64)))))) | ((27021597764222984 as u64)));
__init }).pgprot))) && (((pgprot_val) != (({ let mut __init: pgprot_t = core::mem::zeroed();
__init.pgprot = ((((((*(vma)).vm_page_prot).pgprot) & ((!((28 as u64)))))) | ((27021597764222988 as u64)));
__init }).pgprot)))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 2894
unsafe extern "C" fn check_vma(mut device: *mut kgsl_device, mut memdesc: *mut kgsl_memdesc, mut hostptr: u64) -> bool {
    let mut vma: *mut vm_area_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vm_area_struct);
    let mut cur: u64 = hostptr;
    let mut cached: bool = false;
    vma = find_vma((*(get_current())).mm, hostptr);
    if (!(!(vma).is_null())) {
        return ((0 as i32)) != 0;
    }
    if ((!((*(vma)).vm_file).is_null()) && ((((*(vma)).vm_ops) == ((((&raw const (kgsl_gpumem_vm_ops))) as *const vm_operations_struct))))) {
        return ((0 as i32)) != 0;
    }
    cached = _vma_is_cached(vma);
    cur = (*(vma)).vm_end;
    '__kf_loop_1: while ((cur) < (((hostptr).wrapping_add((*(memdesc)).size)))) {
        vma = find_vma((*(get_current())).mm, cur);
        if (!(!(vma).is_null())) {
            return ((0 as i32)) != 0;
        }
        if ((!((*(vma)).vm_file).is_null()) && ((((*(vma)).vm_ops) == ((((&raw const (kgsl_gpumem_vm_ops))) as *const vm_operations_struct))))) {
            return ((0 as i32)) != 0;
        }
        if ((((cached) as i32)) != (((_vma_is_cached(vma)) as i32))) {
            return ((0 as i32)) != 0;
        }
        cur = (*(vma)).vm_end;
    }
    if (((((((cached) as i32)) != 0) && ((((kgsl_mmu_has_feature(device, (((3 as i32)) as u32))) as i32)) != 0))) && (((1 as i32)) != 0)) {
        { let __lp = ((&raw mut (*(memdesc)).flags)) as *mut u64; let __old = *__lp; let __nv = (__old | ((2147483648 as u64))); *__lp = __nv; __nv };
    }
    return ((1 as i32)) != 0;
}

// source line 2943
unsafe extern "C" fn memdesc_sg_virt(mut device: *mut kgsl_device, mut memdesc: *mut kgsl_memdesc, mut useraddr: u64) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut npages: i64 = 0 as i64;
    let mut i: i64 = 0 as i64;
    let mut sglen: u64 = 0 as u64;
    let mut pages: *mut *mut page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut page);
    let mut write: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        ret = (0 as i32);
        npages = (0 as i64);
        sglen = { let __a: u64 = (*(memdesc)).size; let __b: u64 = (4096 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        pages = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut page);
        write = (if ((((*(memdesc)).flags) & ((16777216 as u64)))) != 0 { (0 as i32) } else { (1 as i32) });
        if ((((sglen) == ((0 as u64)))) || (((sglen) >= ((((((9223372036854775807 as u64)) as i64)) as u64))))) {
            return ((22 as i32)).wrapping_neg();
        }
        pages = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kvmalloc_array_node_noprof(sglen, (8u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kvmalloc_array_node_noprof(sglen, (8u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut *mut page);
        if ((pages) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut page))) {
            return ((12 as i32)).wrapping_neg();
        }
        (*(memdesc)).sgt = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kmalloc_noprof((16u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kmalloc_noprof((16u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut sg_table);
        if (((*(memdesc)).sgt) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table))) {
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        mmap_read_lock((*(get_current())).mm);
        if (!(check_vma(device, memdesc, useraddr))) {
            mmap_read_unlock((*(get_current())).mm);
            ret = ((14 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        npages = get_user_pages(useraddr, sglen, ((write) as u32), pages);
        mmap_read_unlock((*(get_current())).mm);
        ret = (if ((npages) < ((0 as i64))) { ((npages) as i32) } else { (0 as i32) });
        if (ret) != 0 {
            break '__lbl_out;
        }
        if ((((npages) as u64)) != (sglen)) {
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        ret = sg_alloc_table_from_pages((*(memdesc)).sgt, pages, ((npages) as u32), (0 as u32), (*(memdesc)).size, (3264 as u32));
        if (ret) != 0 {
            break '__lbl_out;
        }
        ret = kgsl_cache_range_op(memdesc, (0 as u64), (*(memdesc)).size, (((2 as i32)) as u32));
        if (ret) != 0 {
            sg_free_table((*(memdesc)).sgt);
        }
    } // label: out
    if (ret) != 0 {
        {
            i = (0 as i64);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (npages))) { break '__kf_loop_1; }
                put_page((*(pages).wrapping_offset((i) as isize)));
            }
        }
        kfree((((*(memdesc)).sgt) as *const core::ffi::c_void));
        (*(memdesc)).sgt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table);
    }
    kvfree(((pages) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 3018
unsafe extern "C" fn kgsl_setup_anon_useraddr(mut device: *mut kgsl_device, mut pagetable: *mut kgsl_pagetable, mut entry: *mut kgsl_mem_entry, mut hostptr: u64, mut offset: u64, mut size: u64) -> i32 {
    let mut ret: i32 = 0 as i32;
    if ((((((size) == ((0 as u64)))) || (((offset) != ((0 as u64)))))) || ((!(((((size) & ((4095 as u64)))) == ((0 as u64))))))) {
        return ((22 as i32)).wrapping_neg();
    }
    ((*(entry)).memdesc).pagetable = pagetable;
    ((*(entry)).memdesc).size = size;
    { let __lp = ((&raw mut ((*(entry)).memdesc).flags)) as *mut u64; let __old = *__lp; let __nv = (__old | ((((96 as i32)) as u64))); *__lp = __nv; __nv };
    ((*(entry)).memdesc).ops = (((&raw const (kgsl_usermem_ops))) as *const kgsl_memdesc_ops);
    if kgsl_memdesc_use_cpu_map((((((&raw mut (*(entry)).memdesc)) as *mut kgsl_memdesc)) as *const kgsl_memdesc)) {
        ret = kgsl_mmu_set_svm_region(pagetable, (((&raw mut (*(entry)).memdesc)) as *mut kgsl_memdesc), hostptr, size);
        if ((ret) == (((12 as i32)).wrapping_neg())) {
            { let mut _wq: *mut workqueue_struct = (kgsl_driver).lockless_workqueue;
__flush_workqueue(_wq);
 };
            ret = kgsl_mmu_set_svm_region(pagetable, (((&raw mut (*(entry)).memdesc)) as *mut kgsl_memdesc), hostptr, size);
        }
        if (ret) != 0 {
            return ret;
        }
        ((*(entry)).memdesc).gpuaddr = hostptr;
    }
    ret = memdesc_sg_virt(device, (((&raw mut (*(entry)).memdesc)) as *mut kgsl_memdesc), hostptr);
    if (((ret) != 0) && ((((kgsl_memdesc_use_cpu_map((((((&raw mut (*(entry)).memdesc)) as *mut kgsl_memdesc)) as *const kgsl_memdesc))) as i32)) != 0)) {
        kgsl_mmu_put_gpuaddr(pagetable, (((&raw mut (*(entry)).memdesc)) as *mut kgsl_memdesc));
    }
    return ret;
}

// source line 3060
unsafe extern "C" fn kgsl_setup_useraddr(mut device: *mut kgsl_device, mut pagetable: *mut kgsl_pagetable, mut entry: *mut kgsl_mem_entry, mut hostptr: u64, mut offset: u64, mut size: u64) -> i32 {
    if ((((hostptr) == ((0 as u64)))) || ((!(((((hostptr) & ((4095 as u64)))) == ((0 as u64))))))) {
        return ((22 as i32)).wrapping_neg();
    }
    return kgsl_setup_anon_useraddr(device, pagetable, entry, hostptr, offset, size);
}

// source line 3072
unsafe extern "C" fn _gpuobj_map_useraddr(mut device: *mut kgsl_device, mut pagetable: *mut kgsl_pagetable, mut entry: *mut kgsl_mem_entry, mut param: *mut kgsl_gpuobj_import) -> i64 {
    let mut useraddr: kgsl_gpuobj_import_useraddr = core::mem::zeroed::<kgsl_gpuobj_import_useraddr>();
    { let __lp = ((&raw mut (*(param)).flags)) as *mut u64; let __old = *__lp; let __nv = (__old & ((6929055488 as u64))); *__lp = __nv; __nv };
    if ((((*(param)).flags) & ((8 as u64)))) != 0 {
        return ((((524 as i32)).wrapping_neg()) as i64);
    }
    kgsl_memdesc_init(device, (((&raw mut (*(entry)).memdesc)) as *mut kgsl_memdesc), (*(param)).flags);
    if (copy_from_user((((((&raw mut (useraddr))) as *mut kgsl_gpuobj_import_useraddr)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(param)).r#priv) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (8u64))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (((useraddr).virtaddr) > ((!((0 as u64))))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    return ((kgsl_setup_useraddr(device, pagetable, entry, (useraddr).virtaddr, (0 as u64), (*(param)).priv_len)) as i64);
}

// source line 3104
unsafe extern "C" fn check_and_warn_secured(mut device: *mut kgsl_device) -> bool {
    if kgsl_mmu_is_secured((((&raw mut (*(device)).mmu)) as *mut kgsl_mmu)) {
        return ((1 as i32)) != 0;
    }
    { let mut __ret_do_once: bool = true;
if ((core::hint::unlikely(__ret_do_once)) && (({ #[unsafe(link_section = ".data..once")]
#[used(compiler)]
static mut __already_done: bool = false;
let mut __ret_once: bool = ((0 as i32)) != 0;
if core::hint::unlikely((!(__already_done))) {
    __already_done = ((1 as i32)) != 0;
    __ret_once = ((1 as i32)) != 0;
}
((core::hint::unlikely(__ret_once)) as i64) }) != 0)) {
    { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"%s %s: Secure buffers are not supported\n\0".as_ptr()) as *const u8), dev_driver_string((((*(device)).dev) as *const device)), dev_name((((*(device)).dev) as *const device)));
    __kabi_asm_msm_kgsl_kgsl_2();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
}
((core::hint::unlikely(__ret_do_once)) as i64) };
    return ((0 as i32)) != 0;
}

// source line 3119
unsafe extern "C" fn _gpuobj_map_dma_buf(mut device: *mut kgsl_device, mut pagetable: *mut kgsl_pagetable, mut entry: *mut kgsl_mem_entry, mut param: *mut kgsl_gpuobj_import, mut fd: *mut i32) -> i64 {
    let mut iocoherent: bool = ((((*(param)).flags) & ((2147483648 as u64)))) != 0;
    let mut buf: kgsl_gpuobj_import_dma_buf = core::mem::zeroed::<kgsl_gpuobj_import_dma_buf>();
    let mut dmabuf: *mut dma_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
    let mut ret: i32 = 0 as i32;
    { let __lp = ((&raw mut (*(param)).flags)) as *mut u64; let __old = *__lp; let __nv = (__old & ((12918456072 as u64))); *__lp = __nv; __nv };
    kgsl_memdesc_init(device, (((&raw mut (*(entry)).memdesc)) as *mut kgsl_memdesc), (*(param)).flags);
    if (((((*(entry)).memdesc).flags) & ((8 as u64)))) != 0 {
        if (!(check_and_warn_secured(device))) {
            return ((((524 as i32)).wrapping_neg()) as i64);
        }
        atomic_or((((16 as u64)) as i32), (((&raw mut ((*(entry)).memdesc).r#priv)) as *mut atomic_t));
    }
    if (copy_struct_from_user((((((&raw mut (buf))) as *mut kgsl_gpuobj_import_dma_buf)) as *mut core::ffi::c_void), (4u64), (({ (1 as i32);
(((*(param)).r#priv) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (*(param)).priv_len)) != 0 {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    if (((buf).fd) < ((0 as i32))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    (*(fd)) = (buf).fd;
    dmabuf = dma_buf_get((buf).fd);
    if __kforge_is_err(((dmabuf) as *const core::ffi::c_void)) {
        return __kforge_ptr_err(((dmabuf) as *const core::ffi::c_void));
    }
    { let __lp = ((&raw mut ((*(entry)).memdesc).flags)) as *mut u64; let __old = *__lp; let __nv = (__old | ((((201326592 as u32)) as u64))); *__lp = __nv; __nv };
    if (((((kgsl_mmu_has_feature(device, (((3 as i32)) as u32))) as i32)) != 0) && (true)) {
        { let __lp = ((&raw mut ((*(entry)).memdesc).flags)) as *mut u64; let __old = *__lp; let __nv = (__old | ((2147483648 as u64))); *__lp = __nv; __nv };
    }
    ret = kgsl_setup_dma_buf(device, pagetable, entry, dmabuf);
    if (ret) != 0 {
        dma_buf_put(dmabuf);
    }
    return ((ret) as i64);
}

// source line 3196
unsafe extern "C" fn kgsl_process_add_stats(mut r#priv: *mut kgsl_process_private, mut r#type: u32, mut size: u64) {
    let mut ret: u64 = ((atomic64_add_return(((size) as i64), (((&raw mut ((*((((&raw mut (*(r#priv)).stats)) as *mut __anon_rec_f0e69463cffa)).wrapping_offset((r#type) as isize))).cur)) as *mut atomic64_t))) as u64);
    if ((ret) > (((*((((&raw mut (*(r#priv)).stats)) as *mut __anon_rec_f0e69463cffa)).wrapping_offset((r#type) as isize))).max)) {
        ((*((((&raw mut (*(r#priv)).stats)) as *mut __anon_rec_f0e69463cffa)).wrapping_offset((r#type) as isize))).max = ret;
    }
}

// source line 3205
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_get_stats(mut pid: i32) -> u64 {
    let mut process: *mut kgsl_process_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_process_private);
    let mut ret: u64 = 0 as u64;
    if ((pid) < ((0 as i32))) {
        return ((atomic_long_read((((((&raw mut ((kgsl_driver).stats).page_alloc)) as *mut atomic64_t)) as *const atomic64_t))) as u64);
    }
    process = kgsl_process_private_find(pid);
    if (!(!(process).is_null())) {
        return (0 as u64);
    }
    ret = ((atomic64_read((((((&raw mut ((*((((&raw mut (*(process)).stats)) as *mut __anon_rec_f0e69463cffa)).wrapping_offset(((0 as i32)) as isize))).cur)) as *mut atomic64_t)) as *const atomic64_t))) as u64);
    kgsl_process_private_put(process);
    return ret;
}

// source line 3224
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_ioctl_gpuobj_import(mut dev_priv: *mut kgsl_device_private, mut cmd: u32, mut data: *mut core::ffi::c_void) -> i64 {
    let mut private: *mut kgsl_process_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_process_private);
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut param: *mut kgsl_gpuobj_import = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_gpuobj_import);
    let mut entry: *mut kgsl_mem_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry);
    let mut ret: i32 = 0 as i32;
    let mut fd: i32 = 0 as i32;
    '__lbl_out: {
        '__lbl_unmap: {
            private = (*(dev_priv)).process_priv;
            device = (*(dev_priv)).device;
            param = ((data) as *mut kgsl_gpuobj_import);
            fd = ((1 as i32)).wrapping_neg();
            if (((((*(param)).r#type) != ((((2 as i32)) as u32)))) && ((((*(param)).r#type) != ((((3 as i32)) as u32))))) {
                return ((((524 as i32)).wrapping_neg()) as i64);
            }
            if ((((*(param)).flags) & ((17179869184 as u64)))) != 0 {
                return ((((22 as i32)).wrapping_neg()) as i64);
            }
            entry = kgsl_mem_entry_create();
            if ((entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry))) {
                return ((((12 as i32)).wrapping_neg()) as i64);
            }
            if (((*(param)).r#type) == ((((2 as i32)) as u32))) {
                ret = ((_gpuobj_map_useraddr(device, (*(private)).pagetable, entry, param)) as i32);
            } else {
                ret = ((_gpuobj_map_dma_buf(device, (*(private)).pagetable, entry, param, (((&raw mut (fd))) as *mut i32))) as i32);
            }
            if (ret) != 0 {
                break '__lbl_out;
            }
            if ((((*(entry)).memdesc).size) >= ((((1048576 as i32)) as u64))) {
                kgsl_memdesc_set_align((((&raw mut (*(entry)).memdesc)) as *mut kgsl_memdesc), (((20 as i32)) as u32));
            } else {
                if ((((*(entry)).memdesc).size) >= ((((65536 as i32)) as u64))) {
                    kgsl_memdesc_set_align((((&raw mut (*(entry)).memdesc)) as *mut kgsl_memdesc), (((16 as i32)) as u32));
                }
            }
            (*(param)).flags = ((*(entry)).memdesc).flags;
            ret = kgsl_mem_entry_attach_and_map(device, private, entry);
            if (ret) != 0 {
                break '__lbl_unmap;
            }
            (*(param)).id = (*(entry)).id;
            KGSL_STATS_ADD(((*(entry)).memdesc).size, (((&raw mut ((kgsl_driver).stats).mapped)) as *mut atomic64_t), (((&raw mut ((kgsl_driver).stats).mapped_max)) as *mut atomic64_t));
            kgsl_process_add_stats(private, kgsl_memdesc_usermem_type((((((&raw mut (*(entry)).memdesc)) as *mut kgsl_memdesc)) as *const kgsl_memdesc)), ((*(entry)).memdesc).size);
            trace_kgsl_mem_map(entry, fd);
            kgsl_mem_entry_commit_process(entry);
            kgsl_mem_entry_put(entry);
            return (0 as i64);
        } // label: unmap
        kgsl_sharedmem_free((((&raw mut (*(entry)).memdesc)) as *mut kgsl_memdesc));
    } // label: out
    kfree(((entry) as *const core::ffi::c_void));
    return ((ret) as i64);
    0 as i64
}

// source line 3291
unsafe extern "C" fn _map_usermem_addr(mut device: *mut kgsl_device, mut pagetable: *mut kgsl_pagetable, mut entry: *mut kgsl_mem_entry, mut hostptr: u64, mut offset: u64, mut size: u64) -> i64 {
    if (!(kgsl_mmu_has_feature(device, (((1 as i32)) as u32)))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (((((*(entry)).memdesc).flags) & ((8 as u64)))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    return ((kgsl_setup_useraddr(device, pagetable, entry, hostptr, offset, size)) as i64);
}

// source line 3307
unsafe extern "C" fn _map_usermem_dma_buf(mut device: *mut kgsl_device, mut pagetable: *mut kgsl_pagetable, mut entry: *mut kgsl_mem_entry, mut fd: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut dmabuf: *mut dma_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
    if (((((*(entry)).memdesc).flags) & ((8 as u64)))) != 0 {
        if (!(check_and_warn_secured(device))) {
            return ((95 as i32)).wrapping_neg();
        }
        atomic_or((((16 as u64)) as i32), (((&raw mut ((*(entry)).memdesc).r#priv)) as *mut atomic_t));
    }
    dmabuf = dma_buf_get(((fd) as i32));
    if IS_ERR_OR_NULL(((dmabuf) as *const core::ffi::c_void)) {
        ret = ((__kforge_ptr_err(((dmabuf) as *const core::ffi::c_void))) as i32);
        return (if (ret) != 0 { ret } else { ((22 as i32)).wrapping_neg() });
    }
    ret = kgsl_setup_dma_buf(device, pagetable, entry, dmabuf);
    if (ret) != 0 {
        dma_buf_put(dmabuf);
    }
    return ret;
}

// source line 3348
unsafe extern "C" fn verify_secure_access(mut device: *mut kgsl_device, mut entry: *mut kgsl_mem_entry, mut dmabuf: *mut dma_buf) -> i32 {
    let mut secure: bool = ((((((atomic_read((((((&raw mut ((*(entry)).memdesc).r#priv)) as *mut atomic_t)) as *const atomic_t))) as u64)) & ((16 as u64)))) != ((0 as u64)));
    let mut vmid_list: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut perms_list: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut nelems: u32 = (0 as u32);
    let mut i: i32 = 0 as i32;
    if (mem_buf_dma_buf_copy_vmperm(dmabuf, (((((&raw mut (vmid_list))) as *mut *mut u32)) as *mut *mut i32), (((((&raw mut (perms_list))) as *mut *mut u32)) as *mut *mut i32), (((((&raw mut (nelems))) as *mut u32)) as *mut i32))) != 0 {
        { {
}
_dev_info((((*(device)).dev) as *const device), ((b"Skipped access check\n\0".as_ptr()) as *const u8));
 };
        return (0 as i32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (nelems))) { break '__kf_loop_1; }
            if (((*(vmid_list).wrapping_offset((i) as isize))) == ((((10 as i32)) as u32))) {
                break '__kf_loop_1;
            }
        }
    }
    kfree(((vmid_list) as *const core::ffi::c_void));
    kfree(((perms_list) as *const core::ffi::c_void));
    if (!((((((secure) as i32)) ^ (((((((i) as u32)) == (nelems))) as i32)))) != 0)) {
        return ((1 as i32)).wrapping_neg();
    }
    if (((((secure) as i32)) != 0) && ((((mem_buf_dma_buf_exclusive_owner(dmabuf)) as i32)) != 0)) {
        return ((1 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 3385
unsafe extern "C" fn kgsl_setup_dma_buf(mut device: *mut kgsl_device, mut pagetable: *mut kgsl_pagetable, mut entry: *mut kgsl_mem_entry, mut dmabuf: *mut dma_buf) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut s: *mut scatterlist = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scatterlist);
    let mut sg_table: *mut sg_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table);
    let mut attach: *mut dma_buf_attachment = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf_attachment);
    let mut __loc_metadata: *mut kgsl_dma_buf_meta = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_dma_buf_meta);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        ret = (0 as i32);
        sg_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table);
        attach = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf_attachment);
        __loc_metadata = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((56u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((56u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut kgsl_dma_buf_meta);
        if (!(!(__loc_metadata).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        attach = dma_buf_attach(dmabuf, (*(device)).dev);
        if __kforge_is_err(((attach) as *const core::ffi::c_void)) {
            ret = ((__kforge_ptr_err(((attach) as *const core::ffi::c_void))) as i32);
            break '__lbl_out;
        }
        if (((((*(entry)).memdesc).flags) & ((2147483648 as u64)))) != 0 {
            { let __lp = ((&raw mut (*(attach)).dma_map_attrs)) as *mut u64; let __old = *__lp; let __nv = (__old | ((32 as u64))); *__lp = __nv; __nv };
        }
        (*(__loc_metadata)).dmabuf = dmabuf;
        (*(__loc_metadata)).attach = attach;
        (*(__loc_metadata)).entry = entry;
        (*(entry)).priv_data = ((__loc_metadata) as *mut core::ffi::c_void);
        ((*(entry)).memdesc).pagetable = pagetable;
        ((*(entry)).memdesc).size = (0 as u64);
        ((*(entry)).memdesc).ops = (((&raw const (kgsl_dmabuf_ops))) as *const kgsl_memdesc_ops);
        { let __lp = ((&raw mut ((*(entry)).memdesc).flags)) as *mut u64; let __old = *__lp; let __nv = (__old & ((!((268435456 as u64))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut ((*(entry)).memdesc).flags)) as *mut u64; let __old = *__lp; let __nv = (__old | ((((128 as i32)) as u64))); *__lp = __nv; __nv };
        sg_table = dma_buf_map_attachment_unlocked(attach, (0 as u32));
        if IS_ERR_OR_NULL(((sg_table) as *const core::ffi::c_void)) {
            ret = ((__kforge_ptr_err(((sg_table) as *const core::ffi::c_void))) as i32);
            break '__lbl_out;
        }
        (*(__loc_metadata)).table = sg_table;
        (*(entry)).priv_data = ((__loc_metadata) as *mut core::ffi::c_void);
        ((*(entry)).memdesc).sgt = sg_table;
        ret = verify_secure_access(device, entry, dmabuf);
        if (ret) != 0 {
            break '__lbl_out;
        }
        {
            s = (*(((*(entry)).memdesc).sgt)).sgl;
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut scatterlist = sg_next(s); s = __v; __v }; }
                if !(((s) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut scatterlist)))) { break '__kf_loop_1; }
                { let __lp = ((&raw mut ((*(entry)).memdesc).size)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(s)).length) as u64)); *__lp = __nv; __nv };
            }
        }
        if (!((((*(entry)).memdesc).size) != 0)) {
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        add_dmabuf_list(__loc_metadata);
        ((*(entry)).memdesc).size = ((((((*(entry)).memdesc).size).wrapping_add((4095 as u64)))) & ((!((4095 as u64)))));
    } // label: out
    if (ret) != 0 {
        if (!(IS_ERR_OR_NULL(((sg_table) as *const core::ffi::c_void)))) {
            dma_buf_unmap_attachment_unlocked(attach, sg_table, (0 as u32));
        }
        if (!(IS_ERR_OR_NULL(((attach) as *const core::ffi::c_void)))) {
            dma_buf_detach(dmabuf, attach);
        }
        kfree(((__loc_metadata) as *const core::ffi::c_void));
    }
    return ret;
    0 as i32
}

// source line 3476
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_get_egl_counts(mut entry: *mut kgsl_mem_entry, mut egl_surface_count: *mut i32, mut egl_image_count: *mut i32) {
    let mut __loc_metadata: *mut kgsl_dma_buf_meta = (((*(entry)).priv_data) as *mut kgsl_dma_buf_meta);
    let mut dle: *mut dmabuf_list_entry = (*(__loc_metadata)).dle;
    let mut scan_meta: *mut kgsl_dma_buf_meta = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_dma_buf_meta);
    let mut scan_mem_entry: *mut kgsl_mem_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry);
    if (!(!(dle).is_null())) {
        return;
    }
    spin_lock((((&raw mut (kgsl_dmabuf_lock))) as *mut spinlock));
    {
        scan_meta = { {
}
((((((((*((((&raw mut (*(dle)).dmabuf_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_dma_buf_meta) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut kgsl_dma_buf_meta = { {
}
(((((((((*(scan_meta)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_dma_buf_meta) }; scan_meta = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(scan_meta)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(dle)).dmabuf_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            scan_mem_entry = (*(scan_meta)).entry;
            match ((kgsl_memdesc_get_memtype((((((&raw mut (*(scan_mem_entry)).memdesc)) as *mut kgsl_memdesc)) as *const kgsl_memdesc))) as i128) {
                8 | 7 => '__kf_sw_2: {
                    { let __lp = (egl_surface_count) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    break '__kf_sw_2;
                },
                18 => '__kf_sw_2: {
                    { let __lp = (egl_image_count) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    break '__kf_sw_2;
                },
                _ => {}
            }
        }
    }
    spin_unlock((((&raw mut (kgsl_dmabuf_lock))) as *mut spinlock));
}

// source line 3504
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_get_dmabuf_inode_number(mut entry: *mut kgsl_mem_entry) -> u64 {
    let mut __loc_metadata: *mut kgsl_dma_buf_meta = (((*(entry)).priv_data) as *mut kgsl_dma_buf_meta);
    return (if !(__loc_metadata).is_null() { (*(file_inode((((*((*(__loc_metadata)).dmabuf)).file) as *const file)))).i_ino } else { (0 as u64) });
}

// source line 3521
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_ioctl_map_user_mem(mut dev_priv: *mut kgsl_device_private, mut cmd: u32, mut data: *mut core::ffi::c_void) -> i64 {
    let mut result: i32 = 0 as i32;
    let mut param: *mut kgsl_map_user_mem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_map_user_mem);
    let mut entry: *mut kgsl_mem_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry);
    let mut private: *mut kgsl_process_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_process_private);
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut memtype: u32 = 0 as u32;
    let mut flags: u64 = 0 as u64;
    '__lbl_error: {
        '__lbl_error_attach: {
            result = ((22 as i32)).wrapping_neg();
            param = ((data) as *mut kgsl_map_user_mem);
            entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry);
            private = (*(dev_priv)).process_priv;
            device = (*(dev_priv)).device;
            if ((((((*(param)).flags) as u64)) & ((8 as u64)))) != 0 {
                if (!(check_and_warn_secured(device))) {
                    return ((((95 as i32)).wrapping_neg()) as i64);
                }
                if ((((((*(param)).flags) as u64)) & ((268435456 as u64)))) != 0 {
                    return ((((22 as i32)).wrapping_neg()) as i64);
                }
            }
            entry = kgsl_mem_entry_create();
            if ((entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry))) {
                return ((((12 as i32)).wrapping_neg()) as i64);
            }
            memtype = (((*(param)).memtype).wrapping_add((((1 as i32)) as u32)));
            flags = (((((*(param)).flags) as u64)) & ((2449473288 as u64)));
            kgsl_memdesc_init(device, (((&raw mut (*(entry)).memdesc)) as *mut kgsl_memdesc), flags);
            match ((memtype) as i128) {
                3 => '__kf_sw_1: {
                    result = ((_map_usermem_addr(device, (*(private)).pagetable, entry, (*(param)).hostptr, (*(param)).offset, (*(param)).len)) as i32);
                    break '__kf_sw_1;
                },
                4 => '__kf_sw_1: {
                    if (((*(param)).offset) != ((0 as u64))) {
                        result = ((22 as i32)).wrapping_neg();
                    } else {
                        result = _map_usermem_dma_buf(device, (*(private)).pagetable, entry, (((*(param)).fd) as u32));
                    }
                    break '__kf_sw_1;
                },
                _ => '__kf_sw_1: {
                    result = ((95 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                },
            }
            if (result) != 0 {
                break '__lbl_error;
            }
            if ((((*(entry)).memdesc).size) >= ((((2097152 as i32)) as u64))) {
                kgsl_memdesc_set_align((((&raw mut (*(entry)).memdesc)) as *mut kgsl_memdesc), (((21 as i32)) as u32));
            } else {
                if ((((*(entry)).memdesc).size) >= ((((1048576 as i32)) as u64))) {
                    kgsl_memdesc_set_align((((&raw mut (*(entry)).memdesc)) as *mut kgsl_memdesc), (((20 as i32)) as u32));
                } else {
                    if ((((*(entry)).memdesc).size) >= ((((65536 as i32)) as u64))) {
                        kgsl_memdesc_set_align((((&raw mut (*(entry)).memdesc)) as *mut kgsl_memdesc), (((6 as i32)) as u32));
                    }
                }
            }
            (*(param)).flags = ((((*(entry)).memdesc).flags) as u32);
            result = kgsl_mem_entry_attach_and_map(device, private, entry);
            if (result) != 0 {
                break '__lbl_error_attach;
            }
            (*(param)).gpuaddr = ((((*(entry)).memdesc).gpuaddr).wrapping_add((((*(param)).offset) & ((!((4095 as u64)))))));
            KGSL_STATS_ADD((*(param)).len, (((&raw mut ((kgsl_driver).stats).mapped)) as *mut atomic64_t), (((&raw mut ((kgsl_driver).stats).mapped_max)) as *mut atomic64_t));
            kgsl_process_add_stats(private, kgsl_memdesc_usermem_type((((((&raw mut (*(entry)).memdesc)) as *mut kgsl_memdesc)) as *const kgsl_memdesc)), (*(param)).len);
            trace_kgsl_mem_map(entry, (*(param)).fd);
            kgsl_mem_entry_commit_process(entry);
            kgsl_mem_entry_put(entry);
            return ((result) as i64);
        } // label: error_attach
        kgsl_sharedmem_free((((&raw mut (*(entry)).memdesc)) as *mut kgsl_memdesc));
    } // label: error
    (*(param)).gpuaddr = (0 as u64);
    kfree(((entry) as *const core::ffi::c_void));
    return ((result) as i64);
    0 as i64
}

// source line 3639
unsafe extern "C" fn _kgsl_gpumem_sync_cache(mut entry: *mut kgsl_mem_entry, mut offset: u64, mut length: u64, mut op: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut cacheop: i32 = 0 as i32;
    '__lbl_done: {
        ret = (0 as i32);
        if (!(!(entry).is_null())) {
            return (0 as i32);
        }
        if (((((*(entry)).memdesc).flags) & ((8 as u64)))) != 0 {
            return (0 as i32);
        }
        if ((((op) & ((((3 as i32)) as u32)))) == ((((3 as i32)) as u32))) {
            cacheop = (2 as i32);
        } else {
            if (((op) & ((((1 as i32)) as u32)))) != 0 {
                cacheop = (3 as i32);
            } else {
                if (((op) & ((((2 as i32)) as u32)))) != 0 {
                    cacheop = (1 as i32);
                } else {
                    ret = ((22 as i32)).wrapping_neg();
                    break '__lbl_done;
                }
            }
        }
        if (!((((op) & (((((-2147483648i128) as i32)) as u32)))) != 0)) {
            offset = (0 as u64);
            length = ((*(entry)).memdesc).size;
        }
        if kgsl_cachemode_is_cached(((*(entry)).memdesc).flags) {
            trace_kgsl_mem_sync_cache(entry, offset, length, op);
            ret = kgsl_cache_range_op((((&raw mut (*(entry)).memdesc)) as *mut kgsl_memdesc), offset, length, ((cacheop) as u32));
        }
    } // label: done
    return ret;
    0 as i32
}

// source line 3686
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_ioctl_gpumem_sync_cache(mut dev_priv: *mut kgsl_device_private, mut cmd: u32, mut data: *mut core::ffi::c_void) -> i64 {
    let mut param: *mut kgsl_gpumem_sync_cache = ((data) as *mut kgsl_gpumem_sync_cache);
    let mut private: *mut kgsl_process_private = (*(dev_priv)).process_priv;
    let mut entry: *mut kgsl_mem_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry);
    let mut ret: i64 = 0 as i64;
    if (((*(param)).id) != ((0 as u32))) {
        entry = kgsl_sharedmem_find_id(private, (*(param)).id);
    } else {
        if (((*(param)).gpuaddr) != ((0 as u64))) {
            entry = kgsl_sharedmem_find(private, (*(param)).gpuaddr);
        }
    }
    if ((entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    ret = ((_kgsl_gpumem_sync_cache(entry, (*(param)).offset, (*(param)).length, (*(param)).op)) as i64);
    kgsl_mem_entry_put(entry);
    return ret;
}

// source line 3708
unsafe extern "C" fn mem_id_cmp(mut _a: *const core::ffi::c_void, mut _b: *const core::ffi::c_void) -> i32 {
    let mut a: *const u32 = ((_a) as *const u32);
    let mut b: *const u32 = ((_b) as *const u32);
    if (((*(a))) == ((*(b)))) {
        return (0 as i32);
    }
    return (if (((*(a))) > ((*(b)))) { (1 as i32) } else { ((1 as i32)).wrapping_neg() });
}

// source line 3719
#[inline(always)]
unsafe extern "C" fn check_full_flush(mut size: u64, mut op: i32) -> bool {
    return ((0 as i32)) != 0;
}

// source line 3737
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_ioctl_gpumem_sync_cache_bulk(mut dev_priv: *mut kgsl_device_private, mut cmd: u32, mut data: *mut core::ffi::c_void) -> i64 {
    let mut i: i32 = 0 as i32;
    let mut param: *mut kgsl_gpumem_sync_cache_bulk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_gpumem_sync_cache_bulk);
    let mut private: *mut kgsl_process_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_process_private);
    let mut id: u32 = 0 as u32;
    let mut last_id: u32 = 0 as u32;
    let mut id_list: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut actual_count: u32 = 0 as u32;
    let mut entries: *mut *mut kgsl_mem_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut kgsl_mem_entry);
    let mut ret: i64 = 0 as i64;
    let mut op_size: u64 = 0 as u64;
    let mut full_flush: bool = false;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut cachemode: u32 = 0 as u32;
    let mut entry: *mut kgsl_mem_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry);
    '__lbl_end: {
        param = ((data) as *mut kgsl_gpumem_sync_cache_bulk);
        private = (*(dev_priv)).process_priv;
        last_id = (0 as u32);
        id_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        actual_count = (0 as u32);
        entries = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut kgsl_mem_entry);
        ret = (0 as i64);
        op_size = (0 as u64);
        full_flush = ((0 as i32)) != 0;
        if (((((((*(param)).id_list) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u32)))) || ((((*(param)).count) == ((0 as u32)))))) || ((((((*(param)).count) as u64)) > ((1024 as u64))))) {
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        id_list = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof((((*(param)).count) as u64), (4u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof((((*(param)).count) as u64), (4u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u32);
        if ((id_list) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) {
            return ((((12 as i32)).wrapping_neg()) as i64);
        }
        entries = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kmalloc_array_noprof((((*(param)).count) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kmalloc_array_noprof((((*(param)).count) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut *mut kgsl_mem_entry);
        if ((entries) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut kgsl_mem_entry))) {
            ret = ((((12 as i32)).wrapping_neg()) as i64);
            break '__lbl_end;
        }
        if (copy_from_user(((id_list) as *mut core::ffi::c_void), (((*(param)).id_list) as *const core::ffi::c_void), (((((*(param)).count) as u64)).wrapping_mul((4u64))))) != 0 {
            ret = ((((14 as i32)).wrapping_neg()) as i64);
            break '__lbl_end;
        }
        sort(((id_list) as *mut core::ffi::c_void), (((*(param)).count) as u64), (4u64), Some(mem_id_cmp), (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, i32)>::None));
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(param)).count))) { break '__kf_loop_1; }
                entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry);
                id = (*(id_list).wrapping_offset((i) as isize));
                if ((id) == (last_id)) {
                    continue '__kf_loop_1;
                }
                entry = kgsl_sharedmem_find_id(private, id);
                if ((entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry))) {
                    continue '__kf_loop_1;
                }
                cachemode = ((kgsl_memdesc_get_cachemode((((((&raw mut (*(entry)).memdesc)) as *mut kgsl_memdesc)) as *const kgsl_memdesc))) as u32);
                if ((((cachemode) != ((((2 as i32)) as u32)))) && (((cachemode) != ((((3 as i32)) as u32))))) {
                    kgsl_mem_entry_put(entry);
                    continue '__kf_loop_1;
                }
                { let __old = op_size; let __nv = __old.wrapping_add(((*(entry)).memdesc).size); op_size = __nv; __nv };
                (*(entries).wrapping_offset(({ let __old = actual_count; let __nv = (__old).wrapping_add(1); actual_count = __nv; __old }) as isize)) = entry;
                full_flush = check_full_flush(op_size, (((*(param)).op) as i32));
                if full_flush {
                    trace_kgsl_mem_sync_full_cache(actual_count, op_size);
                    break '__kf_loop_1;
                }
                last_id = id;
            }
        }
        { let __lp = ((&raw mut (*(param)).op)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!(((-2147483648i128) as i32)))) as u32))); *__lp = __nv; __nv };
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (actual_count))) { break '__kf_loop_2; }
                if (!(full_flush)) {
                    _kgsl_gpumem_sync_cache((*(entries).wrapping_offset((i) as isize)), (0 as u64), ((*((*(entries).wrapping_offset((i) as isize)))).memdesc).size, (*(param)).op);
                }
                kgsl_mem_entry_put((*(entries).wrapping_offset((i) as isize)));
            }
        }
    } // label: end
    kfree(((entries) as *const core::ffi::c_void));
    kfree(((id_list) as *const core::ffi::c_void));
    return ret;
    0 as i64
}

// source line 3821
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_ioctl_sharedmem_flush_cache(mut dev_priv: *mut kgsl_device_private, mut cmd: u32, mut data: *mut core::ffi::c_void) -> i64 {
    let mut param: *mut kgsl_sharedmem_free = ((data) as *mut kgsl_sharedmem_free);
    let mut private: *mut kgsl_process_private = (*(dev_priv)).process_priv;
    let mut entry: *mut kgsl_mem_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry);
    let mut ret: i64 = 0 as i64;
    entry = kgsl_sharedmem_find(private, (*(param)).gpuaddr);
    if ((entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    ret = ((_kgsl_gpumem_sync_cache(entry, (0 as u64), ((*(entry)).memdesc).size, (((3 as i32)) as u32))) as i64);
    kgsl_mem_entry_put(entry);
    return ret;
}

// source line 3839
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_ioctl_gpuobj_sync(mut dev_priv: *mut kgsl_device_private, mut cmd: u32, mut data: *mut core::ffi::c_void) -> i64 {
    let mut private: *mut kgsl_process_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_process_private);
    let mut param: *mut kgsl_gpuobj_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_gpuobj_sync);
    let mut objs: *mut kgsl_gpuobj_sync_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_gpuobj_sync_obj);
    let mut entries: *mut *mut kgsl_mem_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut kgsl_mem_entry);
    let mut ret: i64 = 0 as i64;
    let mut size: u64 = 0 as u64;
    let mut i: i32 = 0 as i32;
    let mut ptr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        private = (*(dev_priv)).process_priv;
        param = ((data) as *mut kgsl_gpuobj_sync);
        ret = (0 as i64);
        size = (0 as u64);
        if (((((*(param)).count) == ((0 as u32)))) || ((((*(param)).count) > ((((128 as i32)) as u32))))) {
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        objs = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof((((*(param)).count) as u64), (24u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof((((*(param)).count) as u64), (24u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut kgsl_gpuobj_sync_obj);
        if ((objs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_gpuobj_sync_obj))) {
            return ((((12 as i32)).wrapping_neg()) as i64);
        }
        entries = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kmalloc_array_noprof((((*(param)).count) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kmalloc_array_noprof((((*(param)).count) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut *mut kgsl_mem_entry);
        if ((entries) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut kgsl_mem_entry))) {
            kfree(((objs) as *const core::ffi::c_void));
            return ((((12 as i32)).wrapping_neg()) as i64);
        }
        ptr = { (1 as i32);
(((*(param)).objs) as *mut core::ffi::c_void) };
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(param)).count))) { break '__kf_loop_1; }
                ret = ((copy_struct_from_user(((((((objs).wrapping_offset((i) as isize))) as *mut kgsl_gpuobj_sync_obj)) as *mut core::ffi::c_void), (24u64), ((ptr) as *const core::ffi::c_void), (((*(param)).obj_len) as u64))) as i64);
                if (ret) != 0 {
                    break '__lbl_out;
                }
                (*(entries).wrapping_offset((i) as isize)) = kgsl_sharedmem_find_id(private, ((*(objs).wrapping_offset((i) as isize))).id);
                if (((*(entries).wrapping_offset((i) as isize))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry))) {
                    continue '__kf_loop_1;
                }
                if (!((((((*(objs).wrapping_offset((i) as isize))).op) & (((((-2147483648i128) as i32)) as u32)))) != 0)) {
                    { let __old = size; let __nv = __old.wrapping_add(((*((*(entries).wrapping_offset((i) as isize)))).memdesc).size); size = __nv; __nv };
                } else {
                    if ((((*(objs).wrapping_offset((i) as isize))).offset) < (((*((*(entries).wrapping_offset((i) as isize)))).memdesc).size)) {
                        { let __old = size; let __nv = __old.wrapping_add(((((*((*(entries).wrapping_offset((i) as isize)))).memdesc).size).wrapping_sub(((*(objs).wrapping_offset((i) as isize))).offset))); size = __nv; __nv };
                    }
                }
                if check_full_flush(size, ((((*(objs).wrapping_offset((i) as isize))).op) as i32)) {
                    trace_kgsl_mem_sync_full_cache(((i) as u32), size);
                    break '__lbl_out;
                }
                { let __old = ptr; let __nv = (((__old) as *mut u8).wrapping_offset(((24u64)) as isize) as *mut core::ffi::c_void); ptr = __nv; __nv };
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !((((!((ret) != 0))) && (((((i) as u32)) < ((*(param)).count))))) { break '__kf_loop_2; }
                ret = ((_kgsl_gpumem_sync_cache((*(entries).wrapping_offset((i) as isize)), ((*(objs).wrapping_offset((i) as isize))).offset, ((*(objs).wrapping_offset((i) as isize))).length, ((*(objs).wrapping_offset((i) as isize))).op)) as i64);
            }
        }
    } // label: out
    {
        i = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(param)).count))) { break '__kf_loop_3; }
            kgsl_mem_entry_put((*(entries).wrapping_offset((i) as isize)));
        }
    }
    kfree(((entries) as *const core::ffi::c_void));
    kfree(((objs) as *const core::ffi::c_void));
    return ret;
    0 as i64
}

// source line 3905
unsafe extern "C" fn kgsl_update_fault_details(mut context: *mut kgsl_context, mut ptr: *mut core::ffi::c_void, mut faultnents: u32, mut faultsize: u32) -> i32 {
    let mut size: u32 = 0 as u32;
    let mut __UNIQUE_ID_x__919: u32 = 0 as u32;
    let mut __UNIQUE_ID_y__920: u32 = 0 as u32;
    let mut cur_idx: [u32; 2] = core::mem::zeroed::<[u32; 2]>();
    let mut fault_node: *mut kgsl_fault_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_fault_node);
    let mut faults: *mut kgsl_fault = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_fault);
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut fault: kgsl_fault = core::mem::zeroed::<kgsl_fault>();
    let mut fault_type: u32 = 0 as u32;
    let mut __UNIQUE_ID_x__921: u32 = 0 as u32;
    let mut __UNIQUE_ID_y__922: u32 = 0 as u32;
    '__lbl_err: {
        '__lbl_release_lock: {
            size = { let mut __UNIQUE_ID_x__919: u32 = (((24u64)) as u32);
let mut __UNIQUE_ID_y__920: u32 = faultsize;
(if ((__UNIQUE_ID_x__919) < (__UNIQUE_ID_y__920)) { __UNIQUE_ID_x__919 } else { __UNIQUE_ID_y__920 }) };
            cur_idx = { let mut __init: [u32; 2] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
            ret = (0 as i32);
            faults = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof((((2 as i32)) as u64), (24u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof((((2 as i32)) as u64), (24u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut kgsl_fault);
            if (!(!(faults).is_null())) {
                return ((12 as i32)).wrapping_neg();
            }
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < (faultnents))) { break '__kf_loop_1; }
                    fault = { let mut __init: kgsl_fault = core::mem::zeroed();
__init.fault = (0 as u64);
__init };
                    if (copy_from_user((((((&raw mut (fault))) as *mut kgsl_fault)) as *mut core::ffi::c_void), (((((ptr) as *mut u8).wrapping_offset((((((i) as u32)).wrapping_mul(faultsize))) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void), ((size) as u64))) != 0 {
                        ret = ((14 as i32)).wrapping_neg();
                        break '__lbl_err;
                    }
                    if (((fault).r#type) >= ((((2 as i32)) as u32))) {
                        ret = ((22 as i32)).wrapping_neg();
                        break '__lbl_err;
                    }
                    memcpy(((((((faults).wrapping_offset(((fault).r#type) as isize))) as *mut kgsl_fault)) as *mut core::ffi::c_void), (((((&raw mut (fault))) as *mut kgsl_fault)) as *const core::ffi::c_void), (24u64));
                }
            }
            mutex_lock((((&raw mut (*(context)).fault_lock)) as *mut mutex));
            {
                fault_node = { {
}
((((((((*((((&raw mut (*(context)).faults)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_fault_node) };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut kgsl_fault_node = { {
}
(((((((((*(fault_node)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_fault_node) }; fault_node = __v; __v }; }
                    if !((!((list_is_head((((((&raw mut (*(fault_node)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(context)).faults)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                    fault_type = (*(fault_node)).r#type;
                    if (((*((((&raw mut (cur_idx))) as *mut u32)).wrapping_offset((fault_type) as isize))) >= (((*(faults).wrapping_offset((fault_type) as isize))).count)) {
                        continue '__kf_loop_2;
                    }
                    match ((fault_type) as i128) {
                        1 => '__kf_sw_3: {
                            size = (((32u64)) as u32);
                        },
                        _ => {}
                    }
                    size = { let mut __UNIQUE_ID_x__921: u32 = size;
let mut __UNIQUE_ID_y__922: u32 = ((*(faults).wrapping_offset((fault_type) as isize))).size;
(if ((__UNIQUE_ID_x__921) < (__UNIQUE_ID_y__922)) { __UNIQUE_ID_x__921 } else { __UNIQUE_ID_y__922 }) };
                    if (copy_to_user({ (1 as i32);
((((((*(faults).wrapping_offset((fault_type) as isize))).fault).wrapping_add((((((*((((&raw mut (cur_idx))) as *mut u32)).wrapping_offset((fault_type) as isize))).wrapping_mul(((*(faults).wrapping_offset((fault_type) as isize))).size))) as u64)))) as *mut core::ffi::c_void) }, (((*(fault_node)).r#priv) as *const core::ffi::c_void), ((size) as u64))) != 0 {
                        ret = ((14 as i32)).wrapping_neg();
                        break '__lbl_release_lock;
                    }
                    { let __lp = ((((((&raw mut (cur_idx))) as *mut u32)).wrapping_offset((fault_type) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                }
            }
        } // label: release_lock
        mutex_unlock((((&raw mut (*(context)).fault_lock)) as *mut mutex));
    } // label: err
    kfree(((faults) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 3968
unsafe extern "C" fn kgsl_update_fault_count(mut context: *mut kgsl_context, mut faults: *mut core::ffi::c_void, mut faultnents: u32, mut faultsize: u32) -> i32 {
    let mut size: u32 = { let mut __UNIQUE_ID_x__923: u32 = (((24u64)) as u32);
let mut __UNIQUE_ID_y__924: u32 = faultsize;
(if ((__UNIQUE_ID_x__923) < (__UNIQUE_ID_y__924)) { __UNIQUE_ID_x__923 } else { __UNIQUE_ID_y__924 }) };
    let mut faultcount: [u32; 2] = { let mut __init: [u32; 2] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut fault_node: *mut kgsl_fault_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_fault_node);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    mutex_lock((((&raw mut (*(context)).fault_lock)) as *mut mutex));
    {
        fault_node = { {
}
((((((((*((((&raw mut (*(context)).faults)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_fault_node) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut kgsl_fault_node = { {
}
(((((((((*(fault_node)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_fault_node) }; fault_node = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(fault_node)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(context)).faults)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            { let __lp = ((((((&raw mut (faultcount))) as *mut u32)).wrapping_offset(((*(fault_node)).r#type) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        }
    }
    mutex_unlock((((&raw mut (*(context)).fault_lock)) as *mut mutex));
    {
        { { let __v: i32 = (0 as i32); i = __v; __v }; { let __v: i32 = (1 as i32); j = __v; __v } };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((((((i) as u32)) < (faultnents))) && (((j) < ((2 as i32)))))) { break '__kf_loop_2; }
            let mut fault: kgsl_fault = { let mut __init: kgsl_fault = core::mem::zeroed();
__init.fault = (0 as u64);
__init };
            if (!(((*((((&raw mut (faultcount))) as *mut u32)).wrapping_offset((j) as isize))) != 0)) {
                continue '__kf_loop_2;
            }
            (fault).r#type = ((j) as u32);
            (fault).count = (*((((&raw mut (faultcount))) as *mut u32)).wrapping_offset((j) as isize));
            if (copy_to_user(faults, (((((&raw mut (fault))) as *mut kgsl_fault)) as *const core::ffi::c_void), ((size) as u64))) != 0 {
                return ((14 as i32)).wrapping_neg();
            }
            { let __old = faults; let __nv = (((__old) as *mut u8).wrapping_offset((faultsize) as isize) as *mut core::ffi::c_void); faults = __nv; __nv };
            { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
        }
    }
    return (0 as i32);
}

// source line 4001
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_ioctl_get_fault_report(mut dev_priv: *mut kgsl_device_private, mut cmd: u32, mut data: *mut core::ffi::c_void) -> i64 {
    let mut param: *mut kgsl_fault_report = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_fault_report);
    let mut size: u32 = 0 as u32;
    let mut __UNIQUE_ID_x__925: u32 = 0 as u32;
    let mut __UNIQUE_ID_y__926: u32 = 0 as u32;
    let mut ptr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut context: *mut kgsl_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context);
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut fault: kgsl_fault = core::mem::zeroed::<kgsl_fault>();
    '__lbl_err: {
        param = ((data) as *mut kgsl_fault_report);
        size = { let mut __UNIQUE_ID_x__925: u32 = (((24u64)) as u32);
let mut __UNIQUE_ID_y__926: u32 = (*(param)).faultsize;
(if ((__UNIQUE_ID_x__925) < (__UNIQUE_ID_y__926)) { __UNIQUE_ID_x__925 } else { __UNIQUE_ID_y__926 }) };
        ptr = { (1 as i32);
(((*(param)).faultlist) as *mut core::ffi::c_void) };
        ret = (0 as i32);
        context = kgsl_context_get_owner(dev_priv, (*(param)).context_id);
        if (!(!(context).is_null())) {
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        if (((!(((((*(context)).flags) & ((((1073741824 as i32)) as u32)))) != 0))) || ((!(kgsl_context_invalid(context))))) {
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        if (!(((*(param)).faultlist) != 0)) {
            (*(param)).faultnents = (((2 as i32)) as u32);
            kgsl_context_put(context);
            return (0 as i64);
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(param)).faultnents))) { break '__kf_loop_1; }
                fault = { let mut __init: kgsl_fault = core::mem::zeroed();
__init.fault = (0 as u64);
__init };
                if (copy_from_user((((((&raw mut (fault))) as *mut kgsl_fault)) as *mut core::ffi::c_void), ((ptr) as *const core::ffi::c_void), ((size) as u64))) != 0 {
                    ret = ((14 as i32)).wrapping_neg();
                    break '__lbl_err;
                }
                if ((fault).fault) != 0 {
                    break '__kf_loop_1;
                }
                { let __old = ptr; let __nv = (((__old) as *mut u8).wrapping_offset(((*(param)).faultsize) as isize) as *mut core::ffi::c_void); ptr = __nv; __nv };
            }
        }
        ptr = { (1 as i32);
(((*(param)).faultlist) as *mut core::ffi::c_void) };
        if ((((i) as u32)) == ((*(param)).faultnents)) {
            ret = kgsl_update_fault_count(context, ptr, (*(param)).faultnents, (*(param)).faultsize);
        } else {
            ret = kgsl_update_fault_details(context, ptr, (*(param)).faultnents, (*(param)).faultsize);
        }
    } // label: err
    kgsl_context_put(context);
    return ((ret) as i64);
    0 as i64
}

// source line 4057
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_add_fault(mut context: *mut kgsl_context, mut r#type: u32, mut r#priv: *mut core::ffi::c_void) -> i32 {
    let mut fault: *mut kgsl_fault_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_fault_node);
    let mut p: *mut kgsl_fault_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_fault_node);
    let mut tmp: *mut kgsl_fault_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_fault_node);
    let mut length: i32 = (0 as i32);
    let mut tout: i64 = 0 as i64;
    if kgsl_context_is_bad(context) {
        return ((22 as i32)).wrapping_neg();
    }
    fault = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof((40u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof((40u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut kgsl_fault_node);
    if (!(!(fault).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(fault)).r#type = r#type;
    (*(fault)).r#priv = r#priv;
    (*(fault)).time = ktime_get();
    tout = ktime_sub_ms(ktime_get(), (((5000 as i32)) as u64));
    mutex_lock((((&raw mut (*(context)).fault_lock)) as *mut mutex));
    {
        { { let __v: *mut kgsl_fault_node = { {
}
((((((((*((((&raw mut (*(context)).faults)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_fault_node) }; p = __v; __v }; { let __v: *mut kgsl_fault_node = { {
}
(((((((((*(p)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_fault_node) }; tmp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut kgsl_fault_node = tmp; p = __v; __v }; { let __v: *mut kgsl_fault_node = { {
}
(((((((((*(tmp)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_fault_node) }; tmp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(p)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(context)).faults)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((ktime_compare((*(p)).time, tout)) > ((0 as i32))) {
                { let __old = length; let __nv = (__old).wrapping_add(1); length = __nv; __old };
                continue '__kf_loop_1;
            }
            list_del((((&raw mut (*(p)).node)) as *mut list_head));
            kfree((((*(p)).r#priv) as *const core::ffi::c_void));
            kfree(((p) as *const core::ffi::c_void));
        }
    }
    if ((length) == ((40 as i32))) {
        tmp = { {
}
((((((((*((((&raw mut (*(context)).faults)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_fault_node) };
        list_del((((&raw mut (*(tmp)).node)) as *mut list_head));
        kfree((((*(tmp)).r#priv) as *const core::ffi::c_void));
        kfree(((tmp) as *const core::ffi::c_void));
    }
    list_add_tail((((&raw mut (*(fault)).node)) as *mut list_head), (((&raw mut (*(context)).faults)) as *mut list_head));
    mutex_unlock((((&raw mut (*(context)).fault_lock)) as *mut mutex));
    return (0 as i32);
}

// source line 4103
unsafe extern "C" fn kgsl_filter_cachemode(mut flags: u64) -> u64 {
    if (({ {
    {
    }
}
{ { {
    {
    }
}
{
    {
    }
}
{
    {
    }
}
{
    {
    }
}
 };
((((((flags) & ((((201326592 as u32)) as u64)))) >> (((26 as i32)) as u32))) as u32) } }) == ((((2 as i32)) as u32))) {
        { let __old = flags; let __nv = (__old & ((!((((201326592 as u32)) as u64))))); flags = __nv; __nv };
        { let __old = flags; let __nv = (__old | ((((201326592 as u32)) as u64))); flags = __nv; __nv };
    }
    return flags;
}

// source line 4125
unsafe extern "C" fn cap_alignment(mut device: *mut kgsl_device, mut flags: u64) -> u64 {
    let mut align: u32 = (({ {
    {
    }
}
{ { {
    {
    }
}
{
    {
    }
}
{
    {
    }
}
{
    {
    }
}
 };
((((((flags) & ((((16711680 as i32)) as u64)))) >> (((16 as i32)) as u32))) as i32) } }) as u32);
    if ((align) >= ((((25 as i32)) as u32))) {
        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"Alignment too large; restricting to %dK\n\0".as_ptr()) as *const u8), (32768 as i32));
 };
        align = (((25 as i32)) as u32);
    }
    { let __old = flags; let __nv = (__old & ((!((((16711680 as i32)) as u64))))); flags = __nv; __nv };
    return ((flags) | ((({ {
    {
    }
}
{ { {
    {
    }
}
{
    {
    }
}
{
    {
    }
}
{
    {
    }
}
 };
((((((align) as i32)) << (((16 as i32)) as u32))) & ((16711680 as i32))) } }) as u64)));
}

// source line 4141
unsafe extern "C" fn gpumem_max_va_size(mut pt: *mut kgsl_pagetable, mut flags: u64) -> u64 {
    if (((flags) & ((4294967296 as u64)))) != 0 {
        return (((*(pt)).compat_va_end).wrapping_sub((*(pt)).compat_va_start));
    }
    return (((*(pt)).va_end).wrapping_sub((*(pt)).va_start));
}

// source line 4150
unsafe extern "C" fn gpumem_alloc_vbo_entry(mut dev_priv: *mut kgsl_device_private, mut size: u64, mut flags: u64) -> *mut kgsl_mem_entry {
    let mut private: *mut kgsl_process_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_process_private);
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut memdesc: *mut kgsl_memdesc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_memdesc);
    let mut entry: *mut kgsl_mem_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry);
    let mut pt: *mut kgsl_pagetable = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_pagetable);
    let mut ret: i32 = 0 as i32;
    '__lbl_out: {
        private = (*(dev_priv)).process_priv;
        device = (*(dev_priv)).device;
        if (((flags) & ((218103808 as u64)))) != 0 {
            return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut kgsl_mem_entry);
        }
        if (((flags) & ((2415919104 as u64)))) != 0 {
            return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut kgsl_mem_entry);
        }
        { let __old = flags; let __nv = (__old & ((55851351816 as u64))); flags = __nv; __nv };
        if (((((flags) & ((8 as u64)))) != 0) && ((!(check_and_warn_secured(device))))) {
            return ((__kforge_err_ptr((((((95 as i32)).wrapping_neg()) as i64)) as i64)) as *mut kgsl_mem_entry);
        }
        pt = (if (((flags) & ((8 as u64)))) != 0 { ((*(device)).mmu).securepagetable } else { (*(private)).pagetable });
        if (((!((size) != 0))) || (((size) > (gpumem_max_va_size(pt, flags))))) {
            return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut kgsl_mem_entry);
        }
        flags = cap_alignment(device, flags);
        entry = kgsl_mem_entry_create();
        if (!(!(entry).is_null())) {
            return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut kgsl_mem_entry);
        }
        memdesc = (((&raw mut (*(entry)).memdesc)) as *mut kgsl_memdesc);
        ret = kgsl_sharedmem_allocate_vbo(device, memdesc, size, flags);
        if (ret) != 0 {
            kfree(((entry) as *const core::ffi::c_void));
            return ((__kforge_err_ptr((((ret) as i64)) as i64)) as *mut kgsl_mem_entry);
        }
        if (((flags) & ((8 as u64)))) != 0 {
            atomic_or((((16 as u64)) as i32), (((&raw mut ((*(entry)).memdesc).r#priv)) as *mut atomic_t));
        }
        ret = kgsl_mem_entry_attach_to_process(device, private, entry);
        if (ret) != 0 {
            break '__lbl_out;
        }
        if (!((((flags) & ((34359738368 as u64)))) != 0)) {
            ret = kgsl_mmu_map_zero_page_to_range((*(memdesc)).pagetable, memdesc, (0 as u64), (*(memdesc)).size);
        }
        if (!((ret) != 0)) {
            trace_kgsl_mem_alloc(entry);
            kgsl_mem_entry_commit_process(entry);
            return entry;
        }
    } // label: out
    kgsl_sharedmem_free(memdesc);
    kfree(((entry) as *const core::ffi::c_void));
    return ((__kforge_err_ptr((((ret) as i64)) as i64)) as *mut kgsl_mem_entry);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry)
}

// source line 4222
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gpumem_alloc_entry(mut dev_priv: *mut kgsl_device_private, mut size: u64, mut flags: u64) -> *mut kgsl_mem_entry {
    let mut ret: i32 = 0 as i32;
    let mut private: *mut kgsl_process_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_process_private);
    let mut entry: *mut kgsl_mem_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry);
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut cachemode: u32 = 0 as u32;
    '__lbl_err: {
        private = (*(dev_priv)).process_priv;
        device = (*(dev_priv)).device;
        if (((flags) & ((17179869184 as u64)))) != 0 {
            return gpumem_alloc_vbo_entry(dev_priv, size, flags);
        }
        { let __old = flags; let __nv = (__old & ((15535701768 as u64))); flags = __nv; __nv };
        if (((((flags) & ((8 as u64)))) != 0) && ((!(check_and_warn_secured(device))))) {
            return ((__kforge_err_ptr((((((95 as i32)).wrapping_neg()) as i64)) as i64)) as *mut kgsl_mem_entry);
        }
        flags = cap_alignment(device, flags);
        if ((((size) == ((0 as u64)))) || (((size) > ((((!((0 as u32)))) as u64))))) {
            return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut kgsl_mem_entry);
        }
        flags = kgsl_filter_cachemode(flags);
        entry = kgsl_mem_entry_create();
        if ((entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry))) {
            return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut kgsl_mem_entry);
        }
        if ((((1 as i32)) != 0) && ((((kgsl_cachemode_is_cached(flags)) as i32)) != 0)) {
            { let __old = flags; let __nv = (__old | ((2147483648 as u64))); flags = __nv; __nv };
        }
        ret = kgsl_allocate_user(device, (((&raw mut (*(entry)).memdesc)) as *mut kgsl_memdesc), size, flags, (0 as u32));
        if ((ret) != ((0 as i32))) {
            break '__lbl_err;
        }
        ret = kgsl_mem_entry_attach_and_map(device, private, entry);
        if ((ret) != ((0 as i32))) {
            kgsl_sharedmem_free((((&raw mut (*(entry)).memdesc)) as *mut kgsl_memdesc));
            break '__lbl_err;
        }
        cachemode = ((kgsl_memdesc_get_cachemode((((((&raw mut (*(entry)).memdesc)) as *mut kgsl_memdesc)) as *const kgsl_memdesc))) as u32);
        if (((!((((flags) & ((8 as u64)))) != 0))) && ((((((((flags) & ((2147483648 as u64)))) != 0) && ((!(((cachemode) == ((((2 as i32)) as u32)))))))) || ((((((!((((flags) & ((2147483648 as u64)))) != 0))) && ((!(((cachemode) == ((((3 as i32)) as u32)))))))) && ((!(((cachemode) == ((((2 as i32)) as u32))))))))))) {
            atomic_or((((1024 as u64)) as i32), (((&raw mut ((*(entry)).memdesc).r#priv)) as *mut atomic_t));
        }
        kgsl_process_add_stats(private, kgsl_memdesc_usermem_type((((((&raw mut (*(entry)).memdesc)) as *mut kgsl_memdesc)) as *const kgsl_memdesc)), ((*(entry)).memdesc).size);
        trace_kgsl_mem_alloc(entry);
        kgsl_mem_entry_commit_process(entry);
        return entry;
    } // label: err
    kfree(((entry) as *const core::ffi::c_void));
    return ((__kforge_err_ptr((((ret) as i64)) as i64)) as *mut kgsl_mem_entry);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry)
}

// source line 4307
unsafe extern "C" fn copy_metadata(mut entry: *mut kgsl_mem_entry, mut __loc_metadata: u64, mut len: u32) {
    let mut i: u32 = 0 as u32;
    let mut size: u32 = 0 as u32;
    if ((len) == ((0 as u32))) {
        return;
    }
    size = { let mut __UNIQUE_ID_x__947: u32 = len;
let mut __UNIQUE_ID_y__948: u32 = (((64 as u64)) as u32);
(if ((__UNIQUE_ID_x__947) < (__UNIQUE_ID_y__948)) { __UNIQUE_ID_x__947 } else { __UNIQUE_ID_y__948 }) };
    if (copy_from_user((((((&raw mut (*(entry)).metadata)) as *mut u8)) as *mut core::ffi::c_void), (({ (1 as i32);
((__loc_metadata) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), ((size) as u64))) != 0 {
        memset((((((&raw mut (*(entry)).metadata)) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (65u64));
        return;
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) < (size))) && ((((((*((((&raw mut (*(entry)).metadata)) as *mut u8)).wrapping_offset((i) as isize))) as i32)) != ((0 as i32)))))) { break '__kf_loop_1; }
            if (!((((((((*((((&raw const (_ctype))) as *const u8)).wrapping_offset(((((*((((&raw mut (*(entry)).metadata)) as *mut u8)).wrapping_offset((i) as isize))) as i32)) as isize))) as i32)) & ((151 as i32)))) != ((0 as i32))))) {
                (*((((&raw mut (*(entry)).metadata)) as *mut u8)).wrapping_offset((i) as isize)) = (((63 as i32)) as u8);
            }
        }
    }
}

// source line 4329
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_ioctl_gpuobj_alloc(mut dev_priv: *mut kgsl_device_private, mut cmd: u32, mut data: *mut core::ffi::c_void) -> i64 {
    let mut param: *mut kgsl_gpuobj_alloc = ((data) as *mut kgsl_gpuobj_alloc);
    let mut entry: *mut kgsl_mem_entry = gpumem_alloc_entry(dev_priv, (*(param)).size, (*(param)).flags);
    if __kforge_is_err(((entry) as *const core::ffi::c_void)) {
        return __kforge_ptr_err(((entry) as *const core::ffi::c_void));
    }
    copy_metadata(entry, (*(param)).metadata, (*(param)).metadata_len);
    (*(param)).size = ((*(entry)).memdesc).size;
    (*(param)).flags = ((*(entry)).memdesc).flags;
    (*(param)).mmapsize = kgsl_memdesc_footprint((((((&raw mut (*(entry)).memdesc)) as *mut kgsl_memdesc)) as *const kgsl_memdesc));
    (*(param)).id = (*(entry)).id;
    kgsl_mem_entry_put(entry);
    return (0 as i64);
}

// source line 4353
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_ioctl_gpumem_alloc(mut dev_priv: *mut kgsl_device_private, mut cmd: u32, mut data: *mut core::ffi::c_void) -> i64 {
    let mut param: *mut kgsl_gpumem_alloc = ((data) as *mut kgsl_gpumem_alloc);
    let mut entry: *mut kgsl_mem_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry);
    let mut flags: u64 = (((*(param)).flags) as u64);
    { let __old = flags; let __nv = (__old & ((!((268435456 as u64))))); flags = __nv; __nv };
    entry = gpumem_alloc_entry(dev_priv, (*(param)).size, flags);
    if __kforge_is_err(((entry) as *const core::ffi::c_void)) {
        return __kforge_ptr_err(((entry) as *const core::ffi::c_void));
    }
    (*(param)).gpuaddr = ((*(entry)).memdesc).gpuaddr;
    (*(param)).size = ((*(entry)).memdesc).size;
    (*(param)).flags = ((((*(entry)).memdesc).flags) as u32);
    kgsl_mem_entry_put(entry);
    return (0 as i64);
}

// source line 4381
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_ioctl_gpumem_alloc_id(mut dev_priv: *mut kgsl_device_private, mut cmd: u32, mut data: *mut core::ffi::c_void) -> i64 {
    let mut param: *mut kgsl_gpumem_alloc_id = ((data) as *mut kgsl_gpumem_alloc_id);
    let mut entry: *mut kgsl_mem_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry);
    let mut flags: u64 = (((*(param)).flags) as u64);
    entry = gpumem_alloc_entry(dev_priv, (*(param)).size, flags);
    if __kforge_is_err(((entry) as *const core::ffi::c_void)) {
        return __kforge_ptr_err(((entry) as *const core::ffi::c_void));
    }
    (*(param)).id = (*(entry)).id;
    (*(param)).flags = ((((*(entry)).memdesc).flags) as u32);
    (*(param)).size = ((*(entry)).memdesc).size;
    (*(param)).mmapsize = kgsl_memdesc_footprint((((((&raw mut (*(entry)).memdesc)) as *mut kgsl_memdesc)) as *const kgsl_memdesc));
    (*(param)).gpuaddr = ((*(entry)).memdesc).gpuaddr;
    kgsl_mem_entry_put(entry);
    return (0 as i64);
}

// source line 4408
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_ioctl_gpumem_get_info(mut dev_priv: *mut kgsl_device_private, mut cmd: u32, mut data: *mut core::ffi::c_void) -> i64 {
    let mut private: *mut kgsl_process_private = (*(dev_priv)).process_priv;
    let mut param: *mut kgsl_gpumem_get_info = ((data) as *mut kgsl_gpumem_get_info);
    let mut entry: *mut kgsl_mem_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry);
    let mut result: i32 = (0 as i32);
    if (((*(param)).id) != ((0 as u32))) {
        entry = kgsl_sharedmem_find_id(private, (*(param)).id);
    } else {
        if (((*(param)).gpuaddr) != ((0 as u64))) {
            entry = kgsl_sharedmem_find(private, (*(param)).gpuaddr);
        }
    }
    if ((entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if ((((*(entry)).memdesc).gpuaddr) > ((!((0 as u64))))) {
        result = ((34 as i32)).wrapping_neg();
    }
    (*(param)).gpuaddr = ((*(entry)).memdesc).gpuaddr;
    (*(param)).id = (*(entry)).id;
    (*(param)).flags = ((((*(entry)).memdesc).flags) as u32);
    (*(param)).size = ((*(entry)).memdesc).size;
    (*(param)).mmapsize = kgsl_memdesc_footprint((((((&raw mut (*(entry)).memdesc)) as *mut kgsl_memdesc)) as *const kgsl_memdesc));
    (*(param)).useraddr = (0 as u64);
    kgsl_mem_entry_put(entry);
    return ((result) as i64);
}

// source line 4448
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_ioctl_gpuobj_info(mut dev_priv: *mut kgsl_device_private, mut cmd: u32, mut data: *mut core::ffi::c_void) -> i64 {
    let mut private: *mut kgsl_process_private = (*(dev_priv)).process_priv;
    let mut param: *mut kgsl_gpuobj_info = ((data) as *mut kgsl_gpuobj_info);
    let mut entry: *mut kgsl_mem_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry);
    if (((*(param)).id) == ((0 as u32))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    entry = kgsl_sharedmem_find_id(private, (*(param)).id);
    if ((entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    (*(param)).id = (*(entry)).id;
    (*(param)).gpuaddr = ((*(entry)).memdesc).gpuaddr;
    (*(param)).flags = ((*(entry)).memdesc).flags;
    (*(param)).size = ((*(entry)).memdesc).size;
    if (((((*(entry)).memdesc).flags) & ((17179869184 as u64)))) != 0 {
        (*(param)).va_len = (0 as u64);
    } else {
        (*(param)).va_len = kgsl_memdesc_footprint((((((&raw mut (*(entry)).memdesc)) as *mut kgsl_memdesc)) as *const kgsl_memdesc));
    }
    (*(param)).va_addr = (0 as u64);
    kgsl_mem_entry_put(entry);
    return (0 as i64);
}

// source line 4484
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_ioctl_gpuobj_set_info(mut dev_priv: *mut kgsl_device_private, mut cmd: u32, mut data: *mut core::ffi::c_void) -> i64 {
    let mut private: *mut kgsl_process_private = (*(dev_priv)).process_priv;
    let mut param: *mut kgsl_gpuobj_set_info = ((data) as *mut kgsl_gpuobj_set_info);
    let mut entry: *mut kgsl_mem_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry);
    let mut ret: i32 = (0 as i32);
    if (((*(param)).id) == ((0 as u32))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    entry = kgsl_sharedmem_find_id(private, (*(param)).id);
    if ((entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if ((((*(param)).flags) & ((((1 as i32)) as u64)))) != 0 {
        copy_metadata(entry, (*(param)).metadata, (*(param)).metadata_len);
    }
    if ((((*(param)).flags) & ((((2 as i32)) as u64)))) != 0 {
        if ({ { { {
    {
    }
}
{
    {
    }
}
{
    {
    }
}
{
    {
    }
}
 };
{
    {
    }
}
 };
(((!(((((((((*(param)).r#type) as i32)) << (((8 as i32)) as u32))) & ((!((65280 as i32)))))) != 0))) as i32) }) != 0 {
            { let __lp = ((&raw mut ((*(entry)).memdesc).flags)) as *mut u64; let __old = *__lp; let __nv = (__old & ((!((((65280 as i32)) as u64))))); *__lp = __nv; __nv };
            { let __lp = ((&raw mut ((*(entry)).memdesc).flags)) as *mut u64; let __old = *__lp; let __nv = (__old | ((({ {
    {
    }
}
{ { {
    {
    }
}
{
    {
    }
}
{
    {
    }
}
{
    {
    }
}
 };
(((((((*(param)).r#type) as i32)) << (((8 as i32)) as u32))) & ((65280 as i32))) } }) as u64))); *__lp = __nv; __nv };
        } else {
            ret = ((22 as i32)).wrapping_neg();
        }
    }
    kgsl_mem_entry_put(entry);
    return ((ret) as i64);
}

// source line 4523
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_ioctl_timestamp_event(mut dev_priv: *mut kgsl_device_private, mut cmd: u32, mut data: *mut core::ffi::c_void) -> i64 {
    let mut param: *mut kgsl_timestamp_event = ((data) as *mut kgsl_timestamp_event);
    let mut ret: i32 = 0 as i32;
    match (((*(param)).r#type) as i128) {
        2 => '__kf_sw_1: {
            ret = kgsl_add_fence_event((*(dev_priv)).device, (*(param)).context_id, (*(param)).timestamp, (*(param)).r#priv, (((*(param)).len) as i32), dev_priv);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            ret = ((22 as i32)).wrapping_neg();
        },
    }
    return ((ret) as i64);
}

// source line 4543
unsafe extern "C" fn kgsl_memstore_vm_fault(mut vmf: *mut vm_fault) -> u32 {
    let mut memdesc: *mut kgsl_memdesc = (((*((*(vmf)).vma)).vm_private_data) as *mut kgsl_memdesc);
    return (((*((*(memdesc)).ops)).vmfault).unwrap_unchecked())(memdesc, (*(vmf)).vma, vmf);
}

// source line 4554
#[inline(always)]
unsafe extern "C" fn kgsl_vm_flags_clear(mut vma: *mut vm_area_struct, mut flags: u64) {
    vm_flags_clear(vma, flags);
}

// source line 4563
#[inline(always)]
unsafe extern "C" fn kgsl_vm_flags_set(mut vma: *mut vm_area_struct, mut flags: u64) {
    vm_flags_set(vma, flags);
}

// source line 4573
unsafe extern "C" fn kgsl_mmap_memstore(mut file: *mut file, mut device: *mut kgsl_device, mut vma: *mut vm_area_struct) -> i32 {
    let mut memdesc: *mut kgsl_memdesc = (*(device)).memstore;
    let mut vma_size: u32 = (((((*(vma)).vm_end).wrapping_sub((*(vma)).vm_start))) as u32);
    if ((((*(vma)).vm_flags) & ((2 as u64)))) != 0 {
        return ((1 as i32)).wrapping_neg();
    }
    kgsl_vm_flags_clear(vma, (32 as u64));
    if (((*(memdesc)).size) != (((vma_size) as u64))) {
        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"Cannot partially map the memstore\n\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    (*(vma)).vm_page_prot = { let mut __init: pgprot_t = core::mem::zeroed();
__init.pgprot = ((((((*(vma)).vm_page_prot).pgprot) & ((!((28 as u64)))))) | ((27021597764222984 as u64)));
__init };
    (*(vma)).vm_private_data = ((memdesc) as *mut core::ffi::c_void);
    kgsl_vm_flags_set(vma, (((*((*(memdesc)).ops)).vmflags) as u64));
    (*(vma)).vm_ops = (((&raw const (kgsl_memstore_vm_ops))) as *const vm_operations_struct);
    (*(vma)).vm_file = file;
    (*(vma)).vm_pgoff = (0 as u64);
    return (0 as i32);
}

// source line 4611
unsafe extern "C" fn kgsl_gpumem_vm_open(mut vma: *mut vm_area_struct) {
    let mut entry: *mut kgsl_mem_entry = (((*(vma)).vm_private_data) as *mut kgsl_mem_entry);
    if (!(!(kgsl_mem_entry_get(entry)).is_null())) {
        (*(vma)).vm_private_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        return;
    }
    atomic_inc((((&raw mut (*(entry)).map_count)) as *mut atomic_t));
}

// source line 4624
unsafe extern "C" fn kgsl_gpumem_vm_fault(mut vmf: *mut vm_fault) -> u32 {
    let mut entry: *mut kgsl_mem_entry = (((*((*(vmf)).vma)).vm_private_data) as *mut kgsl_mem_entry);
    if (!(!(entry).is_null())) {
        return (((2 as i32)) as u32);
    }
    if (((!(!(((*(entry)).memdesc).ops).is_null()))) || ((!(((*(((*(entry)).memdesc).ops)).vmfault).is_some())))) {
        return (((2 as i32)) as u32);
    }
    return (((*(((*(entry)).memdesc).ops)).vmfault).unwrap_unchecked())((((&raw mut (*(entry)).memdesc)) as *mut kgsl_memdesc), (*(vmf)).vma, vmf);
}

// source line 4637
unsafe extern "C" fn kgsl_gpumem_vm_close(mut vma: *mut vm_area_struct) {
    let mut entry: *mut kgsl_mem_entry = (((*(vma)).vm_private_data) as *mut kgsl_mem_entry);
    if (!(!(entry).is_null())) {
        return;
    }
    if (!((atomic_dec_return((((&raw mut (*(entry)).map_count)) as *mut atomic_t))) != 0)) {
        atomic64_sub(((((*(entry)).memdesc).size) as i64), (((&raw mut (*((*(entry)).r#priv)).gpumem_mapped)) as *mut atomic64_t));
    }
    kgsl_mem_entry_put(entry);
}

// source line 4661
unsafe extern "C" fn get_mmap_entry(mut private: *mut kgsl_process_private, mut out_entry: *mut *mut kgsl_mem_entry, mut pgoff: u64, mut len: u64) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut entry: *mut kgsl_mem_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry);
    '__lbl_err_put: {
        ret = (0 as i32);
        entry = kgsl_sharedmem_find_id(private, ((pgoff) as u32));
        if ((entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry))) {
            entry = kgsl_sharedmem_find(private, ((pgoff) << (((12 as i32)) as u32)));
        }
        if (!(!(entry).is_null())) {
            return ((22 as i32)).wrapping_neg();
        }
        if (((((!(!(((*(entry)).memdesc).ops).is_null()))) || ((!(((*(((*(entry)).memdesc).ops)).vmflags) != 0))))) || ((!(((*(((*(entry)).memdesc).ops)).vmfault).is_some())))) {
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_err_put;
        }
        if (((((*(entry)).memdesc).flags) & ((((96 as i32)) as u64)))) != 0 {
            ret = ((16 as i32)).wrapping_neg();
            break '__lbl_err_put;
        }
        if kgsl_memdesc_use_cpu_map((((((&raw mut (*(entry)).memdesc)) as *mut kgsl_memdesc)) as *const kgsl_memdesc)) {
            if ((len) != (kgsl_memdesc_footprint((((((&raw mut (*(entry)).memdesc)) as *mut kgsl_memdesc)) as *const kgsl_memdesc)))) {
                ret = ((34 as i32)).wrapping_neg();
                break '__lbl_err_put;
            }
        } else {
            if ((((len) != (kgsl_memdesc_footprint((((((&raw mut (*(entry)).memdesc)) as *mut kgsl_memdesc)) as *const kgsl_memdesc))))) && (((len) != (((*(entry)).memdesc).size)))) {
                ret = ((34 as i32)).wrapping_neg();
                break '__lbl_err_put;
            }
        }
        (*(out_entry)) = entry;
        return (0 as i32);
    } // label: err_put
    kgsl_mem_entry_put(entry);
    return ret;
    0 as i32
}

// source line 4710
unsafe extern "C" fn _gpu_set_svm_region(mut private: *mut kgsl_process_private, mut entry: *mut kgsl_mem_entry, mut addr: u64, mut size: u64) -> u64 {
    let mut ret: i32 = kgsl_mmu_set_svm_region((*(private)).pagetable, (((&raw mut (*(entry)).memdesc)) as *mut kgsl_memdesc), addr, size);
    if ((ret) != ((0 as i32))) {
        return ((ret) as u64);
    }
    ret = kgsl_mmu_map((*(private)).pagetable, (((&raw mut (*(entry)).memdesc)) as *mut kgsl_memdesc));
    if (ret) != 0 {
        kgsl_mmu_put_gpuaddr((*(private)).pagetable, (((&raw mut (*(entry)).memdesc)) as *mut kgsl_memdesc));
        return ((ret) as u64);
    }
    kgsl_memfree_purge((*(private)).pagetable, ((*(entry)).memdesc).gpuaddr, ((*(entry)).memdesc).size);
    return addr;
}

// source line 4734
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_get_align(mut memdesc: *mut kgsl_memdesc) -> u64 {
    let mut bit: u32 = kgsl_memdesc_get_align(((memdesc) as *const kgsl_memdesc));
    if ((bit) >= ((((21 as i32)) as u32))) {
        return (((2097152 as i32)) as u64);
    } else {
        if ((bit) >= ((((20 as i32)) as u32))) {
            return (((1048576 as i32)) as u64);
        } else {
            if ((bit) >= ((((16 as i32)) as u32))) {
                return (((65536 as i32)) as u64);
            }
        }
    }
    return (4096 as u64);
}

// source line 4748
unsafe extern "C" fn set_svm_area(mut file: *mut file, mut entry: *mut kgsl_mem_entry, mut addr: u64, mut len: u64, mut flags: u64) -> u64 {
    let mut dev_priv: *mut kgsl_device_private = (((*(file)).private_data) as *mut kgsl_device_private);
    let mut private: *mut kgsl_process_private = (*(dev_priv)).process_priv;
    let mut ret: u64 = mm_get_unmapped_area(file, addr, len, (0 as u64), ((flags) & ((((16 as i32)) as u64))));
    if core::hint::likely((!(((((((ret) as *mut core::ffi::c_void)) as u64)) >= (((((4095 as i32)).wrapping_neg()) as u64)))))) {
        return _gpu_set_svm_region(private, entry, addr, len);
    }
    return ret;
}

// source line 4771
unsafe extern "C" fn get_svm_unmapped_area(mut file: *mut file, mut entry: *mut kgsl_mem_entry, mut addr: u64, mut len: u64, mut flags: u64) -> u64 {
    let mut dev_priv: *mut kgsl_device_private = (((*(file)).private_data) as *mut kgsl_device_private);
    let mut private: *mut kgsl_process_private = (*(dev_priv)).process_priv;
    let mut align: u64 = kgsl_get_align((((&raw mut (*(entry)).memdesc)) as *mut kgsl_memdesc));
    let mut ret: u64 = 0 as u64;
    let mut iova: u64 = 0 as u64;
    let mut start: u64 = (0 as u64);
    let mut end: u64 = (0 as u64);
    let mut vma: *mut vm_area_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vm_area_struct);
    if (((flags) & ((((16 as i32)) as u64)))) != 0 {
        if (!(((((addr) & (((align).wrapping_sub((((1 as i32)) as u64)))))) == ((0 as u64))))) {
            return ((((22 as i32)).wrapping_neg()) as u64);
        }
        return set_svm_area(file, entry, addr, len, flags);
    }
    if (addr) != 0 {
        if ((((addr) & (((align).wrapping_sub((((1 as i32)) as u64)))))) == ((0 as u64))) {
            ret = set_svm_area(file, entry, addr, len, flags);
            if core::hint::likely((!(((((((ret) as *mut core::ffi::c_void)) as u64)) >= (((((4095 as i32)).wrapping_neg()) as u64)))))) {
                return ret;
            }
        }
    }
    if (kgsl_mmu_svm_range((*(private)).pagetable, (((&raw mut (start))) as *mut u64), (((&raw mut (end))) as *mut u64), ((*(entry)).memdesc).flags)) != 0 {
        return ((((34 as i32)).wrapping_neg()) as u64);
    }
    iova = kgsl_mmu_find_svm_region((*(private)).pagetable, start, end, len, align);
    '__kf_loop_1: while core::hint::likely((!(((((((iova) as *mut core::ffi::c_void)) as u64)) >= (((((4095 as i32)).wrapping_neg()) as u64)))))) {
        vma = find_vma_intersection((*(get_current())).mm, iova, ((((iova).wrapping_add(len))).wrapping_sub((((1 as i32)) as u64))));
        if !(vma).is_null() {
            iova = (*(vma)).vm_start;
        } else {
            ret = set_svm_area(file, entry, iova, len, flags);
            if core::hint::likely((!(((((((ret) as *mut core::ffi::c_void)) as u64)) >= (((((4095 as i32)).wrapping_neg()) as u64)))))) {
                return ret;
            }
            if ((((ret) as i64)) == (((((16 as i32)).wrapping_neg()) as i64))) {
                return ((((16 as i32)).wrapping_neg()) as u64);
            }
        }
        iova = kgsl_mmu_find_svm_region((*(private)).pagetable, start, ((iova).wrapping_sub((((1 as i32)) as u64))), len, align);
    }
    return ((((12 as i32)).wrapping_neg()) as u64);
}

// source line 4837
unsafe extern "C" fn kgsl_get_unmapped_area(mut file: *mut file, mut addr: u64, mut len: u64, mut pgoff: u64, mut flags: u64) -> u64 {
    let mut val: u64 = 0 as u64;
    let mut vma_offset: u64 = ((pgoff) << (((12 as i32)) as u32));
    let mut dev_priv: *mut kgsl_device_private = (((*(file)).private_data) as *mut kgsl_device_private);
    let mut private: *mut kgsl_process_private = (*(dev_priv)).process_priv;
    let mut device: *mut kgsl_device = (*(dev_priv)).device;
    let mut entry: *mut kgsl_mem_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry);
    if ((vma_offset) == ((4026527744 as u64))) {
        return get_unmapped_area((core::ptr::null_mut::<core::ffi::c_void>() as *mut file), addr, len, pgoff, flags);
    }
    val = ((get_mmap_entry(private, (((&raw mut (entry))) as *mut *mut kgsl_mem_entry), pgoff, len)) as u64);
    if (val) != 0 {
        return val;
    }
    if kgsl_memdesc_is_secured((((((&raw mut (*(entry)).memdesc)) as *mut kgsl_memdesc)) as *const kgsl_memdesc)) {
        kgsl_mem_entry_put(entry);
        return ((((1 as i32)).wrapping_neg()) as u64);
    }
    if (!(kgsl_memdesc_use_cpu_map((((((&raw mut (*(entry)).memdesc)) as *mut kgsl_memdesc)) as *const kgsl_memdesc)))) {
        val = mm_get_unmapped_area(file, addr, len, (0 as u64), flags);
        if core::hint::unlikely(((((((val) as *mut core::ffi::c_void)) as u64)) >= (((((4095 as i32)).wrapping_neg()) as u64)))) {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"kgsl_get_unmapped_area\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"get_unmapped_area: pid %d addr %lx pgoff %lx len %ld failed error %d\n\0".as_ptr()) as *const u8), pid_nr((*(private)).pid), addr, pgoff, len, ((val) as i32));
 };
            }
        }
    } else {
        val = get_svm_unmapped_area(file, entry, addr, len, flags);
        if ((val) == (((((12 as i32)).wrapping_neg()) as u64))) {
            { let mut _wq: *mut workqueue_struct = (kgsl_driver).lockless_workqueue;
__flush_workqueue(_wq);
 };
            val = get_svm_unmapped_area(file, entry, addr, len, flags);
        }
        if core::hint::unlikely(((((((val) as *mut core::ffi::c_void)) as u64)) >= (((((4095 as i32)).wrapping_neg()) as u64)))) {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"kgsl_get_unmapped_area\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"_get_svm_area: pid %d addr %lx pgoff %lx len %ld failed error %d\n\0".as_ptr()) as *const u8), pid_nr((*(private)).pid), addr, pgoff, len, ((val) as i32));
 };
            }
        }
    }
    kgsl_mem_entry_put(entry);
    return val;
}

// source line 4886
unsafe extern "C" fn kgsl_mmap(mut file: *mut file, mut vma: *mut vm_area_struct) -> i32 {
    let mut cache: u32 = 0 as u32;
    let mut vma_offset: u64 = (((*(vma)).vm_pgoff) << (((12 as i32)) as u32));
    let mut dev_priv: *mut kgsl_device_private = (((*(file)).private_data) as *mut kgsl_device_private);
    let mut private: *mut kgsl_process_private = (*(dev_priv)).process_priv;
    let mut entry: *mut kgsl_mem_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry);
    let mut device: *mut kgsl_device = (*(dev_priv)).device;
    let mut flags: u64 = 0 as u64;
    let mut ret: i32 = 0 as i32;
    if (((*(vma)).vm_mm) != ((*(private)).mm)) {
        return ((13 as i32)).wrapping_neg();
    }
    if ((vma_offset) == ((4026527744 as u64))) {
        return kgsl_mmap_memstore(file, device, vma);
    }
    ret = get_mmap_entry(private, (((&raw mut (entry))) as *mut *mut kgsl_mem_entry), (*(vma)).vm_pgoff, (((*(vma)).vm_end).wrapping_sub((*(vma)).vm_start)));
    if (ret) != 0 {
        return ret;
    }
    kgsl_vm_flags_set(vma, (((*(((*(entry)).memdesc).ops)).vmflags) as u64));
    (*(vma)).vm_private_data = ((entry) as *mut core::ffi::c_void);
    cache = ((kgsl_memdesc_get_cachemode((((((&raw mut (*(entry)).memdesc)) as *mut kgsl_memdesc)) as *const kgsl_memdesc))) as u32);
    match ((cache) as i128) {
        2 => '__kf_sw_1: {
            (*(vma)).vm_page_prot = (*(vma)).vm_page_prot;
            if ((((*(vma)).vm_page_prot).pgprot) == (((*(vma)).vm_page_prot).pgprot)) {
                { let mut __ret_do_once: bool = true;
if ((core::hint::unlikely(__ret_do_once)) && (({ #[unsafe(link_section = ".data..once")]
#[used(compiler)]
static mut __already_done: bool = false;
let mut __ret_once: bool = ((0 as i32)) != 0;
if core::hint::unlikely((!(__already_done))) {
    __already_done = ((1 as i32)) != 0;
    __ret_once = ((1 as i32)) != 0;
}
((core::hint::unlikely(__ret_once)) as i64) }) != 0)) {
    { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"WRITETHROUGH is deprecated for arm64\0".as_ptr()) as *const u8));
    __kabi_asm_msm_kgsl_kgsl_3();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
}
((core::hint::unlikely(__ret_do_once)) as i64) };
            }
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            (*(vma)).vm_page_prot = (*(vma)).vm_page_prot;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            (*(vma)).vm_page_prot = { let mut __init: pgprot_t = core::mem::zeroed();
__init.pgprot = ((((((*(vma)).vm_page_prot).pgprot) & ((!((28 as u64)))))) | ((27021597764222984 as u64)));
__init };
            break '__kf_sw_1;
        },
    }
    (*(vma)).vm_ops = (((&raw const (kgsl_gpumem_vm_ops))) as *const vm_operations_struct);
    flags = ((*(entry)).memdesc).flags;
    if (((!((((flags) & ((2147483648 as u64)))) != 0))) && (((((cache) == ((((3 as i32)) as u32)))) || (((cache) == ((((2 as i32)) as u32))))))) {
        let mut i: i32 = 0 as i32;
        let mut addr: u64 = (*(vma)).vm_start;
        let mut m: *mut kgsl_memdesc = (((&raw mut (*(entry)).memdesc)) as *mut kgsl_memdesc);
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(m)).page_count))) { break '__kf_loop_2; }
                let mut page: *mut page = (*((*(m)).pages).wrapping_offset((i) as isize));
                vm_insert_page(vma, addr, page);
                { let __old = addr; let __nv = __old.wrapping_add((4096 as u64)); addr = __nv; __nv };
            }
        }
    }
    if !(((*(entry)).memdesc).shmem_filp).is_null() {
        fput((*(vma)).vm_file);
        (*(vma)).vm_file = get_file(((*(entry)).memdesc).shmem_filp);
    }
    (*(vma)).vm_pgoff = (0 as u64);
    if ((atomic_inc_return((((&raw mut (*(entry)).map_count)) as *mut atomic_t))) == ((1 as i32))) {
        atomic64_add(((((*(entry)).memdesc).size) as i64), (((&raw mut (*((*(entry)).r#priv)).gpumem_mapped)) as *mut atomic64_t));
    }
    trace_kgsl_mem_mmap(entry, (*(vma)).vm_start);
    return (0 as i32);
}

// source line 4981
unsafe extern "C" fn kgsl_read(mut filep: *mut file, mut buf: *mut u8, mut count: u64, mut pos: *mut i64) -> i64 {
    return simple_read_from_buffer(((buf) as *mut core::ffi::c_void), count, pos, ((b"OH HAI GPU\n\0".as_ptr()) as *const core::ffi::c_void), ((strlen(((b"OH HAI GPU\n\0".as_ptr()) as *const u8))).wrapping_add((((1 as i32)) as u64))));
}

// source line 5023
unsafe extern "C" fn _unregister_device(mut device: *mut kgsl_device) {
    let mut minor: i32 = 0 as i32;
    if (kobject::__bf_get_state_initialized((((&raw mut (*(device)).gpu_sysfs_kobj)) as *const kobject))) != 0 {
        kobject_put((((&raw mut (*(device)).gpu_sysfs_kobj)) as *mut kobject));
    }
    mutex_lock((((&raw mut (kgsl_driver).devlock)) as *mut mutex));
    {
        minor = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = minor; let __nv = (__old).wrapping_add(1); minor = __nv; __old }; }
            if !(((((minor) as u64)) < ((1 as u64)))) { break '__kf_loop_1; }
            if ((device) == ((*((((&raw mut (kgsl_driver).devp)) as *mut *mut kgsl_device)).wrapping_offset((minor) as isize)))) {
                device_destroy((((kgsl_driver).class) as *const class), (((((((kgsl_driver).major) >> (((20 as i32)) as u32))) << (((20 as i32)) as u32))) | (((minor) as u32))));
                (*((((&raw mut (kgsl_driver).devp)) as *mut *mut kgsl_device)).wrapping_offset((minor) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
                break '__kf_loop_1;
            }
        }
    }
    mutex_unlock((((&raw mut (kgsl_driver).devlock)) as *mut mutex));
}

// source line 5043
unsafe extern "C" fn kgsl_gpu_sysfs_attr_show(mut kobj: *mut kobject, mut __attr: *mut attribute, mut buf: *mut u8) -> i64 {
    let mut attr: *mut kgsl_gpu_sysfs_attr = { {
}
(((((((__attr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_gpu_sysfs_attr) };
    let mut device: *mut kgsl_device = { {
}
(((((((kobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((5584 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_device) };
    if ((*(attr)).show).is_some() {
        return (((*(attr)).show).unwrap_unchecked())(device, buf);
    }
    return ((((5 as i32)).wrapping_neg()) as i64);
}

// source line 5057
unsafe extern "C" fn kgsl_gpu_sysfs_attr_store(mut kobj: *mut kobject, mut __attr: *mut attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut attr: *mut kgsl_gpu_sysfs_attr = { {
}
(((((((__attr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_gpu_sysfs_attr) };
    let mut device: *mut kgsl_device = { {
}
(((((((kobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((5584 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_device) };
    if ((*(attr)).store).is_some() {
        return (((*(attr)).store).unwrap_unchecked())(device, buf, count);
    }
    return ((((5 as i32)).wrapping_neg()) as i64);
}

// source line 5072
unsafe extern "C" fn kgsl_gpu_sysfs_release(mut kobj: *mut kobject) {
}

// source line 5086
unsafe extern "C" fn _register_device(mut device: *mut kgsl_device) -> i32 {
    static mut dma_mask: u64 = (18446744073709551615 as u64);
    static mut dma_parms: device_dma_parameters = unsafe { core::mem::zeroed() };
    let mut minor: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut dev: u32 = 0 as u32;
    mutex_lock((((&raw mut (kgsl_driver).devlock)) as *mut mutex));
    {
        minor = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = minor; let __nv = (__old).wrapping_add(1); minor = __nv; __old }; }
            if !(((((minor) as u64)) < ((1 as u64)))) { break '__kf_loop_1; }
            if (((*((((&raw mut (kgsl_driver).devp)) as *mut *mut kgsl_device)).wrapping_offset((minor) as isize))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device))) {
                (*((((&raw mut (kgsl_driver).devp)) as *mut *mut kgsl_device)).wrapping_offset((minor) as isize)) = device;
                break '__kf_loop_1;
            }
        }
    }
    mutex_unlock((((&raw mut (kgsl_driver).devlock)) as *mut mutex));
    if ((((minor) as u64)) == ((1 as u64))) {
        { {
}
_printk(((b"\x013kgsl: minor devices exhausted\n\0".as_ptr()) as *const u8)) };
        return ((19 as i32)).wrapping_neg();
    }
    dev = (((((((kgsl_driver).major) >> (((20 as i32)) as u32))) << (((20 as i32)) as u32))) | (((minor) as u32)));
    (*(device)).dev = device_create((((kgsl_driver).class) as *const class), (((&raw mut (*((*(device)).pdev)).dev)) as *mut device), dev, ((device) as *mut core::ffi::c_void), (*(device)).name);
    if __kforge_is_err((((*(device)).dev) as *const core::ffi::c_void)) {
        mutex_lock((((&raw mut (kgsl_driver).devlock)) as *mut mutex));
        (*((((&raw mut (kgsl_driver).devp)) as *mut *mut kgsl_device)).wrapping_offset((minor) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
        mutex_unlock((((&raw mut (kgsl_driver).devlock)) as *mut mutex));
        ret = ((__kforge_ptr_err((((*(device)).dev) as *const core::ffi::c_void))) as i32);
        { {
}
_printk(((b"\x013kgsl: device_create(%s): %d\n\0".as_ptr()) as *const u8), (*(device)).name, ret) };
        return ret;
    }
    (*((*(device)).dev)).dma_mask = (((&raw mut (dma_mask))) as *mut u64);
    (*((*(device)).dev)).dma_parms = (((&raw mut (dma_parms))) as *mut device_dma_parameters);
    dma_set_max_seg_size((*(device)).dev, (((4294967295 as u64)) as u32));
    set_dma_ops((*(device)).dev, (core::ptr::null_mut::<core::ffi::c_void>() as *const dma_map_ops));
    { let mut __ret_warn_on: i32 = (((!((!((kobject_init_and_add((((&raw mut (*(device)).gpu_sysfs_kobj)) as *mut kobject), (((((&raw mut (kgsl_gpu_sysfs_ktype))) as *mut kobj_type)) as *const kobj_type), kernel_kobj, ((b"gpu\0".as_ptr()) as *const u8))) != 0))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_kgsl_4();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    return (0 as i32);
}

// source line 5138
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_request_irq(mut pdev: *mut platform_device, mut name: *const u8, mut handler: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, mut data: *mut core::ffi::c_void) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut num: i32 = platform_get_irq_byname(pdev, name);
    if ((num) < ((0 as i32))) {
        return num;
    }
    ret = devm_request_irq((((&raw mut (*(pdev)).dev)) as *mut device), ((num) as u32), handler, (((4 as i32)) as u64), name, data);
    if (ret) != 0 {
        { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"Unable to get interrupt %s: %d\n\0".as_ptr()) as *const u8), name, ret);
 };
        return ret;
    }
    disable_irq(((num) as u32));
    return num;
}

// source line 5159
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_request_irq_optional(mut pdev: *mut platform_device, mut name: *const u8, mut handler: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, mut data: *mut core::ffi::c_void) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut num: i32 = platform_get_irq_byname_optional(pdev, name);
    if ((num) < ((0 as i32))) {
        return num;
    }
    ret = devm_request_irq((((&raw mut (*(pdev)).dev)) as *mut device), ((num) as u32), handler, (((4 as i32)) as u64), name, data);
    if (ret) != 0 {
        { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"Unable to get interrupt %s: %d\n\0".as_ptr()) as *const u8), name, ret);
 };
        return ret;
    }
    disable_irq(((num) as u32));
    return num;
}

// source line 5180
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_of_property_read_ddrtype(mut node: *mut device_node, mut base: *const u8, mut ptr: *mut u32) -> i32 {
    let mut str: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut ddr: i32 = of_fdt_get_ddrtype();
    if ((ddr) >= ((0 as i32))) {
        let mut ret: i32 = snprintf((((&raw mut (str))) as *mut u8), (32u64), ((b"%s-ddr%d\0".as_ptr()) as *const u8), base, ddr);
        if ({ let mut __ret_warn_on: i32 = (((!((!(((((ret) as u64)) > ((32u64)))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_kgsl_5();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
            return ((12 as i32)).wrapping_neg();
        }
        if (!((of_property_read_u32(((node) as *const device_node), (((((&raw mut (str))) as *mut u8)) as *const u8), ptr)) != 0)) {
            return (0 as i32);
        }
    }
    return of_property_read_u32(((node) as *const device_node), base, ptr);
}

// source line 5206
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_device_platform_probe(mut device: *mut kgsl_device) -> i32 {
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut status: i32 = 0 as i32;
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_error: {
        '__lbl_error_pwrctrl_close: {
            pdev = (*(device)).pdev;
            status = ((22 as i32)).wrapping_neg();
            status = _register_device(device);
            if (status) != 0 {
                return status;
            }
            status = kgsl_pwrctrl_init(device);
            if (status) != 0 {
                break '__lbl_error;
            }
            (*(device)).events_worker = kthread_create_worker_on_node((0 as u32), ((1 as i32)).wrapping_neg(), ((b"kgsl-events\0".as_ptr()) as *mut u8));
            if __kforge_is_err((((*(device)).events_worker) as *const core::ffi::c_void)) {
                status = ((__kforge_ptr_err((((*(device)).events_worker) as *const core::ffi::c_void))) as i32);
                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"Failed to create events worker ret=%d\n\0".as_ptr()) as *const u8), status);
 };
                break '__lbl_error_pwrctrl_close;
            }
            sched_set_fifo((*((*(device)).events_worker)).task);
            status = kgsl_reclaim_init();
            if (status) != 0 {
                break '__lbl_error_pwrctrl_close;
            }
            {
                (*((((&raw mut (*(device)).context_lock)) as *mut rwlock))) = { let mut __init: rwlock = core::mem::zeroed();
__init.raw_lock.cnts.counter = (0 as i32);
__init.raw_lock.wait_lock.val.counter = (0 as i32);
__init };
            }
            {
                spinlock_check((((&raw mut (*(device)).submit_lock)) as *mut spinlock));
                (*((((&raw mut (*(device)).submit_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
            }
            idr_init((((&raw mut (*(device)).timelines)) as *mut idr));
            {
                spinlock_check((((&raw mut (*(device)).timelines_lock)) as *mut spinlock));
                (*((((&raw mut (*(device)).timelines_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
            }
            kgsl_device_debugfs_init(device);
            dma_set_coherent_mask((((&raw mut (*(pdev)).dev)) as *mut device), (18446744073709551615 as u64));
            kgsl_device_events_probe(device);
            kgsl_pwrctrl_init_sysfs(device);
            kgsl_mmu_sysfs_init((((&raw mut (*(device)).mmu)) as *mut kgsl_mmu));
            timer_init_key((((&raw mut (*(device)).work_period_timer)) as *mut timer_list), Some(kgsl_work_period_timer), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
            {
                spinlock_check((((&raw mut (*(device)).work_period_lock)) as *mut spinlock));
                (*((((&raw mut (*(device)).work_period_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
            }
            {
                {
                    __init_work((((&raw mut (*(device)).work_period_ws)) as *mut work_struct), (0 as i32));
                    (*((((&raw mut (*(device)).work_period_ws)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                    INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(device)).work_period_ws)) as *mut work_struct))).entry)) as *mut list_head));
                    (*((((&raw mut (*(device)).work_period_ws)) as *mut work_struct))).func = Some(_log_gpu_work_events);
                }
            }
            return (0 as i32);
        } // label: error_pwrctrl_close
        if (!(__kforge_is_err((((*(device)).events_worker) as *const core::ffi::c_void)))) {
            kthread_destroy_worker((*(device)).events_worker);
        }
        kgsl_pwrctrl_close(device);
    } // label: error
    _unregister_device(device);
    return status;
    0 as i32
}

// source line 5267
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_device_platform_remove(mut device: *mut kgsl_device) {
    timer_delete((((&raw mut (*(device)).work_period_timer)) as *mut timer_list));
    kthread_destroy_worker((*(device)).events_worker);
    kgsl_device_snapshot_close(device);
    idr_destroy((((&raw mut (*(device)).context_idr)) as *mut idr));
    idr_destroy((((&raw mut (*(device)).timelines)) as *mut idr));
    kgsl_device_events_remove(device);
    kgsl_free_globals(device);
    kgsl_pwrctrl_close(device);
    kgsl_device_debugfs_close(device);
    _unregister_device(device);
}

// source line 5288
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_core_exit() {
    kgsl_exit_page_pools();
    kgsl_eventlog_exit();
    if !((kgsl_driver).workqueue).is_null() {
        destroy_workqueue((kgsl_driver).workqueue);
        (kgsl_driver).workqueue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    }
    if !((kgsl_driver).lockless_workqueue).is_null() {
        destroy_workqueue((kgsl_driver).lockless_workqueue);
        (kgsl_driver).lockless_workqueue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    }
    kgsl_events_exit();
    kgsl_core_debugfs_close();
    kgsl_reclaim_close();
    if !(((kgsl_driver).virtdev).class).is_null() {
        device_unregister((((&raw mut (kgsl_driver).virtdev)) as *mut device));
    }
    if !((kgsl_driver).class).is_null() {
        class_destroy((((kgsl_driver).class) as *const class));
        (kgsl_driver).class = (core::ptr::null_mut::<core::ffi::c_void>() as *mut class);
    }
    kgsl_drawobjs_cache_exit();
    kfree((((memfree).list) as *const core::ffi::c_void));
    memset((((((&raw mut (memfree))) as *mut __anon_rec_2ea7bfa1e2f8)) as *mut core::ffi::c_void), (0 as i32), (16u64));
    unregister_chrdev_region((kgsl_driver).major, (((1 as u64)) as u32));
    sysstats_unregister_kgsl_stats_cb();
}

// source line 5333
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
pub unsafe extern "C" fn kgsl_core_init() -> i32 {
    let mut result: i32 = 0 as i32;
    let mut _res: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut dma_mask: u64 = (18446744073709551615 as u64);
    static mut dma_parms: device_dma_parameters = unsafe { core::mem::zeroed() };
    '__lbl_err: {
        result = (0 as i32);
        { {
}
_printk(((b"\x016boot_kpi: M - DRIVER KGSL Init\0".as_ptr()) as *const u8)) };
        result = alloc_chrdev_region((((&raw mut (kgsl_driver).major)) as *mut u32), (0 as u32), (((1 as u64)) as u32), ((b"kgsl\0".as_ptr()) as *const u8));
        if ((result) < ((0 as i32))) {
            { {
}
_printk(((b"\x013kgsl: alloc_chrdev_region failed err = %d\n\0".as_ptr()) as *const u8), result) };
            break '__lbl_err;
        }
        cdev_init((((&raw mut (kgsl_driver).cdev)) as *mut cdev), (((&raw const (kgsl_fops))) as *const file_operations));
        ((kgsl_driver).cdev).owner = (((&raw mut (__this_module))) as *mut module);
        ((kgsl_driver).cdev).ops = (((&raw const (kgsl_fops))) as *const file_operations);
        result = cdev_add((((&raw mut (kgsl_driver).cdev)) as *mut cdev), (((((kgsl_driver).major) >> (((20 as i32)) as u32))) << (((20 as i32)) as u32)), (((1 as u64)) as u32));
        if (result) != 0 {
            { {
}
_printk(((b"\x013kgsl: cdev_add() failed, dev_num= %d,result= %d\n\0".as_ptr()) as *const u8), (kgsl_driver).major, result) };
            break '__lbl_err;
        }
        (kgsl_driver).class = class_create(((b"kgsl\0".as_ptr()) as *const u8));
        if __kforge_is_err((((kgsl_driver).class) as *const core::ffi::c_void)) {
            result = ((__kforge_ptr_err((((kgsl_driver).class) as *const core::ffi::c_void))) as i32);
            { {
}
_printk(((b"\x013kgsl: failed to create class for kgsl\n\0".as_ptr()) as *const u8)) };
            break '__lbl_err;
        }
        ((kgsl_driver).virtdev).class = (((kgsl_driver).class) as *const class);
        dev_set_name((((&raw mut (kgsl_driver).virtdev)) as *mut device), ((b"kgsl\0".as_ptr()) as *const u8));
        result = device_register((((&raw mut (kgsl_driver).virtdev)) as *mut device));
        if (result) != 0 {
            put_device((((&raw mut (kgsl_driver).virtdev)) as *mut device));
            { {
}
_printk(((b"\x013kgsl: driver_register failed\n\0".as_ptr()) as *const u8)) };
            break '__lbl_err;
        }
        ((kgsl_driver).virtdev).dma_mask = (((&raw mut (dma_mask))) as *mut u64);
        ((kgsl_driver).virtdev).dma_parms = (((&raw mut (dma_parms))) as *mut device_dma_parameters);
        dma_set_max_seg_size((((&raw mut (kgsl_driver).virtdev)) as *mut device), (((4294967295 as u64)) as u32));
        set_dma_ops((((&raw mut (kgsl_driver).virtdev)) as *mut device), (core::ptr::null_mut::<core::ffi::c_void>() as *const dma_map_ops));
        (kgsl_driver).ptkobj = kobject_create_and_add(((b"pagetables\0".as_ptr()) as *const u8), (((&raw mut ((kgsl_driver).virtdev).kobj)) as *mut kobject));
        (kgsl_driver).prockobj = kobject_create_and_add(((b"proc\0".as_ptr()) as *const u8), (((&raw mut ((kgsl_driver).virtdev).kobj)) as *mut kobject));
        kgsl_core_debugfs_init();
        kgsl_sharedmem_init_sysfs();
        kgsl_probe_page_pools();
        kgsl_register_shmem_callback();
        INIT_LIST_HEAD((((&raw mut (kgsl_driver).process_list)) as *mut list_head));
        INIT_LIST_HEAD((((&raw mut (kgsl_driver).pagetable_list)) as *mut list_head));
        INIT_LIST_HEAD((((&raw mut (kgsl_driver).wp_list)) as *mut list_head));
        (kgsl_driver).workqueue = { { let mut _res: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = alloc_workqueue_noprof(((b"kgsl-workqueue\0".as_ptr()) as *const u8), (((74 as i32)) as u32), (0 as i32));
    {
    }
} else {
    _res = alloc_workqueue_noprof(((b"kgsl-workqueue\0".as_ptr()) as *const u8), (((74 as i32)) as u32), (0 as i32));
}
_res } };
        if (!(!((kgsl_driver).workqueue).is_null())) {
            { {
}
_printk(((b"\x013kgsl: Failed to allocate kgsl workqueue\n\0".as_ptr()) as *const u8)) };
            result = ((12 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        (kgsl_driver).lockless_workqueue = { { let mut _res__1: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = alloc_workqueue_noprof(((b"kgsl-lockless-work\0".as_ptr()) as *const u8), (((10 as i32)) as u32), (0 as i32));
    {
    }
} else {
    _res__1 = alloc_workqueue_noprof(((b"kgsl-lockless-work\0".as_ptr()) as *const u8), (((10 as i32)) as u32), (0 as i32));
}
_res__1 } };
        if (!(!((kgsl_driver).lockless_workqueue).is_null())) {
            { {
}
_printk(((b"\x013kgsl: Failed to allocate lockless workqueue\n\0".as_ptr()) as *const u8)) };
            result = ((12 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        kgsl_eventlog_init();
        kgsl_events_init();
        result = kgsl_drawobjs_cache_init();
        if (result) != 0 {
            break '__lbl_err;
        }
        (memfree).list = (({ { let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__3 = _kmalloc_array_noprof((((512 as i32)) as u64), (40u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__3 = _kmalloc_array_noprof((((512 as i32)) as u64), (40u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__3 } }) as *mut memfree_entry);
        sysstats_register_kgsl_stats_cb(Some(kgsl_get_stats));
        { {
}
_printk(((b"\x016boot_kpi: M - DRIVER KGSL Ready\0".as_ptr()) as *const u8)) };
        return (0 as i32);
    } // label: err
    kgsl_core_exit();
    return result;
    0 as i32
}

