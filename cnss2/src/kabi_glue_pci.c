/* Auto-generated per-TU Layer-2 Kernel ABI C glue: cnss2::pci */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/completion.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/io.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/irq.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/memblock.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/msi.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of_gpio.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/vmalloc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/suspend.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/out/target/product/onyx/obj/KERNEL_OBJ/include/generated/uapi/linux/version.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/nmi.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/platform/cnss2/main.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/platform/cnss2/bus.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/platform/cnss2/debug.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/platform/cnss2/pci.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/platform/cnss2/pci_platform.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/platform/cnss2/reg.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/platform/cnss2/genl.h"

__u32 __kabi_wrap_cnss2___be32_to_cpup(const __be32 * __kf_p0) {
    return (__be32_to_cpup)(__kf_p0);
}

void __kabi_wrap_cnss2___might_resched(const char * __kf_p0, int __kf_p1, unsigned int __kf_p2) {
    (__might_resched)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_cnss2__cond_resched(void) {
    return (_cond_resched)();
}

void __kabi_wrap_cnss2_atomic_inc(atomic_t * __kf_p0) {
    (atomic_inc)(__kf_p0);
}

void __kabi_wrap_cnss2_atomic_set(atomic_t * __kf_p0, int __kf_p1) {
    (atomic_set)(__kf_p0, __kf_p1);
}

int __kabi_wrap_cnss2_cnss_pci_get_auto_suspended(void * __kf_p0) {
    return (cnss_pci_get_auto_suspended)(__kf_p0);
}

int __kabi_wrap_cnss2_cnss_pci_get_drv_connected(void * __kf_p0) {
    return (cnss_pci_get_drv_connected)(__kf_p0);
}

bool __kabi_wrap_cnss2_cnss_pci_get_drv_supported(struct cnss_pci_data * __kf_p0) {
    return (cnss_pci_get_drv_supported)(__kf_p0);
}

void __kabi_wrap_cnss2_cnss_pci_set_auto_suspended(void * __kf_p0, int __kf_p1) {
    (cnss_pci_set_auto_suspended)(__kf_p0, __kf_p1);
}

void __kabi_wrap_cnss2_cnss_pci_set_monitor_wake_intr(void * __kf_p0, bool __kf_p1) {
    (cnss_pci_set_monitor_wake_intr)(__kf_p0, __kf_p1);
}

void __kabi_wrap_cnss2_cnss_set_pci_priv(struct pci_dev * __kf_p0, void * __kf_p1) {
    (cnss_set_pci_priv)(__kf_p0, __kf_p1);
}

int __kabi_wrap_cnss2_cnss_timer_delete_sync(struct timer_list * __kf_p0) {
    return (cnss_timer_delete_sync)(__kf_p0);
}

const struct cpumask * __kabi_wrap_cnss2_get_cpu_mask(unsigned int __kf_p0) {
    return (get_cpu_mask)(__kf_p0);
}

struct msi_desc * __kabi_wrap_cnss2_irq_get_msi_desc(unsigned int __kf_p0) {
    return (irq_get_msi_desc)(__kf_p0);
}

int __kabi_wrap_cnss2_irq_set_affinity_hint(unsigned int __kf_p0, const struct cpumask * __kf_p1) {
    return (irq_set_affinity_hint)(__kf_p0, __kf_p1);
}

int __kabi_wrap_cnss2_of_reserved_mem_device_init(struct device * __kf_p0) {
    return (of_reserved_mem_device_init)(__kf_p0);
}

int __kabi_wrap_cnss2_pci_is_enabled(struct pci_dev * __kf_p0) {
    return (pci_is_enabled)(__kf_p0);
}

struct pci_dev * __kabi_wrap_cnss2_pcie_find_root_port(struct pci_dev * __kf_p0) {
    return (pcie_find_root_port)(__kf_p0);
}

int __kabi_wrap_cnss2_pm_request_autosuspend(struct device * __kf_p0) {
    return (pm_request_autosuspend)(__kf_p0);
}

int __kabi_wrap_cnss2_pm_request_resume(struct device * __kf_p0) {
    return (pm_request_resume)(__kf_p0);
}

int __kabi_wrap_cnss2_pm_runtime_get(struct device * __kf_p0) {
    return (pm_runtime_get)(__kf_p0);
}

void __kabi_wrap_cnss2_pm_runtime_get_noresume(struct device * __kf_p0) {
    (pm_runtime_get_noresume)(__kf_p0);
}

int __kabi_wrap_cnss2_pm_runtime_get_sync(struct device * __kf_p0) {
    return (pm_runtime_get_sync)(__kf_p0);
}

void __kabi_wrap_cnss2_pm_runtime_mark_last_busy(struct device * __kf_p0) {
    (pm_runtime_mark_last_busy)(__kf_p0);
}

int __kabi_wrap_cnss2_pm_runtime_put_autosuspend(struct device * __kf_p0) {
    return (pm_runtime_put_autosuspend)(__kf_p0);
}

void __kabi_wrap_cnss2_pm_runtime_put_noidle(struct device * __kf_p0) {
    (pm_runtime_put_noidle)(__kf_p0);
}

int __kabi_wrap_cnss2_pm_runtime_resume(struct device * __kf_p0) {
    return (pm_runtime_resume)(__kf_p0);
}

void __kabi_wrap_cnss2_spin_lock_bh(spinlock_t * __kf_p0) {
    (spin_lock_bh)(__kf_p0);
}

void __kabi_wrap_cnss2_spin_unlock_bh(spinlock_t * __kf_p0) {
    (spin_unlock_bh)(__kf_p0);
}

bool __kabi_wrap_cnss2_test_and_set_bit(long __kf_p0, volatile unsigned long * __kf_p1) {
    return (test_and_set_bit)(__kf_p0, __kf_p1);
}

void __kabi_wrap_cnss2_usleep_range(unsigned long __kf_p0, unsigned long __kf_p1) {
    (usleep_range)(__kf_p0, __kf_p1);
}

void __kabi_wrap_cnss2_writel_relaxed(u32 __kf_p0, volatile void * __kf_p1) {
    (writel_relaxed)(__kf_p0, __kf_p1);
}

void __kabi_wrap_cnss2_t3_init_completion(struct completion * __kf_p0) {
    (init_completion)(__kf_p0);
}

void __kabi_asm_cnss2_pci_11(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"cnss2/pci.c\"; .popsection; .long 14472b - .; .short 1452; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_cnss2_pci_12(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"cnss2/pci.c\"; .popsection; .long 14472b - .; .short 2662; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_cnss2_pci_13(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"cnss2/pci.c\"; .popsection; .long 14472b - .; .short 4246; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_cnss2_pci_14(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"cnss2/pci.c\"; .popsection; .long 14472b - .; .short 4264; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_cnss2_pci_15(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"cnss2/pci.c\"; .popsection; .long 14472b - .; .short 4338; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_cnss2_pci_16(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"cnss2/pci.c\"; .popsection; .long 14472b - .; .short 4621; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_cnss2_pci_17(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"cnss2/pci.c\"; .popsection; .long 14472b - .; .short 4792; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_cnss2_pci_18(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"cnss2/pci.c\"; .popsection; .long 14472b - .; .short 4808; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_cnss2_pci_19(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"cnss2/pci.c\"; .popsection; .long 14472b - .; .short 5945; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

/* TU pci | 33 static-inline wrappers | 9 asm helpers | tracepoints=false */
