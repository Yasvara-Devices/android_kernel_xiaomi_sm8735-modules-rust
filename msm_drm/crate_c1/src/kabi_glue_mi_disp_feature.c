/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_drm_c1::mi_disp_feature */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/cdev.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/crypto.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/sched/clock.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/delay.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/debugfs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/freezer.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/kthread.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/uapi/linux/sched/types.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/include/uapi/display/drm/mi_disp.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/mi_disp/mi_disp_print.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/mi_disp/mi_disp_core.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/mi_disp/mi_disp_feature.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/mi_disp/mi_disp_file.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/mi_disp/mi_disp_sysfs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/mi_disp/mi_disp_lhbm.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/mi_disp/mi_disp_procfs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/mi_disp/mi_disp_log.h"

bool __kabi_wrap_msm_drm_c1_const_test_bit(unsigned long __kf_p0, const volatile unsigned long * __kf_p1) {
    return (const_test_bit)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_msm_drm_c1_generic_test_bit(unsigned long __kf_p0, const volatile unsigned long * __kf_p1) {
    return (generic_test_bit)(__kf_p0, __kf_p1);
}

const char * __kabi_wrap_msm_drm_c1_get_disp_intf_type_name(int __kf_p0) {
    return (get_disp_intf_type_name)(__kf_p0);
}

const char * __kabi_wrap_msm_drm_c1_get_disp_sysfs_node_name(int __kf_p0) {
    return (get_disp_sysfs_node_name)(__kf_p0);
}

int __kabi_wrap_msm_drm_c1_is_support_disp_event_type(__u32 __kf_p0) {
    return (is_support_disp_event_type)(__kf_p0);
}

int __kabi_wrap_msm_drm_c1_is_support_disp_id(__u32 __kf_p0) {
    return (is_support_disp_id)(__kf_p0);
}

bool __kabi_wrap_msm_drm_c1_is_support_disp_intf_type(int __kf_p0) {
    return (is_support_disp_intf_type)(__kf_p0);
}

bool __kabi_wrap_msm_drm_c1_is_support_disp_sysfs_node(int __kf_p0) {
    return (is_support_disp_sysfs_node)(__kf_p0);
}

int __kabi_wrap_msm_drm_c1_mi_disp_debugfs_deinit(void * __kf_p0, int __kf_p1) {
    return (mi_disp_debugfs_deinit)(__kf_p0, __kf_p1);
}

int __kabi_wrap_msm_drm_c1_mi_disp_debugfs_init(void * __kf_p0, int __kf_p1) {
    return (mi_disp_debugfs_init)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_drm_c1_mi_disp_log_deinit(void) {
    (mi_disp_log_deinit)();
}

int __kabi_wrap_msm_drm_c1_mi_disp_log_init(void) {
    return (mi_disp_log_init)();
}

/* TU mi_disp_feature | 12 static-inline wrappers | 0 asm helpers | tracepoints=false */
