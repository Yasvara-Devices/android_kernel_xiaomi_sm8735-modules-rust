/* Auto-generated per-TU Layer-2 Kernel ABI C glue: frpc_adsprpc::fastrpc */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/completion.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/device.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/dma-buf.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/dma-resv.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/miscdevice.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of_address.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/sort.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of_platform.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/iommu.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/msm_dma_iommu_mapping.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/genalloc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/delay.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/pm_qos.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/dsp-kernel/include/uapi/misc/fastrpc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/dsp-kernel/include/linux/fastrpc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of_reserved_mem.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/mem-buf.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/soc/qcom/pdr.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/soc/qcom/secure_buffer.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/dsp-kernel/dsp/fastrpc_shared.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/platform_device.h"
#define CREATE_TRACE_POINTS
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/dsp-kernel/dsp/fastrpc_trace.h"

void __kabi_wrap_frpc_adsprpc_INIT_LIST_HEAD(struct list_head * __kf_p0) {
    (INIT_LIST_HEAD)(__kf_p0);
}

bool __kabi_wrap_frpc_adsprpc_IS_ERR_OR_NULL(const void * __kf_p0) {
    return (IS_ERR_OR_NULL)(__kf_p0);
}

void __kabi_wrap_frpc_adsprpc___init_work(struct work_struct * __kf_p0, int __kf_p1) {
    (__init_work)(__kf_p0, __kf_p1);
}

gid_t __kabi_wrap_frpc_adsprpc___kgid_val(kgid_t __kf_p0) {
    return (__kgid_val)(__kf_p0);
}

void __kabi_wrap_frpc_adsprpc___mutex_init(struct mutex * __kf_p0, const char * __kf_p1, struct lock_class_key * __kf_p2) {
    (__mutex_init)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_frpc_adsprpc___preempt_count_add(int __kf_p0) {
    (__preempt_count_add)(__kf_p0);
}

bool __kabi_wrap_frpc_adsprpc___preempt_count_dec_and_test(void) {
    return (__preempt_count_dec_and_test)();
}

void * __kabi_wrap_frpc_adsprpc__kmalloc_array_noprof(size_t __kf_p0, size_t __kf_p1, gfp_t __kf_p2, kmalloc_token_t __kf_p3) {
    return (_kmalloc_array_noprof)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void * __kabi_wrap_frpc_adsprpc__kzalloc_noprof(size_t __kf_p0, gfp_t __kf_p1, kmalloc_token_t __kf_p2) {
    return (_kzalloc_noprof)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_frpc_adsprpc_atomic_add(int __kf_p0, atomic_t * __kf_p1) {
    (atomic_add)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_frpc_adsprpc_atomic_add_unless(atomic_t * __kf_p0, int __kf_p1, int __kf_p2) {
    return (atomic_add_unless)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_frpc_adsprpc_atomic_cmpxchg(atomic_t * __kf_p0, int __kf_p1, int __kf_p2) {
    return (atomic_cmpxchg)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_frpc_adsprpc_atomic_cmpxchg_release(atomic_t * __kf_p0, int __kf_p1, int __kf_p2) {
    return (atomic_cmpxchg_release)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_frpc_adsprpc_atomic_read(const atomic_t * __kf_p0) {
    return (atomic_read)(__kf_p0);
}

void __kabi_wrap_frpc_adsprpc_atomic_set(atomic_t * __kf_p0, int __kf_p1) {
    (atomic_set)(__kf_p0, __kf_p1);
}

void __kabi_wrap_frpc_adsprpc_atomic_sub(int __kf_p0, atomic_t * __kf_p1) {
    (atomic_sub)(__kf_p0, __kf_p1);
}

unsigned long __kabi_wrap_frpc_adsprpc_copy_from_user(void * __kf_p0, const void * __kf_p1, unsigned long __kf_p2) {
    return (copy_from_user)(__kf_p0, __kf_p1, __kf_p2);
}

unsigned long __kabi_wrap_frpc_adsprpc_copy_to_user(void * __kf_p0, const void * __kf_p1, unsigned long __kf_p2) {
    return (copy_to_user)(__kf_p0, __kf_p1, __kf_p2);
}

unsigned int __kabi_wrap_frpc_adsprpc_cpumask_first(const struct cpumask * __kf_p0) {
    return (cpumask_first)(__kf_p0);
}

void * __kabi_wrap_frpc_adsprpc_dev_get_drvdata(const struct device * __kf_p0) {
    return (dev_get_drvdata)(__kf_p0);
}

const char * __kabi_wrap_frpc_adsprpc_dev_name(const struct device * __kf_p0) {
    return (dev_name)(__kf_p0);
}

int __kabi_wrap_frpc_adsprpc_dev_pm_qos_request_active(struct dev_pm_qos_request * __kf_p0) {
    return (dev_pm_qos_request_active)(__kf_p0);
}

void __kabi_wrap_frpc_adsprpc_dev_set_drvdata(struct device * __kf_p0, void * __kf_p1) {
    (dev_set_drvdata)(__kf_p0, __kf_p1);
}

void * __kabi_wrap_frpc_adsprpc_devm_kzalloc(struct device * __kf_p0, size_t __kf_p1, gfp_t __kf_p2) {
    return (devm_kzalloc)(__kf_p0, __kf_p1, __kf_p2);
}

void * __kabi_wrap_frpc_adsprpc_dma_alloc_coherent(struct device * __kf_p0, size_t __kf_p1, dma_addr_t * __kf_p2, gfp_t __kf_p3) {
    return (dma_alloc_coherent)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_frpc_adsprpc_dma_free_coherent(struct device * __kf_p0, size_t __kf_p1, void * __kf_p2, dma_addr_t __kf_p3) {
    (dma_free_coherent)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_frpc_adsprpc_dma_unmap_sgtable(struct device * __kf_p0, struct sg_table * __kf_p1, enum dma_data_direction __kf_p2, unsigned long __kf_p3) {
    (dma_unmap_sgtable)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

unsigned long __kabi_wrap_frpc_adsprpc_find_next_bit(const unsigned long * __kf_p0, unsigned long __kf_p1, unsigned long __kf_p2) {
    return (find_next_bit)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_frpc_adsprpc_gen_pool_add_virt(struct gen_pool * __kf_p0, unsigned long __kf_p1, phys_addr_t __kf_p2, size_t __kf_p3, int __kf_p4) {
    return (gen_pool_add_virt)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

struct task_struct * __kabi_wrap_frpc_adsprpc_get_current(void) {
    return (get_current)();
}

void __kabi_wrap_frpc_adsprpc_get_dma_buf(struct dma_buf * __kf_p0) {
    (get_dma_buf)(__kf_p0);
}

void __kabi_wrap_frpc_adsprpc_iosys_map_set_vaddr(struct iosys_map * __kf_p0, void * __kf_p1) {
    (iosys_map_set_vaddr)(__kf_p0, __kf_p1);
}

void __kabi_wrap_frpc_adsprpc_kref_get(struct kref * __kf_p0) {
    (kref_get)(__kf_p0);
}

int __kabi_wrap_frpc_adsprpc_kref_get_unless_zero(struct kref * __kf_p0) {
    return (kref_get_unless_zero)(__kf_p0);
}

void __kabi_wrap_frpc_adsprpc_kref_init(struct kref * __kf_p0) {
    (kref_init)(__kf_p0);
}

int __kabi_wrap_frpc_adsprpc_kref_put(struct kref * __kf_p0, void (*__kf_p1)(struct kref *)) {
    return (kref_put)(__kf_p0, __kf_p1);
}

void __kabi_wrap_frpc_adsprpc_ktime_get_boottime_ts64(struct timespec64 * __kf_p0) {
    (ktime_get_boottime_ts64)(__kf_p0);
}

void __kabi_wrap_frpc_adsprpc_list_add(struct list_head * __kf_p0, struct list_head * __kf_p1) {
    (list_add)(__kf_p0, __kf_p1);
}

void __kabi_wrap_frpc_adsprpc_list_add_tail(struct list_head * __kf_p0, struct list_head * __kf_p1) {
    (list_add_tail)(__kf_p0, __kf_p1);
}

void __kabi_wrap_frpc_adsprpc_list_del(struct list_head * __kf_p0) {
    (list_del)(__kf_p0);
}

void __kabi_wrap_frpc_adsprpc_list_del_init(struct list_head * __kf_p0) {
    (list_del_init)(__kf_p0);
}

int __kabi_wrap_frpc_adsprpc_list_is_head(const struct list_head * __kf_p0, const struct list_head * __kf_p1) {
    return (list_is_head)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_frpc_adsprpc_mem_alloc_profiling_enabled(void) {
    return (mem_alloc_profiling_enabled)();
}

void __kabi_wrap_frpc_adsprpc_mmap_read_lock(struct mm_struct * __kf_p0) {
    (mmap_read_lock)(__kf_p0);
}

void __kabi_wrap_frpc_adsprpc_mmap_read_unlock(struct mm_struct * __kf_p0) {
    (mmap_read_unlock)(__kf_p0);
}

void __kabi_wrap_frpc_adsprpc_mutex_destroy(struct mutex * __kf_p0) {
    (mutex_destroy)(__kf_p0);
}

int __kabi_wrap_frpc_adsprpc_of_property_read_u32(const struct device_node * __kf_p0, const char * __kf_p1, u32 * __kf_p2) {
    return (of_property_read_u32)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_frpc_adsprpc_of_property_read_u32_array(const struct device_node * __kf_p0, const char * __kf_p1, u32 * __kf_p2, size_t __kf_p3) {
    return (of_property_read_u32_array)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_frpc_adsprpc_reinit_completion(struct completion * __kf_p0) {
    (reinit_completion)(__kf_p0);
}

bool __kabi_wrap_frpc_adsprpc_schedule_work(struct work_struct * __kf_p0) {
    return (schedule_work)(__kf_p0);
}

struct scatterlist * __kabi_wrap_frpc_adsprpc_sg_next(struct scatterlist * __kf_p0) {
    return (sg_next)(__kf_p0);
}

dma_addr_t __kabi_wrap_frpc_adsprpc_sg_phys(struct scatterlist * __kf_p0) {
    return (sg_phys)(__kf_p0);
}

void __kabi_wrap_frpc_adsprpc_spin_lock(spinlock_t * __kf_p0) {
    (spin_lock)(__kf_p0);
}

void __kabi_wrap_frpc_adsprpc_spin_unlock(spinlock_t * __kf_p0) {
    (spin_unlock)(__kf_p0);
}

void __kabi_wrap_frpc_adsprpc_spin_unlock_irqrestore(spinlock_t * __kf_p0, unsigned long __kf_p1) {
    (spin_unlock_irqrestore)(__kf_p0, __kf_p1);
}

raw_spinlock_t * __kabi_wrap_frpc_adsprpc_spinlock_check(spinlock_t * __kf_p0) {
    return (spinlock_check)(__kf_p0);
}

struct timespec64 __kabi_wrap_frpc_adsprpc_timespec64_sub(struct timespec64 __kf_p0, struct timespec64 __kf_p1) {
    return (timespec64_sub)(__kf_p0, __kf_p1);
}

s64 __kabi_wrap_frpc_adsprpc_timespec64_to_ns(const struct timespec64 * __kf_p0) {
    return (timespec64_to_ns)(__kf_p0);
}

void __kabi_wrap_frpc_adsprpc_udelay(unsigned long __kf_p0) {
    (udelay)(__kf_p0);
}

unsigned long __kabi_wrap_frpc_adsprpc_usecs_to_jiffies(const unsigned int __kf_p0) {
    return (usecs_to_jiffies)(__kf_p0);
}

void __kabi_wrap_frpc_adsprpc_t0_init_completion(struct completion * __kf_p0) {
    (init_completion)(__kf_p0);
}

void __kabi_wrap_frpc_adsprpc_t0_trace_fastrpc_context_alloc(uint64_t __kf_p0, uint64_t __kf_p1, uint32_t __kf_p2, uint32_t __kf_p3) {
    (trace_fastrpc_context_alloc)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_frpc_adsprpc_t0_trace_fastrpc_context_complete(int __kf_p0, uint64_t __kf_p1, int __kf_p2, uint64_t __kf_p3, uint32_t __kf_p4, uint32_t __kf_p5) {
    (trace_fastrpc_context_complete)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5);
}

void __kabi_wrap_frpc_adsprpc_t0_trace_fastrpc_context_free(uint64_t __kf_p0, uint64_t __kf_p1, uint32_t __kf_p2, uint32_t __kf_p3) {
    (trace_fastrpc_context_free)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_frpc_adsprpc_t0_trace_fastrpc_context_interrupt(int __kf_p0, uint64_t __kf_p1, uint64_t __kf_p2, uint32_t __kf_p3, uint32_t __kf_p4) {
    (trace_fastrpc_context_interrupt)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void __kabi_wrap_frpc_adsprpc_t0_trace_fastrpc_context_restore(int __kf_p0, uint64_t __kf_p1, uint64_t __kf_p2, uint32_t __kf_p3, uint32_t __kf_p4) {
    (trace_fastrpc_context_restore)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void __kabi_wrap_frpc_adsprpc_t0_trace_fastrpc_dma_alloc(int __kf_p0, uint64_t __kf_p1, size_t __kf_p2, unsigned long __kf_p3, int __kf_p4) {
    (trace_fastrpc_dma_alloc)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void __kabi_wrap_frpc_adsprpc_t0_trace_fastrpc_dma_free(int __kf_p0, uint64_t __kf_p1, size_t __kf_p2) {
    (trace_fastrpc_dma_free)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_frpc_adsprpc_t0_trace_fastrpc_dma_map(int __kf_p0, int __kf_p1, uint64_t __kf_p2, size_t __kf_p3, size_t __kf_p4, unsigned int __kf_p5, int __kf_p6) {
    (trace_fastrpc_dma_map)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5, __kf_p6);
}

void __kabi_wrap_frpc_adsprpc_t0_trace_fastrpc_dma_unmap(int __kf_p0, uint64_t __kf_p1, size_t __kf_p2, int __kf_p3) {
    (trace_fastrpc_dma_unmap)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_frpc_adsprpc_t0_trace_fastrpc_dspsignal(const char * __kf_p0, uint32_t __kf_p1, int __kf_p2, uint32_t __kf_p3) {
    (trace_fastrpc_dspsignal)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_frpc_adsprpc_t0_trace_fastrpc_msg(const char * __kf_p0) {
    (trace_fastrpc_msg)(__kf_p0);
}

void __kabi_wrap_frpc_adsprpc_t0_trace_fastrpc_perf_counters(uint32_t __kf_p0, uint32_t __kf_p1, uint64_t __kf_p2, uint64_t __kf_p3, uint64_t __kf_p4, uint64_t __kf_p5, uint64_t __kf_p6, uint64_t __kf_p7, uint64_t __kf_p8, uint64_t __kf_p9, uint64_t __kf_p10, uint64_t __kf_p11) {
    (trace_fastrpc_perf_counters)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5, __kf_p6, __kf_p7, __kf_p8, __kf_p9, __kf_p10, __kf_p11);
}

void __kabi_wrap_frpc_adsprpc_t0_trace_fastrpc_transport_response(int __kf_p0, uint64_t __kf_p1, int __kf_p2, uint32_t __kf_p3, uint32_t __kf_p4) {
    (trace_fastrpc_transport_response)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void __kabi_wrap_frpc_adsprpc_t0_trace_fastrpc_transport_send(int __kf_p0, uint64_t __kf_p1, uint64_t __kf_p2, uint32_t __kf_p3, uint32_t __kf_p4, uint64_t __kf_p5, uint64_t __kf_p6) {
    (trace_fastrpc_transport_send)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5, __kf_p6);
}

void __kabi_asm_frpc_adsprpc_fastrpc_1(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"dsp/fastrpc.c\"; .popsection; .long 14472b - .; .short 3570; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

/* TU fastrpc | 75 static-inline wrappers | 1 asm helpers | tracepoints=true */
