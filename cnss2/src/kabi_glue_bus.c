/* Auto-generated per-TU Layer-2 Kernel ABI C glue: cnss2::bus */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/platform/cnss2/bus.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/platform/cnss2/debug.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/platform/cnss2/pci.h"

struct cnss_pci_data * __kabi_wrap_cnss2_cnss_get_pci_priv(struct pci_dev * __kf_p0) {
    return (cnss_get_pci_priv)(__kf_p0);
}

struct cnss_plat_data * __kabi_wrap_cnss2_cnss_pci_priv_to_plat_priv(void * __kf_p0) {
    return (cnss_pci_priv_to_plat_priv)(__kf_p0);
}

struct pci_dev * __kabi_wrap_cnss2_to_pci_dev(const struct device * __kf_p0) {
    return (to_pci_dev)(__kf_p0);
}

/* TU bus | 3 static-inline wrappers | 0 asm helpers | tracepoints=false */
