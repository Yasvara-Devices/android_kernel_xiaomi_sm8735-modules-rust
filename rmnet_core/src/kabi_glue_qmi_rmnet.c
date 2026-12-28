/* Auto-generated per-TU Layer-2 Kernel ABI C glue: rmnet_core::qmi_rmnet */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/soc/qcom/qmi.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/qmi_rmnet_i.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/qmi_rmnet.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_qmi.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_hook.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/dfc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/net/pkt_sched.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/net/tcp.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/suspend.h"

void __kabi_wrap_rmnet_core_clear_bit(long __kf_p0, volatile unsigned long * __kf_p1) {
    (clear_bit)(__kf_p0, __kf_p1);
}

void __kabi_wrap_rmnet_core_list_add(struct list_head * __kf_p0, struct list_head * __kf_p1) {
    (list_add)(__kf_p0, __kf_p1);
}

void __kabi_wrap_rmnet_core_list_add_rcu(struct list_head * __kf_p0, struct list_head * __kf_p1) {
    (list_add_rcu)(__kf_p0, __kf_p1);
}

unsigned long __kabi_wrap_rmnet_core_msecs_to_jiffies(const unsigned int __kf_p0) {
    return (msecs_to_jiffies)(__kf_p0);
}

struct netdev_queue * __kabi_wrap_rmnet_core_netdev_get_tx_queue(const struct net_device * __kf_p0, unsigned int __kf_p1) {
    return (netdev_get_tx_queue)(__kf_p0, __kf_p1);
}

void __kabi_wrap_rmnet_core_netif_tx_stop_queue(struct netdev_queue * __kf_p0) {
    (netif_tx_stop_queue)(__kf_p0);
}

void __kabi_wrap_rmnet_core_netif_tx_wake_all_queues(struct net_device * __kf_p0) {
    (netif_tx_wake_all_queues)(__kf_p0);
}

bool __kabi_wrap_rmnet_core_queue_delayed_work(struct workqueue_struct * __kf_p0, struct delayed_work * __kf_p1, unsigned long __kf_p2) {
    return (queue_delayed_work)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_rmnet_core_set_bit(long __kf_p0, volatile unsigned long * __kf_p1) {
    (set_bit)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_rmnet_core_skb_is_tcp_pure_ack(const struct sk_buff * __kf_p0) {
    return (skb_is_tcp_pure_ack)(__kf_p0);
}

bool __kabi_wrap_rmnet_core_test_and_set_bit(long __kf_p0, volatile unsigned long * __kf_p1) {
    return (test_and_set_bit)(__kf_p0, __kf_p1);
}

struct delayed_work * __kabi_wrap_rmnet_core_to_delayed_work(struct work_struct * __kf_p0) {
    return (to_delayed_work)(__kf_p0);
}

void __kabi_wrap_rmnet_core_t10_trace_dfc_flow_info(const char * __kf_p0, u8 __kf_p1, u32 __kf_p2, int __kf_p3, u32 __kf_p4, int __kf_p5) {
    (trace_dfc_flow_info)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5);
}

void __kabi_wrap_rmnet_core_t10_trace_dfc_pm_event(int __kf_p0) {
    (trace_dfc_pm_event)(__kf_p0);
}

void __kabi_wrap_rmnet_core_t10_trace_dfc_qmi_tc(const char * __kf_p0, u32 __kf_p1, int __kf_p2) {
    (trace_dfc_qmi_tc)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_rmnet_core_t10_trace_dfc_watchdog(u8 __kf_p0, u8 __kf_p1, u8 __kf_p2) {
    (trace_dfc_watchdog)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_asm_rmnet_core_qmi_rmnet_7(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"qmi_rmnet.c\"; .popsection; .long 14472b - .; .short 158; .short (1 << 0)|((1 << 3) | ((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_rmnet_core_qmi_rmnet_8(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"qmi_rmnet.c\"; .popsection; .long 14472b - .; .short 449; .short (1 << 0)|((1 << 3) | ((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_rmnet_core_qmi_rmnet_9(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"qmi_rmnet.c\"; .popsection; .long 14472b - .; .short 525; .short (1 << 0)|((1 << 3) | ((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_rmnet_core_qmi_rmnet_10(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"qmi_rmnet.c\"; .popsection; .long 14472b - .; .short 619; .short (1 << 0)|((1 << 3) | ((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_rmnet_core_qmi_rmnet_11(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"qmi_rmnet.c\"; .popsection; .long 14472b - .; .short 670; .short (1 << 0)|((1 << 3) | ((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_rmnet_core_qmi_rmnet_12(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"qmi_rmnet.c\"; .popsection; .long 14472b - .; .short 704; .short (1 << 0)|((1 << 3) | ((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_rmnet_core_qmi_rmnet_13(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"qmi_rmnet.c\"; .popsection; .long 14472b - .; .short 827; .short (1 << 0)|((1 << 3) | ((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

/* TU qmi_rmnet | 16 static-inline wrappers | 7 asm helpers | tracepoints=false */
