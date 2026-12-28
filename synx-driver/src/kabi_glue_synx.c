/* Auto-generated per-TU Layer-2 Kernel ABI C glue: synx_driver::synx */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/atomic.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/file.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/fs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/poll.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/remoteproc/qcom_rproc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/sync_file.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/vmalloc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/out/target/product/onyx/obj/KERNEL_OBJ/include/generated/uapi/linux/version.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/synx-kernel/msm/synx/synx_debugfs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/synx-kernel/msm/synx/synx_util.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/synx-kernel/msm/synx/synx_hwfence.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/synx-kernel/msm/synx/synx_interop.h"

void __kabi_wrap_synx_driver_INIT_LIST_HEAD(struct list_head * __kf_p0) {
    (INIT_LIST_HEAD)(__kf_p0);
}

bool __kabi_wrap_synx_driver_IS_ERR_OR_NULL(const void * __kf_p0) {
    return (IS_ERR_OR_NULL)(__kf_p0);
}

void __kabi_wrap_synx_driver___hash_init(struct hlist_head * __kf_p0, unsigned int __kf_p1) {
    (__hash_init)(__kf_p0, __kf_p1);
}

int __kabi_wrap_synx_driver___ilog2_u32(u32 __kf_p0) {
    return (__ilog2_u32)(__kf_p0);
}

int __kabi_wrap_synx_driver___ilog2_u64(u64 __kf_p0) {
    return (__ilog2_u64)(__kf_p0);
}

void __kabi_wrap_synx_driver___init_work(struct work_struct * __kf_p0, int __kf_p1) {
    (__init_work)(__kf_p0, __kf_p1);
}

void __kabi_wrap_synx_driver___mutex_init(struct mutex * __kf_p0, const char * __kf_p1, struct lock_class_key * __kf_p2) {
    (__mutex_init)(__kf_p0, __kf_p1, __kf_p2);
}

void * __kabi_wrap_synx_driver__kmalloc_array_noprof(size_t __kf_p0, size_t __kf_p1, gfp_t __kf_p2, kmalloc_token_t __kf_p3) {
    return (_kmalloc_array_noprof)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void * __kabi_wrap_synx_driver__kzalloc_noprof(size_t __kf_p0, gfp_t __kf_p1, kmalloc_token_t __kf_p2) {
    return (_kzalloc_noprof)(__kf_p0, __kf_p1, __kf_p2);
}

s64 __kabi_wrap_synx_driver_atomic64_inc_return(atomic64_t * __kf_p0) {
    return (atomic64_inc_return)(__kf_p0);
}

bool __kabi_wrap_synx_driver_const_test_bit(unsigned long __kf_p0, const volatile unsigned long * __kf_p1) {
    return (const_test_bit)(__kf_p0, __kf_p1);
}

unsigned long __kabi_wrap_synx_driver_copy_from_user(void * __kf_p0, const void * __kf_p1, unsigned long __kf_p2) {
    return (copy_from_user)(__kf_p0, __kf_p1, __kf_p2);
}

unsigned long __kabi_wrap_synx_driver_copy_to_user(void * __kf_p0, const void * __kf_p1, unsigned long __kf_p2) {
    return (copy_to_user)(__kf_p0, __kf_p1, __kf_p2);
}

struct dma_fence * __kabi_wrap_synx_driver_dma_fence_get(struct dma_fence * __kf_p0) {
    return (dma_fence_get)(__kf_p0);
}

int __kabi_wrap_synx_driver_dma_fence_get_status_locked(struct dma_fence * __kf_p0) {
    return (dma_fence_get_status_locked)(__kf_p0);
}

bool __kabi_wrap_synx_driver_dma_fence_is_array(struct dma_fence * __kf_p0) {
    return (dma_fence_is_array)(__kf_p0);
}

void __kabi_wrap_synx_driver_dma_fence_put(struct dma_fence * __kf_p0) {
    (dma_fence_put)(__kf_p0);
}

void __kabi_wrap_synx_driver_dma_fence_set_error(struct dma_fence * __kf_p0, int __kf_p1) {
    (dma_fence_set_error)(__kf_p0, __kf_p1);
}

spinlock_t * __kabi_wrap_synx_driver_dma_fence_spinlock(struct dma_fence * __kf_p0) {
    return (dma_fence_spinlock)(__kf_p0);
}

bool __kabi_wrap_synx_driver_generic_test_bit(unsigned long __kf_p0, const volatile unsigned long * __kf_p1) {
    return (generic_test_bit)(__kf_p0, __kf_p1);
}

struct task_struct * __kabi_wrap_synx_driver_get_current(void) {
    return (get_current)();
}

u32 __kabi_wrap_synx_driver_hash_32(u32 __kf_p0, unsigned int __kf_p1) {
    return (hash_32)(__kf_p0, __kf_p1);
}

u32 __kabi_wrap_synx_driver_hash_64_generic(u64 __kf_p0, unsigned int __kf_p1) {
    return (hash_64_generic)(__kf_p0, __kf_p1);
}

void __kabi_wrap_synx_driver_hlist_add_head(struct hlist_node * __kf_p0, struct hlist_head * __kf_p1) {
    (hlist_add_head)(__kf_p0, __kf_p1);
}

void __kabi_wrap_synx_driver_kref_get(struct kref * __kf_p0) {
    (kref_get)(__kf_p0);
}

void __kabi_wrap_synx_driver_kref_init(struct kref * __kf_p0) {
    (kref_init)(__kf_p0);
}

void __kabi_wrap_synx_driver_list_add(struct list_head * __kf_p0, struct list_head * __kf_p1) {
    (list_add)(__kf_p0, __kf_p1);
}

void __kabi_wrap_synx_driver_list_del(struct list_head * __kf_p0) {
    (list_del)(__kf_p0);
}

void __kabi_wrap_synx_driver_list_del_init(struct list_head * __kf_p0) {
    (list_del_init)(__kf_p0);
}

int __kabi_wrap_synx_driver_list_empty(const struct list_head * __kf_p0) {
    return (list_empty)(__kf_p0);
}

int __kabi_wrap_synx_driver_list_is_head(const struct list_head * __kf_p0, const struct list_head * __kf_p1) {
    return (list_is_head)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_synx_driver_mem_alloc_profiling_enabled(void) {
    return (mem_alloc_profiling_enabled)();
}

unsigned long __kabi_wrap_synx_driver_msecs_to_jiffies(const unsigned int __kf_p0) {
    return (msecs_to_jiffies)(__kf_p0);
}

void __kabi_wrap_synx_driver_mutex_destroy(struct mutex * __kf_p0) {
    (mutex_destroy)(__kf_p0);
}

void __kabi_wrap_synx_driver_poll_wait(struct file * __kf_p0, wait_queue_head_t * __kf_p1, poll_table * __kf_p2) {
    (poll_wait)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_synx_driver_queue_work(struct workqueue_struct * __kf_p0, struct work_struct * __kf_p1) {
    return (queue_work)(__kf_p0, __kf_p1);
}

void __kabi_wrap_synx_driver_set_bit(long __kf_p0, volatile unsigned long * __kf_p1) {
    (set_bit)(__kf_p0, __kf_p1);
}

void __kabi_wrap_synx_driver_spin_lock_bh(spinlock_t * __kf_p0) {
    (spin_lock_bh)(__kf_p0);
}

void __kabi_wrap_synx_driver_spin_unlock_bh(spinlock_t * __kf_p0) {
    (spin_unlock_bh)(__kf_p0);
}

void __kabi_wrap_synx_driver_spin_unlock_irqrestore(spinlock_t * __kf_p0, unsigned long __kf_p1) {
    (spin_unlock_irqrestore)(__kf_p0, __kf_p1);
}

raw_spinlock_t * __kabi_wrap_synx_driver_spinlock_check(spinlock_t * __kf_p0) {
    return (spinlock_check)(__kf_p0);
}

char * __kabi_wrap_synx_driver_synx_debug_str(int __kf_p0) {
    return (synx_debug_str)(__kf_p0);
}

u32 __kabi_wrap_synx_driver_synx_util_global_idx(u32 __kf_p0) {
    return (synx_util_global_idx)(__kf_p0);
}

bool __kabi_wrap_synx_driver_synx_util_is_external_object(struct synx_coredata * __kf_p0) {
    return (synx_util_is_external_object)(__kf_p0);
}

bool __kabi_wrap_synx_driver_synx_util_is_global_handle(u32 __kf_p0) {
    return (synx_util_is_global_handle)(__kf_p0);
}

bool __kabi_wrap_synx_driver_synx_util_is_global_object(struct synx_coredata * __kf_p0) {
    return (synx_util_is_global_object)(__kf_p0);
}

bool __kabi_wrap_synx_driver_synx_util_is_merged_object(struct synx_coredata * __kf_p0) {
    return (synx_util_is_merged_object)(__kf_p0);
}

bool __kabi_wrap_synx_driver_synx_util_is_valid_bind_type(u32 __kf_p0) {
    return (synx_util_is_valid_bind_type)(__kf_p0);
}

u32 __kabi_wrap_synx_driver_synx_util_map_params_to_type(u32 __kf_p0) {
    return (synx_util_map_params_to_type)(__kf_p0);
}

struct synx_coredata * __kabi_wrap_synx_driver_synx_util_obtain_object(struct synx_handle_coredata * __kf_p0) {
    return (synx_util_obtain_object)(__kf_p0);
}

struct dma_fence_array * __kabi_wrap_synx_driver_to_dma_fence_array(struct dma_fence * __kf_p0) {
    return (to_dma_fence_array)(__kf_p0);
}

void __kabi_asm_synx_driver_synx_1(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"msm/synx/synx.c\"; .popsection; .long 14472b - .; .short 1654; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_synx_driver_synx_2(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"msm/synx/synx.c\"; .popsection; .long 14472b - .; .short 1773; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

/* TU synx | 51 static-inline wrappers | 2 asm helpers | tracepoints=false */
