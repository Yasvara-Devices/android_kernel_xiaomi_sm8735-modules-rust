/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c5::hif_runtime_pm */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/slab.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/interrupt.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/if_arp.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/src/hif_io32.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/inc/target_type.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/src/ce/ce_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/src/ce/ce_internal.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/src/ce/ce_bmi.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/src/hif_hw_version.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/src/mp_dev.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/src/ce/ce_tasklet.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/fw-api/fw/targaddrs.h"

void __kabi_wrap_qca_cld3_wcn7750_c5_INIT_LIST_HEAD(struct list_head * __kf_p0) {
    (INIT_LIST_HEAD)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5___hif_rtpm_enabled(struct device * __kf_p0) {
    return (__hif_rtpm_enabled)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c5___hif_rtpm_get(struct device * __kf_p0) {
    return (__hif_rtpm_get)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5___hif_rtpm_get_noresume(struct device * __kf_p0) {
    (__hif_rtpm_get_noresume)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c5___hif_rtpm_get_sync(struct device * __kf_p0) {
    return (__hif_rtpm_get_sync)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5___hif_rtpm_mark_last_busy(struct device * __kf_p0) {
    (__hif_rtpm_mark_last_busy)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c5___hif_rtpm_put_auto(struct device * __kf_p0) {
    return (__hif_rtpm_put_auto)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5___hif_rtpm_put_noidle(struct device * __kf_p0) {
    (__hif_rtpm_put_noidle)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c5___hif_rtpm_put_sync_suspend(struct device * __kf_p0) {
    return (__hif_rtpm_put_sync_suspend)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c5___hif_rtpm_request_resume(struct device * __kf_p0) {
    return (__hif_rtpm_request_resume)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c5___hif_rtpm_resume(struct device * __kf_p0) {
    return (__hif_rtpm_resume)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5___hif_rtpm_set_autosuspend_delay(struct device * __kf_p0, int __kf_p1) {
    (__hif_rtpm_set_autosuspend_delay)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5___qdf_test_and_clear_bit(unsigned int __kf_p0, unsigned long * __kf_p1) {
    return (__qdf_test_and_clear_bit)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_list_add_tail(struct list_head * __kf_p0, struct list_head * __kf_p1) {
    (list_add_tail)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_list_del(struct list_head * __kf_p0) {
    (list_del)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c5_list_empty(const struct list_head * __kf_p0) {
    return (list_empty)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_pm_runtime_get_noresume(struct device * __kf_p0) {
    (pm_runtime_get_noresume)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_pm_runtime_mark_last_busy(struct device * __kf_p0) {
    (pm_runtime_mark_last_busy)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_pm_runtime_put_noidle(struct device * __kf_p0) {
    (pm_runtime_put_noidle)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c5_pm_runtime_set_active(struct device * __kf_p0) {
    return (pm_runtime_set_active)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_pm_runtime_use_autosuspend(struct device * __kf_p0) {
    (pm_runtime_use_autosuspend)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_pm_suspend_ignore_children(struct device * __kf_p0, bool __kf_p1) {
    (pm_suspend_ignore_children)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_qdf_spin_lock_irqsave(qdf_spinlock_t * __kf_p0, const char * __kf_p1) {
    (qdf_spin_lock_irqsave)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_qdf_spin_unlock_irqrestore(qdf_spinlock_t * __kf_p0) {
    (qdf_spin_unlock_irqrestore)(__kf_p0);
}

void __kabi_asm_qca_cld3_wcn7750_c5_hif_runtime_pm_5(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"cmn/hif/src/hif_runtime_pm.c\"; .popsection; .long 14472b - .; .short 874; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_qca_cld3_wcn7750_c5_hif_runtime_pm_6(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"cmn/hif/src/hif_runtime_pm.c\"; .popsection; .long 14472b - .; .short 938; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_qca_cld3_wcn7750_c5_hif_runtime_pm_7(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"cmn/hif/src/hif_runtime_pm.c\"; .popsection; .long 14472b - .; .short 959; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

/* TU hif_runtime_pm | 24 static-inline wrappers | 3 asm helpers | tracepoints=false */
