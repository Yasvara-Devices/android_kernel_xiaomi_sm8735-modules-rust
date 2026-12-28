/* Auto-generated per-TU Layer-2 Kernel ABI C glue: rmnet_wlan::rmnet_wlan_fragment */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/types.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/skbuff.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/net/ip.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet-ext/wlan/rmnet_wlan.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet-ext/wlan/rmnet_wlan_stats.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet-ext/wlan/rmnet_wlan_fragment.h"

void __kabi_wrap_rmnet_wlan_INIT_LIST_HEAD(struct list_head * __kf_p0) {
    (INIT_LIST_HEAD)(__kf_p0);
}

bool __kabi_wrap_rmnet_wlan_IS_ERR_OR_NULL(const void * __kf_p0) {
    return (IS_ERR_OR_NULL)(__kf_p0);
}

__u32 __kabi_wrap_rmnet_wlan___fswab32(__u32 __kf_p0) {
    return (__fswab32)(__kf_p0);
}

void __kabi_wrap_rmnet_wlan___init_work(struct work_struct * __kf_p0, int __kf_p1) {
    (__init_work)(__kf_p0, __kf_p1);
}

int __kabi_wrap_rmnet_wlan_ipv6_addr_cmp(const struct in6_addr * __kf_p0, const struct in6_addr * __kf_p1) {
    return (ipv6_addr_cmp)(__kf_p0, __kf_p1);
}

void __kabi_wrap_rmnet_wlan_list_add_tail(struct list_head * __kf_p0, struct list_head * __kf_p1) {
    (list_add_tail)(__kf_p0, __kf_p1);
}

void __kabi_wrap_rmnet_wlan_list_del(struct list_head * __kf_p0) {
    (list_del)(__kf_p0);
}

int __kabi_wrap_rmnet_wlan_list_is_head(const struct list_head * __kf_p0, const struct list_head * __kf_p1) {
    return (list_is_head)(__kf_p0, __kf_p1);
}

unsigned long __kabi_wrap_rmnet_wlan_msecs_to_jiffies(const unsigned int __kf_p0) {
    return (msecs_to_jiffies)(__kf_p0);
}

bool __kabi_wrap_rmnet_wlan_schedule_delayed_work(struct delayed_work * __kf_p0, unsigned long __kf_p1) {
    return (schedule_delayed_work)(__kf_p0, __kf_p1);
}

unsigned char * __kabi_wrap_rmnet_wlan_skb_end_pointer(const struct sk_buff * __kf_p0) {
    return (skb_end_pointer)(__kf_p0);
}

int __kabi_wrap_rmnet_wlan_skb_network_offset(const struct sk_buff * __kf_p0) {
    return (skb_network_offset)(__kf_p0);
}

struct delayed_work * __kabi_wrap_rmnet_wlan_to_delayed_work(struct work_struct * __kf_p0) {
    return (to_delayed_work)(__kf_p0);
}

/* TU rmnet_wlan_fragment | 13 static-inline wrappers | 0 asm helpers | tracepoints=false */
