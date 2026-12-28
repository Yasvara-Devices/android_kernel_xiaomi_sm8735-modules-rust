/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_kgsl::kgsl */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/uapi/linux/sched/types.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/bitfield.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/ctype.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/debugfs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/delay.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/dma-buf.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/dma-map-ops.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/fdtable.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/mem-buf.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/mman.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/include/linux/msm_kgsl.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/msm_sysstats.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of_fdt.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/pm_runtime.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/sort.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/soc/qcom/of_common.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/soc/qcom/secure_buffer.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/kgsl_compat.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/kgsl_debugfs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/kgsl_device.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/kgsl_eventlog.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/kgsl_pool.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/kgsl_reclaim.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/kgsl_sync.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/kgsl_sysfs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/kgsl_trace.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/kgsl_util.h"
#define CREATE_TRACE_POINTS
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/kgsl_power_trace.h"

void __kabi_wrap_msm_kgsl_INIT_LIST_HEAD(struct list_head * __kf_p0) {
    (INIT_LIST_HEAD)(__kf_p0);
}

bool __kabi_wrap_msm_kgsl_IS_ERR_OR_NULL(const void * __kf_p0) {
    return (IS_ERR_OR_NULL)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_KGSL_STATS_ADD(uint64_t __kf_p0, atomic_long_t * __kf_p1, atomic_long_t * __kf_p2) {
    (KGSL_STATS_ADD)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_msm_kgsl_PTR_ERR_OR_ZERO(const void * __kf_p0) {
    return (PTR_ERR_OR_ZERO)(__kf_p0);
}

int __kabi_wrap_msm_kgsl___ilog2_u32(u32 __kf_p0) {
    return (__ilog2_u32)(__kf_p0);
}

int __kabi_wrap_msm_kgsl___ilog2_u64(u64 __kf_p0) {
    return (__ilog2_u64)(__kf_p0);
}

void __kabi_wrap_msm_kgsl___init_work(struct work_struct * __kf_p0, int __kf_p1) {
    (__init_work)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_kgsl___mutex_init(struct mutex * __kf_p0, const char * __kf_p1, struct lock_class_key * __kf_p2) {
    (__mutex_init)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_msm_kgsl__kgsl_context_get(struct kgsl_context * __kf_p0) {
    return (_kgsl_context_get)(__kf_p0);
}

void * __kabi_wrap_msm_kgsl__kmalloc_array_noprof(size_t __kf_p0, size_t __kf_p1, gfp_t __kf_p2, kmalloc_token_t __kf_p3) {
    return (_kmalloc_array_noprof)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void * __kabi_wrap_msm_kgsl__kmalloc_noprof(size_t __kf_p0, gfp_t __kf_p1, kmalloc_token_t __kf_p2) {
    return (_kmalloc_noprof)(__kf_p0, __kf_p1, __kf_p2);
}

void * __kabi_wrap_msm_kgsl__kvmalloc_array_node_noprof(size_t __kf_p0, size_t __kf_p1, gfp_t __kf_p2, int __kf_p3, kmalloc_token_t __kf_p4) {
    return (_kvmalloc_array_node_noprof)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void * __kabi_wrap_msm_kgsl__kzalloc_noprof(size_t __kf_p0, gfp_t __kf_p1, kmalloc_token_t __kf_p2) {
    return (_kzalloc_noprof)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_msm_kgsl_atomic64_add(s64 __kf_p0, atomic64_t * __kf_p1) {
    (atomic64_add)(__kf_p0, __kf_p1);
}

s64 __kabi_wrap_msm_kgsl_atomic64_add_return(s64 __kf_p0, atomic64_t * __kf_p1) {
    return (atomic64_add_return)(__kf_p0, __kf_p1);
}

s64 __kabi_wrap_msm_kgsl_atomic64_read(const atomic64_t * __kf_p0) {
    return (atomic64_read)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_atomic64_sub(s64 __kf_p0, atomic64_t * __kf_p1) {
    (atomic64_sub)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_kgsl_atomic_dec(atomic_t * __kf_p0) {
    (atomic_dec)(__kf_p0);
}

int __kabi_wrap_msm_kgsl_atomic_dec_return(atomic_t * __kf_p0) {
    return (atomic_dec_return)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_atomic_inc(atomic_t * __kf_p0) {
    (atomic_inc)(__kf_p0);
}

int __kabi_wrap_msm_kgsl_atomic_inc_return(atomic_t * __kf_p0) {
    return (atomic_inc_return)(__kf_p0);
}

long __kabi_wrap_msm_kgsl_atomic_long_read(const atomic_long_t * __kf_p0) {
    return (atomic_long_read)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_atomic_long_sub(long __kf_p0, atomic_long_t * __kf_p1) {
    (atomic_long_sub)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_kgsl_atomic_or(int __kf_p0, atomic_t * __kf_p1) {
    (atomic_or)(__kf_p0, __kf_p1);
}

int __kabi_wrap_msm_kgsl_atomic_read(const atomic_t * __kf_p0) {
    return (atomic_read)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_atomic_set(atomic_t * __kf_p0, int __kf_p1) {
    (atomic_set)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_kgsl_atomic_sub(int __kf_p0, atomic_t * __kf_p1) {
    (atomic_sub)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_msm_kgsl_const_test_bit(unsigned long __kf_p0, const volatile unsigned long * __kf_p1) {
    return (const_test_bit)(__kf_p0, __kf_p1);
}

unsigned long __kabi_wrap_msm_kgsl_copy_from_user(void * __kf_p0, const void * __kf_p1, unsigned long __kf_p2) {
    return (copy_from_user)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_msm_kgsl_copy_struct_from_user(void * __kf_p0, size_t __kf_p1, const void * __kf_p2, size_t __kf_p3) {
    return (copy_struct_from_user)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

unsigned long __kabi_wrap_msm_kgsl_copy_to_user(void * __kf_p0, const void * __kf_p1, unsigned long __kf_p2) {
    return (copy_to_user)(__kf_p0, __kf_p1, __kf_p2);
}

void * __kabi_wrap_msm_kgsl_dev_get_drvdata(const struct device * __kf_p0) {
    return (dev_get_drvdata)(__kf_p0);
}

const char * __kabi_wrap_msm_kgsl_dev_name(const struct device * __kf_p0) {
    return (dev_name)(__kf_p0);
}

int __kabi_wrap_msm_kgsl_devm_request_irq(struct device * __kf_p0, unsigned int __kf_p1, enum irqreturn (*__kf_p2)(int, void *), unsigned long __kf_p3, const char * __kf_p4, void * __kf_p5) {
    return (devm_request_irq)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5);
}

void __kabi_wrap_msm_kgsl_dma_set_max_seg_size(struct device * __kf_p0, unsigned int __kf_p1) {
    (dma_set_max_seg_size)(__kf_p0, __kf_p1);
}

struct inode * __kabi_wrap_msm_kgsl_file_inode(const struct file * __kf_p0) {
    return (file_inode)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_generic___clear_bit(unsigned long __kf_p0, volatile unsigned long * __kf_p1) {
    (generic___clear_bit)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_msm_kgsl_generic_test_bit(unsigned long __kf_p0, const volatile unsigned long * __kf_p1) {
    return (generic_test_bit)(__kf_p0, __kf_p1);
}

struct task_struct * __kabi_wrap_msm_kgsl_get_current(void) {
    return (get_current)();
}

struct file * __kabi_wrap_msm_kgsl_get_file(struct file * __kf_p0) {
    return (get_file)(__kf_p0);
}

unsigned long __kabi_wrap_msm_kgsl_get_unmapped_area(struct file * __kf_p0, unsigned long __kf_p1, unsigned long __kf_p2, unsigned long __kf_p3, unsigned long __kf_p4) {
    return (get_unmapped_area)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void __kabi_wrap_msm_kgsl_idr_init(struct idr * __kf_p0) {
    (idr_init)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_idr_preload_end(void) {
    (idr_preload_end)();
}

unsigned int __kabi_wrap_msm_kgsl_iminor(const struct inode * __kf_p0) {
    return (iminor)(__kf_p0);
}

bool __kabi_wrap_msm_kgsl_kgsl_cachemode_is_cached(u64 __kf_p0) {
    return (kgsl_cachemode_is_cached)(__kf_p0);
}

long __kabi_wrap_msm_kgsl_kgsl_compat_ioctl(struct file * __kf_p0, unsigned int __kf_p1, unsigned long __kf_p2) {
    return (kgsl_compat_ioctl)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_msm_kgsl_kgsl_context_detached(struct kgsl_context * __kf_p0) {
    return (kgsl_context_detached)(__kf_p0);
}

struct kgsl_context * __kabi_wrap_msm_kgsl_kgsl_context_get_owner(struct kgsl_device_private * __kf_p0, uint32_t __kf_p1) {
    return (kgsl_context_get_owner)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_msm_kgsl_kgsl_context_invalid(struct kgsl_context * __kf_p0) {
    return (kgsl_context_invalid)(__kf_p0);
}

bool __kabi_wrap_msm_kgsl_kgsl_context_is_bad(struct kgsl_context * __kf_p0) {
    return (kgsl_context_is_bad)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_kgsl_context_put(struct kgsl_context * __kf_p0) {
    (kgsl_context_put)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_kgsl_exit_page_pools(void) {
    (kgsl_exit_page_pools)();
}

struct kgsl_mem_entry * __kabi_wrap_msm_kgsl_kgsl_mem_entry_get(struct kgsl_mem_entry * __kf_p0) {
    return (kgsl_mem_entry_get)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_kgsl_mem_entry_put(struct kgsl_mem_entry * __kf_p0) {
    (kgsl_mem_entry_put)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_kgsl_mem_entry_put_deferred(struct kgsl_mem_entry * __kf_p0) {
    (kgsl_mem_entry_put_deferred)(__kf_p0);
}

uint64_t __kabi_wrap_msm_kgsl_kgsl_memdesc_footprint(const struct kgsl_memdesc * __kf_p0) {
    return (kgsl_memdesc_footprint)(__kf_p0);
}

u32 __kabi_wrap_msm_kgsl_kgsl_memdesc_get_align(const struct kgsl_memdesc * __kf_p0) {
    return (kgsl_memdesc_get_align)(__kf_p0);
}

int __kabi_wrap_msm_kgsl_kgsl_memdesc_get_cachemode(const struct kgsl_memdesc * __kf_p0) {
    return (kgsl_memdesc_get_cachemode)(__kf_p0);
}

unsigned int __kabi_wrap_msm_kgsl_kgsl_memdesc_get_memtype(const struct kgsl_memdesc * __kf_p0) {
    return (kgsl_memdesc_get_memtype)(__kf_p0);
}

bool __kabi_wrap_msm_kgsl_kgsl_memdesc_is_secured(const struct kgsl_memdesc * __kf_p0) {
    return (kgsl_memdesc_is_secured)(__kf_p0);
}

int __kabi_wrap_msm_kgsl_kgsl_memdesc_set_align(struct kgsl_memdesc * __kf_p0, unsigned int __kf_p1) {
    return (kgsl_memdesc_set_align)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_msm_kgsl_kgsl_memdesc_use_cpu_map(const struct kgsl_memdesc * __kf_p0) {
    return (kgsl_memdesc_use_cpu_map)(__kf_p0);
}

unsigned int __kabi_wrap_msm_kgsl_kgsl_memdesc_usermem_type(const struct kgsl_memdesc * __kf_p0) {
    return (kgsl_memdesc_usermem_type)(__kf_p0);
}

int __kabi_wrap_msm_kgsl_kgsl_mmu_get_gpuaddr(struct kgsl_pagetable * __kf_p0, struct kgsl_memdesc * __kf_p1) {
    return (kgsl_mmu_get_gpuaddr)(__kf_p0, __kf_p1);
}

struct kgsl_pagetable * __kabi_wrap_msm_kgsl_kgsl_mmu_getpagetable(struct kgsl_mmu * __kf_p0, unsigned long __kf_p1) {
    return (kgsl_mmu_getpagetable)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_msm_kgsl_kgsl_mmu_has_feature(struct kgsl_device * __kf_p0, enum kgsl_mmu_feature __kf_p1) {
    return (kgsl_mmu_has_feature)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_msm_kgsl_kgsl_mmu_is_secured(struct kgsl_mmu * __kf_p0) {
    return (kgsl_mmu_is_secured)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_kgsl_mmu_put_gpuaddr(struct kgsl_pagetable * __kf_p0, struct kgsl_memdesc * __kf_p1) {
    (kgsl_mmu_put_gpuaddr)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_kgsl_kgsl_mmu_sysfs_init(struct kgsl_mmu * __kf_p0) {
    (kgsl_mmu_sysfs_init)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_kgsl_probe_page_pools(void) {
    (kgsl_probe_page_pools)();
}

int __kabi_wrap_msm_kgsl_kgsl_process_private_get(struct kgsl_process_private * __kf_p0) {
    return (kgsl_process_private_get)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_kgsl_sharedmem_put_gpuaddr(struct kgsl_memdesc * __kf_p0) {
    (kgsl_sharedmem_put_gpuaddr)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_kgsl_trace_gpu_mem_total(struct kgsl_device * __kf_p0, s64 __kf_p1) {
    (kgsl_trace_gpu_mem_total)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_kgsl_kref_get(struct kref * __kf_p0) {
    (kref_get)(__kf_p0);
}

int __kabi_wrap_msm_kgsl_kref_get_unless_zero(struct kref * __kf_p0) {
    return (kref_get_unless_zero)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_kref_init(struct kref * __kf_p0) {
    (kref_init)(__kf_p0);
}

int __kabi_wrap_msm_kgsl_kref_put(struct kref * __kf_p0, void (*__kf_p1)(struct kref *)) {
    return (kref_put)(__kf_p0, __kf_p1);
}

int __kabi_wrap_msm_kgsl_ktime_compare(const ktime_t __kf_p0, const ktime_t __kf_p1) {
    return (ktime_compare)(__kf_p0, __kf_p1);
}

u64 __kabi_wrap_msm_kgsl_ktime_get_ns(void) {
    return (ktime_get_ns)();
}

ktime_t __kabi_wrap_msm_kgsl_ktime_sub_ms(const ktime_t __kf_p0, const u64 __kf_p1) {
    return (ktime_sub_ms)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_kgsl_list_add(struct list_head * __kf_p0, struct list_head * __kf_p1) {
    (list_add)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_kgsl_list_add_tail(struct list_head * __kf_p0, struct list_head * __kf_p1) {
    (list_add_tail)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_kgsl_list_del(struct list_head * __kf_p0) {
    (list_del)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_list_del_init(struct list_head * __kf_p0) {
    (list_del_init)(__kf_p0);
}

int __kabi_wrap_msm_kgsl_list_empty(const struct list_head * __kf_p0) {
    return (list_empty)(__kf_p0);
}

int __kabi_wrap_msm_kgsl_list_is_head(const struct list_head * __kf_p0, const struct list_head * __kf_p1) {
    return (list_is_head)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_msm_kgsl_mem_alloc_profiling_enabled(void) {
    return (mem_alloc_profiling_enabled)();
}

void __kabi_wrap_msm_kgsl_mmap_read_lock(struct mm_struct * __kf_p0) {
    (mmap_read_lock)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_mmap_read_unlock(struct mm_struct * __kf_p0) {
    (mmap_read_unlock)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_mmdrop(struct mm_struct * __kf_p0) {
    (mmdrop)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_mmgrab(struct mm_struct * __kf_p0) {
    (mmgrab)(__kf_p0);
}

unsigned long __kabi_wrap_msm_kgsl_msecs_to_jiffies(const unsigned int __kf_p0) {
    return (msecs_to_jiffies)(__kf_p0);
}

int __kabi_wrap_msm_kgsl_of_fdt_get_ddrtype(void) {
    return (of_fdt_get_ddrtype)();
}

int __kabi_wrap_msm_kgsl_of_property_read_u32(const struct device_node * __kf_p0, const char * __kf_p1, u32 * __kf_p2) {
    return (of_property_read_u32)(__kf_p0, __kf_p1, __kf_p2);
}

pid_t __kabi_wrap_msm_kgsl_pid_nr(struct pid * __kf_p0) {
    return (pid_nr)(__kf_p0);
}

int __kabi_wrap_msm_kgsl_pm_runtime_get_sync(struct device * __kf_p0) {
    return (pm_runtime_get_sync)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_pm_runtime_put(struct device * __kf_p0) {
    (pm_runtime_put)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_put_page(struct page * __kf_p0) {
    (put_page)(__kf_p0);
}

bool __kabi_wrap_msm_kgsl_queue_work(struct workqueue_struct * __kf_p0, struct work_struct * __kf_p1) {
    return (queue_work)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_kgsl_set_dma_ops(struct device * __kf_p0, const struct dma_map_ops * __kf_p1) {
    (set_dma_ops)(__kf_p0, __kf_p1);
}

int __kabi_wrap_msm_kgsl_sg_alloc_table_from_pages(struct sg_table * __kf_p0, struct page ** __kf_p1, unsigned int __kf_p2, unsigned int __kf_p3, unsigned long __kf_p4, gfp_t __kf_p5) {
    return (sg_alloc_table_from_pages)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5);
}

struct scatterlist * __kabi_wrap_msm_kgsl_sg_next(struct scatterlist * __kf_p0) {
    return (sg_next)(__kf_p0);
}

struct page * __kabi_wrap_msm_kgsl_sg_page(struct scatterlist * __kf_p0) {
    return (sg_page)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_spin_lock(spinlock_t * __kf_p0) {
    (spin_lock)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_spin_unlock(spinlock_t * __kf_p0) {
    (spin_unlock)(__kf_p0);
}

raw_spinlock_t * __kabi_wrap_msm_kgsl_spinlock_check(spinlock_t * __kf_p0) {
    return (spinlock_check)(__kf_p0);
}

pid_t __kabi_wrap_msm_kgsl_task_pid_nr(struct task_struct * __kf_p0) {
    return (task_pid_nr)(__kf_p0);
}

bool __kabi_wrap_msm_kgsl_test_and_set_bit(long __kf_p0, volatile unsigned long * __kf_p1) {
    return (test_and_set_bit)(__kf_p0, __kf_p1);
}

int __kabi_wrap_msm_kgsl_timestamp_cmp(unsigned int __kf_p0, unsigned int __kf_p1) {
    return (timestamp_cmp)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_kgsl_usleep_range(unsigned long __kf_p0, unsigned long __kf_p1) {
    (usleep_range)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_kgsl_vm_flags_clear(struct vm_area_struct * __kf_p0, vm_flags_t __kf_p1) {
    (vm_flags_clear)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_kgsl_vm_flags_set(struct vm_area_struct * __kf_p0, vm_flags_t __kf_p1) {
    (vm_flags_set)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_kgsl_t0_trace_gpu_work_period(u32 __kf_p0, u32 __kf_p1, u64 __kf_p2, u64 __kf_p3, u64 __kf_p4) {
    (trace_gpu_work_period)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void __kabi_wrap_msm_kgsl_t0_trace_kgsl_aux_command(u32 __kf_p0, u32 __kf_p1, u32 __kf_p2, u32 __kf_p3) {
    (trace_kgsl_aux_command)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_msm_kgsl_t0_trace_kgsl_constraint(struct kgsl_device * __kf_p0, unsigned int __kf_p1, unsigned int __kf_p2, unsigned int __kf_p3) {
    (trace_kgsl_constraint)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_msm_kgsl_t0_trace_kgsl_context_create(struct kgsl_device * __kf_p0, struct kgsl_context * __kf_p1, unsigned int __kf_p2) {
    (trace_kgsl_context_create)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_msm_kgsl_t0_trace_kgsl_context_destroy(struct kgsl_device * __kf_p0, struct kgsl_context * __kf_p1) {
    (trace_kgsl_context_destroy)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_kgsl_t0_trace_kgsl_context_detach(struct kgsl_device * __kf_p0, struct kgsl_context * __kf_p1) {
    (trace_kgsl_context_detach)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_kgsl_t0_trace_kgsl_mem_alloc(struct kgsl_mem_entry * __kf_p0) {
    (trace_kgsl_mem_alloc)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_t0_trace_kgsl_mem_free(struct kgsl_mem_entry * __kf_p0) {
    (trace_kgsl_mem_free)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_t0_trace_kgsl_mem_map(struct kgsl_mem_entry * __kf_p0, int __kf_p1) {
    (trace_kgsl_mem_map)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_kgsl_t0_trace_kgsl_mem_mmap(struct kgsl_mem_entry * __kf_p0, unsigned long __kf_p1) {
    (trace_kgsl_mem_mmap)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_kgsl_t0_trace_kgsl_mem_sync_cache(struct kgsl_mem_entry * __kf_p0, uint64_t __kf_p1, uint64_t __kf_p2, unsigned int __kf_p3) {
    (trace_kgsl_mem_sync_cache)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_msm_kgsl_t0_trace_kgsl_mem_sync_full_cache(unsigned int __kf_p0, uint64_t __kf_p1) {
    (trace_kgsl_mem_sync_full_cache)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_kgsl_t0_trace_kgsl_mem_timestamp_free(struct kgsl_device * __kf_p0, struct kgsl_mem_entry * __kf_p1, unsigned int __kf_p2, unsigned int __kf_p3, unsigned int __kf_p4) {
    (trace_kgsl_mem_timestamp_free)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void __kabi_wrap_msm_kgsl_t0_trace_kgsl_mem_timestamp_queue(struct kgsl_device * __kf_p0, struct kgsl_mem_entry * __kf_p1, unsigned int __kf_p2, unsigned int __kf_p3, unsigned int __kf_p4) {
    (trace_kgsl_mem_timestamp_queue)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void __kabi_wrap_msm_kgsl_t0_trace_kgsl_readtimestamp(struct kgsl_device * __kf_p0, unsigned int __kf_p1, unsigned int __kf_p2, unsigned int __kf_p3) {
    (trace_kgsl_readtimestamp)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_msm_kgsl_t0_trace_kgsl_waittimestamp_entry(struct kgsl_device * __kf_p0, unsigned int __kf_p1, unsigned int __kf_p2, unsigned int __kf_p3, unsigned int __kf_p4) {
    (trace_kgsl_waittimestamp_entry)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void __kabi_wrap_msm_kgsl_t0_trace_kgsl_waittimestamp_exit(struct kgsl_device * __kf_p0, unsigned int __kf_p1, int __kf_p2) {
    (trace_kgsl_waittimestamp_exit)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_asm_msm_kgsl_kgsl_1(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"kgsl.c\"; .popsection; .long 14472b - .; .short 845; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_kgsl_2(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"kgsl.c\"; .popsection; .long 14472b - .; .short 3109; .short (1 << 0)|((1 << 3) | ((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_kgsl_3(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"kgsl.c\"; .popsection; .long 14472b - .; .short 4927; .short (1 << 0)|((1 << 3) | ((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_kgsl_4(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"kgsl.c\"; .popsection; .long 14472b - .; .short 5133; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_kgsl_5(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"kgsl.c\"; .popsection; .long 14472b - .; .short 5194; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

/* TU kgsl | 129 static-inline wrappers | 5 asm helpers | tracepoints=true */
