/* Auto-generated per-TU Layer-2 Kernel ABI C glue: rmnet_shs::rmnet_shs_main */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/net/sock.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/ip.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/oom.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/net/ip.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet-ext/shs/rmnet_shs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet-ext/shs/rmnet_shs_config.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet-ext/shs/rmnet_shs_modules.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_trace.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet-ext/shs/rmnet_shs_wq_genl.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet-ext/shs/rmnet_shs_ll.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/icmp.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/inet.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/out/target/product/onyx/obj/KERNEL_OBJ/include/generated/uapi/linux/version.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/net/gso.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/net/netdev_rx_queue.h"

bool __kabi_wrap_rmnet_shs_IS_ERR_OR_NULL(const void * __kf_p0) {
    return (IS_ERR_OR_NULL)(__kf_p0);
}

void __kabi_wrap_rmnet_shs___init_work(struct work_struct * __kf_p0, int __kf_p1) {
    (__init_work)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_rmnet_shs_alloc_cpumask_var(cpumask_var_t * __kf_p0, gfp_t __kf_p1) {
    return (alloc_cpumask_var)(__kf_p0, __kf_p1);
}

void __kabi_wrap_rmnet_shs_atomic_long_dec(atomic_long_t * __kf_p0) {
    (atomic_long_dec)(__kf_p0);
}

bool __kabi_wrap_rmnet_shs_cpu_active(unsigned int __kf_p0) {
    return (cpu_active)(__kf_p0);
}

void __kabi_wrap_rmnet_shs_cpumask_set_cpu(unsigned int __kf_p0, struct cpumask * __kf_p1) {
    (cpumask_set_cpu)(__kf_p0, __kf_p1);
}

unsigned int __kabi_wrap_rmnet_shs_cpumask_weight(const struct cpumask * __kf_p0) {
    return (cpumask_weight)(__kf_p0);
}

void __kabi_wrap_rmnet_shs_dev_core_stats_rx_dropped_inc(struct net_device * __kf_p0) {
    (dev_core_stats_rx_dropped_inc)(__kf_p0);
}

unsigned long __kabi_wrap_rmnet_shs_find_next_bit(const unsigned long * __kf_p0, unsigned long __kf_p1, unsigned long __kf_p2) {
    return (find_next_bit)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_rmnet_shs_free_cpumask_var(struct cpumask *__kf_p0) {
    (free_cpumask_var)(__kf_p0);
}

void __kabi_wrap_rmnet_shs_hrtimer_start(struct hrtimer * __kf_p0, ktime_t __kf_p1, const enum hrtimer_mode __kf_p2) {
    (hrtimer_start)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_rmnet_shs_kasan_check_write(const volatile void * __kf_p0, unsigned int __kf_p1) {
    return (kasan_check_write)(__kf_p0, __kf_p1);
}

void __kabi_wrap_rmnet_shs_kfree_skb(struct sk_buff * __kf_p0) {
    (kfree_skb)(__kf_p0);
}

void __kabi_wrap_rmnet_shs_ktime_get_boottime_ts64(struct timespec64 * __kf_p0) {
    (ktime_get_boottime_ts64)(__kf_p0);
}

s64 __kabi_wrap_rmnet_shs_ktime_ms_delta(const ktime_t __kf_p0, const ktime_t __kf_p1) {
    return (ktime_ms_delta)(__kf_p0, __kf_p1);
}

ktime_t __kabi_wrap_rmnet_shs_ktime_set(const s64 __kf_p0, const unsigned long __kf_p1) {
    return (ktime_set)(__kf_p0, __kf_p1);
}

int __kabi_wrap_rmnet_shs_list_empty(const struct list_head * __kf_p0) {
    return (list_empty)(__kf_p0);
}

void __kabi_wrap_rmnet_shs_local_bh_disable(void) {
    (local_bh_disable)();
}

void __kabi_wrap_rmnet_shs_local_bh_enable(void) {
    (local_bh_enable)();
}

ktime_t __kabi_wrap_rmnet_shs_ns_to_ktime(u64 __kf_p0) {
    return (ns_to_ktime)(__kf_p0);
}

void __kabi_wrap_rmnet_shs_rcu_read_lock(void) {
    (rcu_read_lock)();
}

int __kabi_wrap_rmnet_shs_rcu_read_lock_held(void) {
    return (rcu_read_lock_held)();
}

void __kabi_wrap_rmnet_shs_rcu_read_unlock(void) {
    (rcu_read_unlock)();
}

void __kabi_wrap_rmnet_shs_rps_input_queue_head_incr(struct softnet_data * __kf_p0) {
    (rps_input_queue_head_incr)(__kf_p0);
}

bool __kabi_wrap_rmnet_shs_schedule_work(struct work_struct * __kf_p0) {
    return (schedule_work)(__kf_p0);
}

__u32 __kabi_wrap_rmnet_shs_skb_queue_len(const struct sk_buff_head * __kf_p0) {
    return (skb_queue_len)(__kf_p0);
}

int __kabi_wrap_rmnet_shs_spin_is_locked(spinlock_t * __kf_p0) {
    return (spin_is_locked)(__kf_p0);
}

void __kabi_wrap_rmnet_shs_t2_trace_print_icmp_rx(struct sk_buff * __kf_p0, u16 __kf_p1, u8 __kf_p2, __be16 __kf_p3, const char * __kf_p4, const char * __kf_p5) {
    (trace_print_icmp_rx)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5);
}

bool __kabi_wrap_rmnet_shs_t2_trace_print_icmp_rx_enabled(void) {
    return (trace_print_icmp_rx_enabled)();
}

void __kabi_wrap_rmnet_shs_t2_trace_rmnet_shs_err(u8 __kf_p0, u8 __kf_p1, u32 __kf_p2, u32 __kf_p3, u64 __kf_p4, u64 __kf_p5, void * __kf_p6, void * __kf_p7) {
    (trace_rmnet_shs_err)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5, __kf_p6, __kf_p7);
}

void __kabi_wrap_rmnet_shs_t2_trace_rmnet_shs_high(u8 __kf_p0, u8 __kf_p1, u32 __kf_p2, u32 __kf_p3, u64 __kf_p4, u64 __kf_p5, void * __kf_p6, void * __kf_p7) {
    (trace_rmnet_shs_high)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5, __kf_p6, __kf_p7);
}

void __kabi_wrap_rmnet_shs_t2_trace_rmnet_shs_low(u8 __kf_p0, u8 __kf_p1, u32 __kf_p2, u32 __kf_p3, u64 __kf_p4, u64 __kf_p5, void * __kf_p6, void * __kf_p7) {
    (trace_rmnet_shs_low)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5, __kf_p6, __kf_p7);
}

void __kabi_asm_rmnet_shs_rmnet_shs_main_1(void * *__kf_out0, unsigned long long __kf_in0) {
    __asm__ volatile("stlr %x1, %0" : "=Q"(*__kf_out0) : "rZ"(__kf_in0) : "memory");
}

/* TU rmnet_shs_main | 32 static-inline wrappers | 1 asm helpers | tracepoints=false */
