/* Auto-generated per-TU Layer-2 Kernel ABI C glue: rmnet_ctl::rmnet_ctl_client */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/debugfs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/ipc_logging.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/out/target/product/onyx/obj/KERNEL_OBJ/include/generated/uapi/linux/version.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_ctl.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_ctl_client.h"

bool __kabi_wrap_rmnet_ctl_IS_ERR_OR_NULL(const void * __kf_p0) {
    return (IS_ERR_OR_NULL)(__kf_p0);
}

__u16 __kabi_wrap_rmnet_ctl___fswab16(__u16 __kf_p0) {
    return (__fswab16)(__kf_p0);
}

void * __kabi_wrap_rmnet_ctl__kzalloc_noprof(size_t __kf_p0, gfp_t __kf_p1, kmalloc_token_t __kf_p2) {
    return (_kzalloc_noprof)(__kf_p0, __kf_p1, __kf_p2);
}

struct sk_buff * __kabi_wrap_rmnet_ctl_alloc_skb(unsigned int __kf_p0, gfp_t __kf_p1) {
    return (alloc_skb)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_rmnet_ctl_kasan_check_write(const volatile void * __kf_p0, unsigned int __kf_p1) {
    return (kasan_check_write)(__kf_p0, __kf_p1);
}

void __kabi_wrap_rmnet_ctl_kfree_skb(struct sk_buff * __kf_p0) {
    (kfree_skb)(__kf_p0);
}

bool __kabi_wrap_rmnet_ctl_mem_alloc_profiling_enabled(void) {
    return (mem_alloc_profiling_enabled)();
}

void __kabi_wrap_rmnet_ctl_rcu_read_lock(void) {
    (rcu_read_lock)();
}

int __kabi_wrap_rmnet_ctl_rcu_read_lock_held(void) {
    return (rcu_read_lock_held)();
}

void __kabi_wrap_rmnet_ctl_rcu_read_unlock(void) {
    (rcu_read_unlock)();
}

void * __kabi_wrap_rmnet_ctl_skb_put_data(struct sk_buff * __kf_p0, const void * __kf_p1, unsigned int __kf_p2) {
    return (skb_put_data)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_rmnet_ctl_spin_lock(spinlock_t * __kf_p0) {
    (spin_lock)(__kf_p0);
}

void __kabi_wrap_rmnet_ctl_spin_unlock(spinlock_t * __kf_p0) {
    (spin_unlock)(__kf_p0);
}

void __kabi_asm_rmnet_ctl_rmnet_ctl_client_1(void * *__kf_out0, unsigned long long __kf_in0) {
    __asm__ volatile("stlr %x1, %0" : "=Q"(*__kf_out0) : "rZ"(__kf_in0) : "memory");
}

void __kabi_asm_rmnet_ctl_rmnet_ctl_client_2(void * *__kf_out0, unsigned long long __kf_in0) {
    __asm__ volatile("stlr %x1, %0" : "=Q"(*__kf_out0) : "rZ"(__kf_in0) : "memory");
}

/* TU rmnet_ctl_client | 13 static-inline wrappers | 2 asm helpers | tracepoints=false */
