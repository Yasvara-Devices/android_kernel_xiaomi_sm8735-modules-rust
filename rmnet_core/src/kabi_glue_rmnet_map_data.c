/* Auto-generated per-TU Layer-2 Kernel ABI C glue: rmnet_core::rmnet_map_data */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/netdevice.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/ip.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/ipv6.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/net/ip6_checksum.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_config.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_map.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_private.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_handlers.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_ll.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet-ext/mem/rmnet_mem.h"

void __kabi_wrap_rmnet_core___init_work(struct work_struct * __kf_p0, int __kf_p1) {
    (__init_work)(__kf_p0, __kf_p1);
}

__sum16 __kabi_wrap_rmnet_core_csum16_sub(__sum16 __kf_p0, __be16 __kf_p1) {
    return (csum16_sub)(__kf_p0, __kf_p1);
}

void __kabi_wrap_rmnet_core_dev_consume_skb_any(struct sk_buff * __kf_p0) {
    (dev_consume_skb_any)(__kf_p0);
}

int __kabi_wrap_rmnet_core_get_order(unsigned long __kf_p0) {
    return (get_order)(__kf_p0);
}

void __kabi_wrap_rmnet_core_hrtimer_start(struct hrtimer * __kf_p0, ktime_t __kf_p1, const enum hrtimer_mode __kf_p2) {
    (hrtimer_start)(__kf_p0, __kf_p1, __kf_p2);
}

void * __kabi_wrap_rmnet_core_lowmem_page_address(const struct page * __kf_p0) {
    return (lowmem_page_address)(__kf_p0);
}

ktime_t __kabi_wrap_rmnet_core_ns_to_ktime(u64 __kf_p0) {
    return (ns_to_ktime)(__kf_p0);
}

int __kabi_wrap_rmnet_core_page_ref_count(const struct page * __kf_p0) {
    return (page_ref_count)(__kf_p0);
}

void __kabi_wrap_rmnet_core_page_ref_inc(struct page * __kf_p0) {
    (page_ref_inc)(__kf_p0);
}

bool __kabi_wrap_rmnet_core_rmnet_map_get_csum_valid(struct sk_buff * __kf_p0) {
    return (rmnet_map_get_csum_valid)(__kf_p0);
}

u8 __kabi_wrap_rmnet_core_rmnet_map_get_next_hdr_type(struct sk_buff * __kf_p0) {
    return (rmnet_map_get_next_hdr_type)(__kf_p0);
}

bool __kabi_wrap_rmnet_core_schedule_work(struct work_struct * __kf_p0) {
    return (schedule_work)(__kf_p0);
}

void * __kabi_wrap_rmnet_core_skb_put_data(struct sk_buff * __kf_p0, const void * __kf_p1, unsigned int __kf_p2) {
    return (skb_put_data)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_rmnet_core_skb_tailroom(const struct sk_buff * __kf_p0) {
    return (skb_tailroom)(__kf_p0);
}

unsigned char * __kabi_wrap_rmnet_core_skb_transport_header(const struct sk_buff * __kf_p0) {
    return (skb_transport_header)(__kf_p0);
}

void __kabi_wrap_rmnet_core_spin_unlock_bh(spinlock_t * __kf_p0) {
    (spin_unlock_bh)(__kf_p0);
}

struct timespec64 __kabi_wrap_rmnet_core_timespec64_sub(struct timespec64 __kf_p0, struct timespec64 __kf_p1) {
    return (timespec64_sub)(__kf_p0, __kf_p1);
}

/* TU rmnet_map_data | 17 static-inline wrappers | 0 asm helpers | tracepoints=false */
