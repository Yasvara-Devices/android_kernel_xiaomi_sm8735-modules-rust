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

// Kernel ABI Surface Summary (157 total, 84 static-inline wrappers in kabi_glue.c, 16 asm helpers):
//   [driver    ] 7 symbols
//   [irq_work  ] 5 symbols
//   [log       ] 6 symbols
//   [mm        ] 6 symbols
//   [of        ] 1 symbols
//   [other     ] 106 symbols
//   [power_clk ] 2 symbols
//   [string    ] 7 symbols
//   [sync      ] 14 symbols
//   [time      ] 3 symbols

extern "C" {
    // --- subsystem: driver (7 symbols) ---
    pub fn __platform_driver_register(arg0: *mut platform_driver, arg1: *mut module, mod_name: *const u8) -> i32;
    pub fn debugfs_create_dir(name: *const u8, parent: *mut dentry) -> *mut dentry;
    pub fn debugfs_create_file_full(name: *const u8, mode: u16, parent: *mut dentry, data: *mut core::ffi::c_void, aux: *const core::ffi::c_void, fops: *const file_operations) -> *mut dentry;
    pub fn debugfs_remove(dentry: *mut dentry);
    pub fn platform_driver_unregister(arg0: *mut platform_driver);
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm_platform_get_drvdata"]
    pub fn platform_get_drvdata(pdev: *const platform_device) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm_platform_set_drvdata"]
    pub fn platform_set_drvdata(pdev: *mut platform_device, data: *mut core::ffi::c_void);
    // --- subsystem: irq_work (5 symbols) ---
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm___init_work"]
    pub fn __init_work(work: *mut work_struct, onstack: i32);
    pub fn alloc_workqueue_noprof(fmt: *const u8, flags: u32, max_active: i32, ...) -> *mut workqueue_struct;
    pub fn cancel_work_sync(work: *mut work_struct) -> bool;
    pub fn queue_work_on(cpu: i32, wq: *mut workqueue_struct, work: *mut work_struct) -> bool;
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm_schedule_work"]
    pub fn schedule_work(work: *mut work_struct) -> bool;
    // --- subsystem: log (6 symbols) ---
    pub fn _dev_err(dev: *const device, fmt: *const u8, ...);
    pub fn _dev_info(dev: *const device, fmt: *const u8, ...);
    pub fn _dev_warn(dev: *const device, fmt: *const u8, ...);
    pub fn _printk(fmt: *const u8, ...) -> i32;
    pub fn scnprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    pub fn snprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (6 symbols) ---
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm__kmalloc_array_noprof"]
    pub fn _kmalloc_array_noprof(n: u64, size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm__kmalloc_noprof"]
    pub fn _kmalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm__kzalloc_noprof"]
    pub fn _kzalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    pub fn kfree(objp: *const core::ffi::c_void);
    pub fn kfree_sensitive(objp: *const core::ffi::c_void);
    pub fn ksize(objp: *const core::ffi::c_void) -> u64;
    // --- subsystem: of (1 symbols) ---
    pub fn of_icc_get(dev: *mut device, name: *const u8) -> *mut icc_path;
    // --- subsystem: other (106 symbols) ---
    pub fn ERR_PTR(error: i64) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm_INIT_LIST_HEAD"]
    pub fn INIT_LIST_HEAD(list: *mut list_head);
    pub fn IS_ERR(ptr: *const core::ffi::c_void) -> bool;
    pub fn PTR_ERR(ptr: *const core::ffi::c_void) -> i64;
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm___arch_xchg_mb"]
    pub fn __arch_xchg_mb(x: u64, ptr: *mut core::ffi::c_void, size: i32) -> u64;
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm___cmpxchg_mb"]
    pub fn __cmpxchg_mb(ptr: *mut core::ffi::c_void, old: u64, new: u64, size: i32) -> u64;
    pub fn __compiletime_assert_747();
    pub fn __compiletime_assert_748();
    pub fn __compiletime_assert_749();
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm___crypto_ahash_cast"]
    pub fn __crypto_ahash_cast(tfm: *mut crypto_tfm) -> *mut crypto_ahash;
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm___fswab16"]
    pub fn __fswab16(val: u16) -> u16;
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm___fswab32"]
    pub fn __fswab32(val: u32) -> u32;
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm_aead_request_ctx"]
    pub fn aead_request_ctx(req: *mut aead_request) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm_ahash_request_alloc_noprof"]
    pub fn ahash_request_alloc_noprof(tfm: *mut crypto_ahash, gfp: u32) -> *mut ahash_request;
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm_ahash_request_ctx"]
    pub fn ahash_request_ctx(req: *mut ahash_request) -> *mut core::ffi::c_void;
    pub fn ahash_request_free(req: *mut ahash_request);
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm_ahash_request_set_callback"]
    pub fn ahash_request_set_callback(req: *mut ahash_request, flags: u32, compl: Option<unsafe extern "C" fn(*mut core::ffi::c_void, i32)>, data: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm_ahash_request_set_crypt"]
    pub fn ahash_request_set_crypt(req: *mut ahash_request, src: *mut scatterlist, result: *mut u8, nbytes: u32);
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm_crypto_aead_alg"]
    pub fn crypto_aead_alg(tfm: *mut crypto_aead) -> *mut aead_alg;
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm_crypto_aead_authsize"]
    pub fn crypto_aead_authsize(tfm: *mut crypto_aead) -> u32;
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm_crypto_aead_ctx"]
    pub fn crypto_aead_ctx(tfm: *mut crypto_aead) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm_crypto_aead_ivsize"]
    pub fn crypto_aead_ivsize(tfm: *mut crypto_aead) -> u32;
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm_crypto_aead_reqtfm"]
    pub fn crypto_aead_reqtfm(req: *mut aead_request) -> *mut crypto_aead;
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm_crypto_aead_set_reqsize"]
    pub fn crypto_aead_set_reqsize(aead: *mut crypto_aead, reqsize: u32);
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm_crypto_aead_tfm"]
    pub fn crypto_aead_tfm(tfm: *mut crypto_aead) -> *mut crypto_tfm;
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm_crypto_ahash_clear_flags"]
    pub fn crypto_ahash_clear_flags(tfm: *mut crypto_ahash, flags: u32);
    pub fn crypto_ahash_digest(req: *mut ahash_request) -> i32;
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm_crypto_ahash_digestsize"]
    pub fn crypto_ahash_digestsize(tfm: *mut crypto_ahash) -> u32;
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm_crypto_ahash_reqtfm"]
    pub fn crypto_ahash_reqtfm(req: *mut ahash_request) -> *mut crypto_ahash;
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm_crypto_ahash_set_reqsize"]
    pub fn crypto_ahash_set_reqsize(tfm: *mut crypto_ahash, reqsize: u32);
    pub fn crypto_ahash_setkey(tfm: *mut crypto_ahash, key: *const u8, keylen: u32) -> i32;
    pub fn crypto_alloc_ahash(alg_name: *const u8, r#type: u32, mask: u32) -> *mut crypto_ahash;
    pub fn crypto_alloc_sync_skcipher(alg_name: *const u8, r#type: u32, mask: u32) -> *mut crypto_sync_skcipher;
    pub fn crypto_dequeue_request(queue: *mut crypto_queue) -> *mut crypto_async_request;
    pub fn crypto_enqueue_request(queue: *mut crypto_queue, request: *mut crypto_async_request) -> i32;
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm_crypto_free_ahash"]
    pub fn crypto_free_ahash(tfm: *mut crypto_ahash);
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm_crypto_free_sync_skcipher"]
    pub fn crypto_free_sync_skcipher(tfm: *mut crypto_sync_skcipher);
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm_crypto_get_backlog"]
    pub fn crypto_get_backlog(queue: *mut crypto_queue) -> *mut crypto_async_request;
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm_crypto_hash_alg_common"]
    pub fn crypto_hash_alg_common(tfm: *mut crypto_ahash) -> *mut hash_alg_common;
    pub fn crypto_init_queue(queue: *mut crypto_queue, max_qlen: u32);
    pub fn crypto_register_aead(alg: *mut aead_alg) -> i32;
    pub fn crypto_register_ahash(alg: *mut ahash_alg) -> i32;
    pub fn crypto_register_skcipher(alg: *mut skcipher_alg) -> i32;
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm_crypto_skcipher_alg"]
    pub fn crypto_skcipher_alg(tfm: *mut crypto_skcipher) -> *mut skcipher_alg;
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm_crypto_skcipher_ctx"]
    pub fn crypto_skcipher_ctx(tfm: *mut crypto_skcipher) -> *mut core::ffi::c_void;
    pub fn crypto_skcipher_decrypt(req: *mut skcipher_request) -> i32;
    pub fn crypto_skcipher_encrypt(req: *mut skcipher_request) -> i32;
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm_crypto_skcipher_get_flags"]
    pub fn crypto_skcipher_get_flags(tfm: *mut crypto_skcipher) -> u32;
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm_crypto_skcipher_ivsize"]
    pub fn crypto_skcipher_ivsize(tfm: *mut crypto_skcipher) -> u32;
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm_crypto_skcipher_reqtfm"]
    pub fn crypto_skcipher_reqtfm(req: *mut skcipher_request) -> *mut crypto_skcipher;
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm_crypto_skcipher_set_reqsize"]
    pub fn crypto_skcipher_set_reqsize(skcipher: *mut crypto_skcipher, reqsize: u32);
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm_crypto_sync_skcipher_clear_flags"]
    pub fn crypto_sync_skcipher_clear_flags(tfm: *mut crypto_sync_skcipher, flags: u32);
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm_crypto_sync_skcipher_set_flags"]
    pub fn crypto_sync_skcipher_set_flags(tfm: *mut crypto_sync_skcipher, flags: u32);
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm_crypto_sync_skcipher_setkey"]
    pub fn crypto_sync_skcipher_setkey(tfm: *mut crypto_sync_skcipher, key: *const u8, keylen: u32) -> i32;
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm_crypto_sync_skcipher_tfm"]
    pub fn crypto_sync_skcipher_tfm(tfm: *mut crypto_sync_skcipher) -> *mut crypto_tfm;
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm_crypto_tfm_alg_name"]
    pub fn crypto_tfm_alg_name(tfm: *mut crypto_tfm) -> *const u8;
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm_crypto_tfm_alg_type"]
    pub fn crypto_tfm_alg_type(tfm: *mut crypto_tfm) -> u32;
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm_crypto_tfm_ctx"]
    pub fn crypto_tfm_ctx(tfm: *mut crypto_tfm) -> *mut core::ffi::c_void;
    pub fn crypto_unregister_aead(alg: *mut aead_alg);
    pub fn crypto_unregister_ahash(alg: *mut ahash_alg);
    pub fn crypto_unregister_skcipher(alg: *mut skcipher_alg);
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm_get_current"]
    pub fn get_current() -> *mut task_struct;
    pub fn get_random_bytes(buf: *mut core::ffi::c_void, len: u64);
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm_init_llist_head"]
    pub fn init_llist_head(list: *mut llist_head);
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm_instrument_atomic_read_write"]
    pub fn instrument_atomic_read_write(v: *const core::ffi::c_void, size: u64);
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm_list_add_tail"]
    pub fn list_add_tail(new: *mut list_head, head: *mut list_head);
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm_list_del"]
    pub fn list_del(entry: *mut list_head);
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm_list_empty"]
    pub fn list_empty(head: *const list_head) -> i32;
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm_list_is_head"]
    pub fn list_is_head(list: *const list_head, head: *const list_head) -> i32;
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm_list_is_last"]
    pub fn list_is_last(list: *const list_head, head: *const list_head) -> i32;
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm_llist_add"]
    pub fn llist_add(new: *mut llist_node, head: *mut llist_head) -> bool;
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm_llist_del_all"]
    pub fn llist_del_all(head: *mut llist_head) -> *mut llist_node;
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm_llist_empty"]
    pub fn llist_empty(head: *const llist_head) -> bool;
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm_llist_next"]
    pub fn llist_next(node: *mut llist_node) -> *mut llist_node;
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm_local_bh_disable"]
    pub fn local_bh_disable();
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm_local_bh_enable"]
    pub fn local_bh_enable();
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm_mem_alloc_profiling_enabled"]
    pub fn mem_alloc_profiling_enabled() -> bool;
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm_msecs_to_jiffies"]
    pub fn msecs_to_jiffies(m: u32) -> u64;
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm_preempt_count"]
    pub fn preempt_count() -> i32;
    pub fn qce_ablk_cipher_req(handle: *mut core::ffi::c_void, req: *mut qce_req) -> i32;
    pub fn qce_aead_req(handle: *mut core::ffi::c_void, req: *mut qce_req) -> i32;
    pub fn qce_clear_driver_stats(handle: *mut core::ffi::c_void);
    pub fn qce_close(handle: *mut core::ffi::c_void) -> i32;
    pub fn qce_disable_clk(handle: *mut core::ffi::c_void) -> i32;
    pub fn qce_enable_clk(handle: *mut core::ffi::c_void) -> i32;
    pub fn qce_get_driver_stats(handle: *mut core::ffi::c_void);
    pub fn qce_hw_support(handle: *mut core::ffi::c_void, support: *mut ce_hw_support) -> i32;
    pub fn qce_open(pdev: *mut platform_device, rc: *mut i32) -> *mut core::ffi::c_void;
    pub fn qce_process_sha_req(handle: *mut core::ffi::c_void, s_req: *mut qce_sha_req) -> i32;
    pub fn scatterwalk_ffwd(dst: *mut scatterlist, src: *mut scatterlist, len: u32) -> *mut scatterlist;
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm_scatterwalk_map_and_copy"]
    pub fn scatterwalk_map_and_copy(buf: *mut core::ffi::c_void, sg: *mut scatterlist, start: u32, nbytes: u32, out: i32);
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm_sg_chain"]
    pub fn sg_chain(prv: *mut scatterlist, prv_nents: u32, sgl: *mut scatterlist);
    pub fn sg_copy_from_buffer(sgl: *mut scatterlist, nents: u32, buf: *const core::ffi::c_void, buflen: u64) -> u64;
    pub fn sg_copy_to_buffer(sgl: *mut scatterlist, nents: u32, buf: *mut core::ffi::c_void, buflen: u64) -> u64;
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm_sg_mark_end"]
    pub fn sg_mark_end(sg: *mut scatterlist);
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm_sg_next"]
    pub fn sg_next(sg: *mut scatterlist) -> *mut scatterlist;
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm_sg_set_buf"]
    pub fn sg_set_buf(sg: *mut scatterlist, buf: *const core::ffi::c_void, buflen: u32);
    pub fn simple_open(inode: *mut inode, file: *mut file) -> i32;
    pub fn simple_read_from_buffer(to: *mut core::ffi::c_void, count: u64, ppos: *mut i64, from: *const core::ffi::c_void, available: u64) -> i64;
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm_skcipher_request_alloc_noprof"]
    pub fn skcipher_request_alloc_noprof(tfm: *mut crypto_skcipher, gfp: u32) -> *mut skcipher_request;
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm_skcipher_request_ctx"]
    pub fn skcipher_request_ctx(req: *mut skcipher_request) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm_skcipher_request_free"]
    pub fn skcipher_request_free(req: *mut skcipher_request);
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm_skcipher_request_set_callback"]
    pub fn skcipher_request_set_callback(req: *mut skcipher_request, flags: u32, compl: Option<unsafe extern "C" fn(*mut core::ffi::c_void, i32)>, data: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm_skcipher_request_set_crypt"]
    pub fn skcipher_request_set_crypt(req: *mut skcipher_request, src: *mut scatterlist, dst: *mut scatterlist, cryptlen: u32, iv: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm_skcipher_request_set_sync_tfm"]
    pub fn skcipher_request_set_sync_tfm(req: *mut skcipher_request, tfm: *mut crypto_sync_skcipher);
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm_skcipher_request_zero"]
    pub fn skcipher_request_zero(req: *mut skcipher_request);
    // --- subsystem: power_clk (2 symbols) ---
    pub fn icc_put(path: *mut icc_path);
    pub fn icc_set_bw(path: *mut icc_path, avg_bw: u32, peak_bw: u32) -> i32;
    // --- subsystem: string (7 symbols) ---
    pub fn kmemdup_noprof(src: *const core::ffi::c_void, len: u64, gfp: u32) -> *mut core::ffi::c_void;
    pub fn memcmp(arg0: *const core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> i32;
    pub fn memcpy(arg0: *mut core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> *mut core::ffi::c_void;
    pub fn memset(arg0: *mut core::ffi::c_void, arg1: i32, arg2: u64) -> *mut core::ffi::c_void;
    pub fn sized_strscpy(arg0: *mut u8, arg1: *const u8, arg2: u64) -> i64;
    pub fn strlcat(arg0: *mut u8, arg1: *const u8, arg2: u64) -> u64;
    pub fn strlen(arg0: *const u8) -> u64;
    // --- subsystem: sync (14 symbols) ---
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm___mutex_init"]
    pub fn __mutex_init(lock: *mut mutex, name: *const u8, key: *mut lock_class_key);
    pub fn _raw_spin_lock_irqsave(lock: *mut raw_spinlock) -> u64;
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm_atomic_dec"]
    pub fn atomic_dec(v: *mut atomic_t);
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm_atomic_inc"]
    pub fn atomic_inc(v: *mut atomic_t);
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm_atomic_inc_return"]
    pub fn atomic_inc_return(v: *mut atomic_t) -> i32;
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm_atomic_read"]
    pub fn atomic_read(v: *const atomic_t) -> i32;
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm_atomic_set"]
    pub fn atomic_set(v: *mut atomic_t, i: i32);
    pub fn complete(arg0: *mut completion);
    pub fn mutex_lock(lock: *mut mutex);
    pub fn mutex_unlock(lock: *mut mutex);
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm_reinit_completion"]
    pub fn reinit_completion(x: *mut completion);
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm_spin_unlock_irqrestore"]
    pub fn spin_unlock_irqrestore(lock: *mut spinlock, flags: u64);
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm_spinlock_check"]
    pub fn spinlock_check(lock: *mut spinlock) -> *mut raw_spinlock;
    pub fn wait_for_completion_interruptible(x: *mut completion) -> i32;
    // --- subsystem: time (3 symbols) ---
    pub fn mod_timer(timer: *mut timer_list, expires: u64) -> i32;
    pub fn timer_delete_sync(timer: *mut timer_list) -> i32;
    pub fn timer_init_key(timer: *mut timer_list, func: Option<unsafe extern "C" fn(*mut timer_list)>, flags: u32, name: *const u8, key: *mut lock_class_key);
    // --- auto-extracted inline-asm helpers (kabi_glue.c) ---
    pub fn __kabi_asm_qcrypto_msm_dlkm_qcrypto_1();
    pub fn __kabi_asm_qcrypto_msm_dlkm_qcrypto_2();
    pub fn __kabi_asm_qcrypto_msm_dlkm_qcrypto_3();
    pub fn __kabi_asm_qcrypto_msm_dlkm_qcrypto_4();
    pub fn __kabi_asm_qcrypto_msm_dlkm_qcrypto_5();
    pub fn __kabi_asm_qcrypto_msm_dlkm_qcrypto_6();
    pub fn __kabi_asm_qcrypto_msm_dlkm_qcrypto_7();
    pub fn __kabi_asm_qcrypto_msm_dlkm_qcrypto_8();
    pub fn __kabi_asm_qcrypto_msm_dlkm_qcrypto_9();
    pub fn __kabi_asm_qcrypto_msm_dlkm_qcrypto_10();
    pub fn __kabi_asm_qcrypto_msm_dlkm_qcrypto_11();
    pub fn __kabi_asm_qcrypto_msm_dlkm_qcrypto_12();
    pub fn __kabi_asm_qcrypto_msm_dlkm_qcrypto_13();
    pub fn __kabi_asm_qcrypto_msm_dlkm_qcrypto_14();
    pub fn __kabi_asm_qcrypto_msm_dlkm_qcrypto_15();
    pub fn __kabi_asm_qcrypto_msm_dlkm_qcrypto_16();
    // --- external kernel globals ---
    pub static mut __this_module: module;
    pub static mut jiffies: u64;
    pub static mut qce_pm_table: qce_pm_table;
}
