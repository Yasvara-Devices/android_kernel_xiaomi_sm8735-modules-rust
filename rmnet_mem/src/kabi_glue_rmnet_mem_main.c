/* Auto-generated per-TU Layer-2 Kernel ABI C glue: rmnet_mem::rmnet_mem_main */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/kernel.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/netdevice.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet-ext/mem/rmnet_mem_nl.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet-ext/mem/rmnet_mem.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet-ext/mem/rmnet_mem_priv.h"

void __kabi_wrap_rmnet_mem_INIT_LIST_HEAD(struct list_head * __kf_p0) {
    (INIT_LIST_HEAD)(__kf_p0);
}

struct page * __kabi_wrap_rmnet_mem___dev_alloc_pages_noprof(gfp_t __kf_p0, unsigned int __kf_p1) {
    return (__dev_alloc_pages_noprof)(__kf_p0, __kf_p1);
}

void __kabi_wrap_rmnet_mem___init_work(struct work_struct * __kf_p0, int __kf_p1) {
    (__init_work)(__kf_p0, __kf_p1);
}

void * __kabi_wrap_rmnet_mem__kzalloc_noprof(size_t __kf_p0, gfp_t __kf_p1, kmalloc_token_t __kf_p2) {
    return (_kzalloc_noprof)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_rmnet_mem_hrtimer_start(struct hrtimer * __kf_p0, ktime_t __kf_p1, const enum hrtimer_mode __kf_p2) {
    (hrtimer_start)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_rmnet_mem_list_add_rcu(struct list_head * __kf_p0, struct list_head * __kf_p1) {
    (list_add_rcu)(__kf_p0, __kf_p1);
}

void __kabi_wrap_rmnet_mem_list_del(struct list_head * __kf_p0) {
    (list_del)(__kf_p0);
}

int __kabi_wrap_rmnet_mem_list_is_head(const struct list_head * __kf_p0, const struct list_head * __kf_p1) {
    return (list_is_head)(__kf_p0, __kf_p1);
}

void __kabi_wrap_rmnet_mem_list_rotate_left(struct list_head * __kf_p0) {
    (list_rotate_left)(__kf_p0);
}

void __kabi_wrap_rmnet_mem_local_bh_disable(void) {
    (local_bh_disable)();
}

void __kabi_wrap_rmnet_mem_local_bh_enable(void) {
    (local_bh_enable)();
}

bool __kabi_wrap_rmnet_mem_mem_alloc_profiling_enabled(void) {
    return (mem_alloc_profiling_enabled)();
}

unsigned long __kabi_wrap_rmnet_mem_msecs_to_jiffies(const unsigned int __kf_p0) {
    return (msecs_to_jiffies)(__kf_p0);
}

ktime_t __kabi_wrap_rmnet_mem_ns_to_ktime(u64 __kf_p0) {
    return (ns_to_ktime)(__kf_p0);
}

int __kabi_wrap_rmnet_mem_page_ref_count(const struct page * __kf_p0) {
    return (page_ref_count)(__kf_p0);
}

void __kabi_wrap_rmnet_mem_page_ref_inc(struct page * __kf_p0) {
    (page_ref_inc)(__kf_p0);
}

void __kabi_wrap_rmnet_mem_put_page(struct page * __kf_p0) {
    (put_page)(__kf_p0);
}

bool __kabi_wrap_rmnet_mem_queue_delayed_work(struct workqueue_struct * __kf_p0, struct delayed_work * __kf_p1, unsigned long __kf_p2) {
    return (queue_delayed_work)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_rmnet_mem_spin_unlock_irqrestore(spinlock_t * __kf_p0, unsigned long __kf_p1) {
    (spin_unlock_irqrestore)(__kf_p0, __kf_p1);
}

raw_spinlock_t * __kabi_wrap_rmnet_mem_spinlock_check(spinlock_t * __kf_p0) {
    return (spinlock_check)(__kf_p0);
}

void __kabi_asm_rmnet_mem_rmnet_mem_main_1(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"rmnet_mem_main.c\"; .popsection; .long 14472b - .; .short 201; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

/* TU rmnet_mem_main | 20 static-inline wrappers | 1 asm helpers | tracepoints=false */
