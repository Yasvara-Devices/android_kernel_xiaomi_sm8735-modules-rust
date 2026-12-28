/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c0::wlan_hdd_ftm */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/cds/inc/cds_sched.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/cds/inc/cds_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/mac/inc/sir_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/sme/inc/sme_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/mac/inc/mac_init_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/mac/src/sys/common/inc/wlan_qct_sys.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_misc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/cds/src/i_cds_packet.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_main.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_lpass.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/mac/inc/qwlan_version.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/wma/inc/wma_types.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/inc/hif.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/ftm/inc/wlan_ioctl_ftm.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/ftm/inc/wlan_cfg80211_ftm.h"

void * __kabi_wrap_qca_cld3_wcn7750_c0___uaccess_mask_ptr(const void * __kf_p0) {
    return (__uaccess_mask_ptr)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c0_access_ok(const void * __kf_p0, unsigned long __kf_p1) {
    return (access_ok)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_might_fault(void) {
    (might_fault)();
}

bool __kabi_wrap_qca_cld3_wcn7750_c0_uaccess_ttbr0_disable(void) {
    return (uaccess_ttbr0_disable)();
}

bool __kabi_wrap_qca_cld3_wcn7750_c0_uaccess_ttbr0_enable(void) {
    return (uaccess_ttbr0_enable)();
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_self_recovery(struct wlan_objmgr_psoc * __kf_p0, bool * __kf_p1) {
    return (ucfg_mlme_get_self_recovery)(__kf_p0, __kf_p1);
}

int __kabi_asm_goto_qca_cld3_wcn7750_c0_wlan_hdd_ftm_1(unsigned long long *__kf_out0, void * __kf_in0) {
    unsigned long long __kf_v0;
    __asm__ volatile goto("1:\tldtr\t%w0, [%1]\n\t.irp\tnum,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30\n\t.equ\t.L__gpr_num_x\\num, \\num\n\t.equ\t.L__gpr_num_w\\num, \\num\n\t.endr\n\t.equ\t.L__gpr_num_xzr, 31\n\t.equ\t.L__gpr_num_wzr, 31\n.pushsection\t__ex_table, \"a\"\n.align\t\t2\n.long\t\t((1b) - .)\n.long\t\t((%l2) - .)\n.short\t\t(2)\n.short\t\t((((.L__gpr_num_wzr) << 0) | ((.L__gpr_num_wzr) << 5)))\n.popsection\n" : "=r"(__kf_v0) : "r"(__kf_in0) :  : __kf_lbl0);
    *__kf_out0 = __kf_v0;
    return 0;
__kf_lbl0:
    *__kf_out0 = __kf_v0;
    return 1;
}

/* TU wlan_hdd_ftm | 6 static-inline wrappers | 1 asm helpers | tracepoints=false */
