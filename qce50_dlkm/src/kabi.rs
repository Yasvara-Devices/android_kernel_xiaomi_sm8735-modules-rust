// ===========================================================================
// LAYER 2: Thin Kernel ABI Boundary (kabi.rs)
// Auto-discovered by kforge. When migrating Linux 6.12 -> 7.4-rc,
// only signatures in this file need reconciliation.
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;

#[inline(always)]
pub unsafe fn __kforge_is_err<T>(ptr: *const T) -> bool {
    (ptr as usize) >= (usize::MAX - 4094)
}
#[inline(always)]
pub unsafe fn __kforge_ptr_err<T>(ptr: *const T) -> i64 {
    ptr as isize as i64
}
#[inline(always)]
pub unsafe fn __kforge_err_ptr<T>(err: i64) -> *mut T {
    err as isize as *mut T
}
#[repr(transparent)]
pub struct __KfUsedPtr(pub *const ());
unsafe impl Sync for __KfUsedPtr {}

// Kernel ABI Surface Summary (80 total, 36 static-inline wrappers in kabi_glue.c, 0 asm helpers):
//   [driver    ] 2 symbols
//   [io        ] 5 symbols
//   [log       ] 3 symbols
//   [mm        ] 10 symbols
//   [of        ] 2 symbols
//   [other     ] 38 symbols
//   [power_clk ] 5 symbols
//   [string    ] 2 symbols
//   [sync      ] 8 symbols
//   [time      ] 5 symbols

extern "C" {
    // --- subsystem: driver (2 symbols) ---
    pub fn platform_get_irq(arg0: *mut platform_device, arg1: u32) -> i32;
    pub fn platform_get_resource_byname(arg0: *mut platform_device, arg1: u32, arg2: *const u8) -> *mut resource;
    // --- subsystem: io (5 symbols) ---
    pub fn __ioremap_prot(phys: u64, size: u64, prot: pgprot_t) -> *mut core::ffi::c_void;
    pub fn iounmap(addr: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_qce50_dlkm_readl_relaxed"]
    pub fn readl_relaxed(addr: *const core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_qce50_dlkm_writel"]
    pub fn writel(value: u32, addr: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_qce50_dlkm_writel_relaxed"]
    pub fn writel_relaxed(value: u32, addr: *mut core::ffi::c_void);
    // --- subsystem: log (3 symbols) ---
    pub fn _dev_info(dev: *const device, fmt: *const u8, ...);
    pub fn _dev_printk(level: *const u8, dev: *const device, fmt: *const u8, ...);
    pub fn _printk(fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (10 symbols) ---
    #[link_name = "__kabi_wrap_qce50_dlkm__kzalloc_noprof"]
    pub fn _kzalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qce50_dlkm_devm_kzalloc"]
    pub fn devm_kzalloc(dev: *mut device, size: u64, gfp: u32) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qce50_dlkm_dma_alloc_coherent"]
    pub fn dma_alloc_coherent(dev: *mut device, size: u64, dma_handle: *mut u64, gfp: u32) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qce50_dlkm_dma_free_coherent"]
    pub fn dma_free_coherent(dev: *mut device, size: u64, cpu_addr: *mut core::ffi::c_void, dma_handle: u64);
    pub fn dma_map_sg_attrs(dev: *mut device, sg: *mut scatterlist, nents: i32, dir: u32, attrs: u64) -> u32;
    #[link_name = "__kabi_wrap_qce50_dlkm_dma_set_max_seg_size"]
    pub fn dma_set_max_seg_size(dev: *mut device, size: u32);
    #[link_name = "__kabi_wrap_qce50_dlkm_dma_set_seg_boundary"]
    pub fn dma_set_seg_boundary(dev: *mut device, mask: u64);
    pub fn dma_unmap_sg_attrs(dev: *mut device, sg: *mut scatterlist, nents: i32, dir: u32, attrs: u64);
    #[link_name = "__kabi_wrap_qce50_dlkm_dma_unmap_single_attrs"]
    pub fn dma_unmap_single_attrs(dev: *mut device, addr: u64, size: u64, dir: u32, attrs: u64);
    pub fn kfree(objp: *const core::ffi::c_void);
    // --- subsystem: of (2 symbols) ---
    pub fn of_property_read_bool(np: *const device_node, propname: *const u8) -> bool;
    #[link_name = "__kabi_wrap_qce50_dlkm_of_property_read_u32"]
    pub fn of_property_read_u32(np: *const device_node, propname: *const u8, out_value: *mut u32) -> i32;
    // --- subsystem: other (38 symbols) ---
    pub fn IS_ERR(ptr: *const core::ffi::c_void) -> bool;
    pub fn PTR_ERR(ptr: *const core::ffi::c_void) -> i64;
    #[link_name = "__kabi_wrap_qce50_dlkm___cmpxchg_mb"]
    pub fn __cmpxchg_mb(ptr: *mut core::ffi::c_void, old: u64, new: u64, size: i32) -> u64;
    pub fn __compiletime_assert_577();
    pub fn __compiletime_assert_580();
    pub fn __compiletime_assert_583();
    pub fn __compiletime_assert_586();
    pub fn __compiletime_assert_591();
    pub fn __compiletime_assert_594();
    #[link_name = "__kabi_wrap_qce50_dlkm___fswab32"]
    pub fn __fswab32(val: u32) -> u32;
    #[link_name = "__kabi_wrap_qce50_dlkm_arch_local_irq_restore"]
    pub fn arch_local_irq_restore(flags: u64);
    #[link_name = "__kabi_wrap_qce50_dlkm_arch_local_irq_save"]
    pub fn arch_local_irq_save() -> u64;
    #[link_name = "__kabi_wrap_qce50_dlkm_crypto_aead_ivsize"]
    pub fn crypto_aead_ivsize(tfm: *mut crypto_aead) -> u32;
    #[link_name = "__kabi_wrap_qce50_dlkm_crypto_aead_reqtfm"]
    pub fn crypto_aead_reqtfm(req: *mut aead_request) -> *mut crypto_aead;
    #[link_name = "__kabi_wrap_qce50_dlkm_instrument_atomic_read_write"]
    pub fn instrument_atomic_read_write(v: *const core::ffi::c_void, size: u64);
    #[link_name = "__kabi_wrap_qce50_dlkm_list_add_tail"]
    pub fn list_add_tail(new: *mut list_head, head: *mut list_head);
    #[link_name = "__kabi_wrap_qce50_dlkm_list_del"]
    pub fn list_del(entry: *mut list_head);
    #[link_name = "__kabi_wrap_qce50_dlkm_list_is_head"]
    pub fn list_is_head(list: *const list_head, head: *const list_head) -> i32;
    #[link_name = "__kabi_wrap_qce50_dlkm_mem_alloc_profiling_enabled"]
    pub fn mem_alloc_profiling_enabled() -> bool;
    pub fn panic(fmt: *const u8, ...);
    #[link_name = "__kabi_wrap_qce50_dlkm_resource_size"]
    pub fn resource_size(res: *const resource) -> u64;
    pub fn sg_init_one(arg0: *mut scatterlist, arg1: *const core::ffi::c_void, arg2: u32);
    #[link_name = "__kabi_wrap_qce50_dlkm_sg_next"]
    pub fn sg_next(sg: *mut scatterlist) -> *mut scatterlist;
    #[link_name = "__kabi_wrap_qce50_dlkm_sg_virt"]
    pub fn sg_virt(sg: *mut scatterlist) -> *mut core::ffi::c_void;
    pub fn sps_alloc_endpoint() -> *mut sps_pipe;
    pub fn sps_bam_disable_irqs(dev: u64) -> i32;
    pub fn sps_bam_enable_irqs(dev: u64) -> i32;
    pub fn sps_connect(h: *mut sps_pipe, connect: *mut sps_connect) -> i32;
    pub fn sps_deregister_bam_device(dev_handle: u64) -> i32;
    pub fn sps_disconnect(h: *mut sps_pipe) -> i32;
    pub fn sps_free_endpoint(h: *mut sps_pipe) -> i32;
    pub fn sps_get_config(h: *mut sps_pipe, config: *mut sps_connect) -> i32;
    pub fn sps_pipe_reset(dev: u64, pipe: u32) -> i32;
    pub fn sps_register_bam_device(bam_props: *const sps_bam_props, dev_handle: *mut u64) -> i32;
    pub fn sps_register_event(h: *mut sps_pipe, reg: *mut sps_register_event) -> i32;
    pub fn sps_transfer(h: *mut sps_pipe, transfer: *mut sps_transfer) -> i32;
    pub fn sps_transfer_one(h: *mut sps_pipe, addr: u64, size: u32, user: *mut core::ffi::c_void, flags: u32) -> i32;
    #[link_name = "__kabi_wrap_qce50_dlkm_virt_to_phys"]
    pub fn virt_to_phys(x: *const core::ffi::c_void) -> u64;
    // --- subsystem: power_clk (5 symbols) ---
    #[link_name = "__kabi_wrap_qce50_dlkm_clk_disable_unprepare"]
    pub fn clk_disable_unprepare(clk: *mut clk);
    pub fn clk_get(dev: *mut device, id: *const u8) -> *mut clk;
    #[link_name = "__kabi_wrap_qce50_dlkm_clk_prepare_enable"]
    pub fn clk_prepare_enable(clk: *mut clk) -> i32;
    pub fn clk_put(clk: *mut clk);
    pub fn clk_set_rate(clk: *mut clk, rate: u64) -> i32;
    // --- subsystem: string (2 symbols) ---
    pub fn memcpy(arg0: *mut core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> *mut core::ffi::c_void;
    pub fn memset(arg0: *mut core::ffi::c_void, arg1: i32, arg2: u64) -> *mut core::ffi::c_void;
    // --- subsystem: sync (8 symbols) ---
    #[link_name = "__kabi_wrap_qce50_dlkm_atomic_dec"]
    pub fn atomic_dec(v: *mut atomic_t);
    #[link_name = "__kabi_wrap_qce50_dlkm_atomic_inc"]
    pub fn atomic_inc(v: *mut atomic_t);
    #[link_name = "__kabi_wrap_qce50_dlkm_atomic_inc_return"]
    pub fn atomic_inc_return(v: *mut atomic_t) -> i32;
    #[link_name = "__kabi_wrap_qce50_dlkm_atomic_read"]
    pub fn atomic_read(v: *const atomic_t) -> i32;
    #[link_name = "__kabi_wrap_qce50_dlkm_atomic_set"]
    pub fn atomic_set(v: *mut atomic_t, i: i32);
    #[link_name = "__kabi_wrap_qce50_dlkm_atomic_xchg"]
    pub fn atomic_xchg(v: *mut atomic_t, new: i32) -> i32;
    pub fn mutex_lock(lock: *mut mutex);
    pub fn mutex_unlock(lock: *mut mutex);
    // --- subsystem: time (5 symbols) ---
    pub fn mod_timer(timer: *mut timer_list, expires: u64) -> i32;
    #[link_name = "__kabi_wrap_qce50_dlkm_ndelay"]
    pub fn ndelay(nsec: u64);
    pub fn timer_delete(timer: *mut timer_list) -> i32;
    pub fn timer_init_key(timer: *mut timer_list, func: Option<unsafe extern "C" fn(*mut timer_list)>, flags: u32, name: *const u8, key: *mut lock_class_key);
    #[link_name = "__kabi_wrap_qce50_dlkm_usleep_range"]
    pub fn usleep_range(min: u64, max: u64);
    // --- external kernel globals ---
    pub static mut arm64_use_ng_mappings: bool;
    pub static mut jiffies: u64;
}
