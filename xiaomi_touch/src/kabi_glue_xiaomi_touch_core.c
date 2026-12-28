/* Auto-generated per-TU Layer-2 Kernel ABI C glue: xiaomi_touch::xiaomi_touch_core */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/platform_device.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/mm.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/power_supply.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/net/sock.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/touch-drivers/xiaomi/xiaomi_touch.h"

void __kabi_wrap_xiaomi_touch_INIT_LIST_HEAD(struct list_head * __kf_p0) {
    (INIT_LIST_HEAD)(__kf_p0);
}

void __kabi_wrap_xiaomi_touch___init_work(struct work_struct * __kf_p0, int __kf_p1) {
    (__init_work)(__kf_p0, __kf_p1);
}

void __kabi_wrap_xiaomi_touch___mutex_init(struct mutex * __kf_p0, const char * __kf_p1, struct lock_class_key * __kf_p2) {
    (__mutex_init)(__kf_p0, __kf_p1, __kf_p2);
}

void * __kabi_wrap_xiaomi_touch__kzalloc_noprof(size_t __kf_p0, gfp_t __kf_p1, kmalloc_token_t __kf_p2) {
    return (_kzalloc_noprof)(__kf_p0, __kf_p1, __kf_p2);
}

struct sk_buff * __kabi_wrap_xiaomi_touch_alloc_skb(unsigned int __kf_p0, gfp_t __kf_p1) {
    return (alloc_skb)(__kf_p0, __kf_p1);
}

void __kabi_wrap_xiaomi_touch_atomic_inc(atomic_t * __kf_p0) {
    (atomic_inc)(__kf_p0);
}

int __kabi_wrap_xiaomi_touch_atomic_read(const atomic_t * __kf_p0) {
    return (atomic_read)(__kf_p0);
}

void __kabi_wrap_xiaomi_touch_atomic_set(atomic_t * __kf_p0, int __kf_p1) {
    (atomic_set)(__kf_p0, __kf_p1);
}

void __kabi_wrap_xiaomi_touch_kfree_skb(struct sk_buff * __kf_p0) {
    (kfree_skb)(__kf_p0);
}

bool __kabi_wrap_xiaomi_touch_mem_alloc_profiling_enabled(void) {
    return (mem_alloc_profiling_enabled)();
}

unsigned long __kabi_wrap_xiaomi_touch_msecs_to_jiffies(const unsigned int __kf_p0) {
    return (msecs_to_jiffies)(__kf_p0);
}

struct sock * __kabi_wrap_xiaomi_touch_netlink_kernel_create(struct net * __kf_p0, int __kf_p1, struct netlink_kernel_cfg * __kf_p2) {
    return (netlink_kernel_create)(__kf_p0, __kf_p1, __kf_p2);
}

struct nlmsghdr * __kabi_wrap_xiaomi_touch_nlmsg_hdr(const struct sk_buff * __kf_p0) {
    return (nlmsg_hdr)(__kf_p0);
}

struct nlmsghdr * __kabi_wrap_xiaomi_touch_nlmsg_put(struct sk_buff * __kf_p0, u32 __kf_p1, u32 __kf_p2, int __kf_p3, int __kf_p4, int __kf_p5) {
    return (nlmsg_put)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5);
}

void __kabi_wrap_xiaomi_touch_of_node_put(struct device_node * __kf_p0) {
    (of_node_put)(__kf_p0);
}

struct device_node * __kabi_wrap_xiaomi_touch_of_parse_phandle(const struct device_node * __kf_p0, const char * __kf_p1, int __kf_p2) {
    return (of_parse_phandle)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_xiaomi_touch_queue_work(struct workqueue_struct * __kf_p0, struct work_struct * __kf_p1) {
    return (queue_work)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_xiaomi_touch_schedule_delayed_work(struct delayed_work * __kf_p0, unsigned long __kf_p1) {
    return (schedule_delayed_work)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_xiaomi_touch_schedule_work(struct work_struct * __kf_p0) {
    return (schedule_work)(__kf_p0);
}

struct sk_buff * __kabi_wrap_xiaomi_touch_skb_get(struct sk_buff * __kf_p0) {
    return (skb_get)(__kf_p0);
}

void __kabi_wrap_xiaomi_touch_spin_lock(spinlock_t * __kf_p0) {
    (spin_lock)(__kf_p0);
}

void __kabi_wrap_xiaomi_touch_spin_unlock(spinlock_t * __kf_p0) {
    (spin_unlock)(__kf_p0);
}

raw_spinlock_t * __kabi_wrap_xiaomi_touch_spinlock_check(spinlock_t * __kf_p0) {
    return (spinlock_check)(__kf_p0);
}

phys_addr_t __kabi_wrap_xiaomi_touch_virt_to_phys(const volatile void * __kf_p0) {
    return (virt_to_phys)(__kf_p0);
}

/* TU xiaomi_touch_core | 24 static-inline wrappers | 0 asm helpers | tracepoints=false */
