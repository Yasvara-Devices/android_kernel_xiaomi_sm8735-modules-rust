/* Auto-generated per-TU Layer-2 Kernel ABI C glue: cnss2::pci_qcom */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/platform/cnss2/pci_platform.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/platform/cnss2/debug.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of_address.h"

bool __kabi_wrap_cnss2_cnss_pci_get_monitor_wake_intr(void * __kf_p0) {
    return (cnss_pci_get_monitor_wake_intr)(__kf_p0);
}

void __kabi_wrap_cnss2_cnss_pci_set_drv_connected(void * __kf_p0, int __kf_p1) {
    (cnss_pci_set_drv_connected)(__kf_p0, __kf_p1);
}

void __kabi_asm_cnss2_pci_qcom_24(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"cnss2/pci_qcom.c\"; .popsection; .long 14472b - .; .short 580; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

/* TU pci_qcom | 2 static-inline wrappers | 1 asm helpers | tracepoints=false */
