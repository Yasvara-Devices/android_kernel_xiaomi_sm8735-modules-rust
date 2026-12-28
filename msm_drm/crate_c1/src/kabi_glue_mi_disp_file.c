/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_drm_c1::mi_disp_file */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/poll.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/cdev.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/crypto.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/sched/clock.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/delay.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/debugfs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/freezer.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/rtc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/kthread.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/mi_disp/mi_disp_print.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/mi_disp/mi_dsi_display.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/mi_disp/mi_disp_file.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/mi_disp/mi_disp_lhbm.h"

bool __kabi_wrap_msm_drm_c1_atomic_add_unless(atomic_t * __kf_p0, int __kf_p1, int __kf_p2) {
    return (atomic_add_unless)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_msm_drm_c1_atomic_inc(atomic_t * __kf_p0) {
    (atomic_inc)(__kf_p0);
}

void __kabi_wrap_msm_drm_c1_clear_bit(long __kf_p0, volatile unsigned long * __kf_p1) {
    (clear_bit)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_msm_drm_c1_dsi_panel_initialized(struct dsi_panel * __kf_p0) {
    return (dsi_panel_initialized)(__kf_p0);
}

int __kabi_wrap_msm_drm_c1_is_support_disp_count_info_type(__u32 __kf_p0) {
    return (is_support_disp_count_info_type)(__kf_p0);
}

int __kabi_wrap_msm_drm_c1_is_support_doze_brightness(__u32 __kf_p0) {
    return (is_support_doze_brightness)(__kf_p0);
}

void __kabi_wrap_msm_drm_c1_poll_wait(struct file * __kf_p0, wait_queue_head_t * __kf_p1, poll_table * __kf_p2) {
    (poll_wait)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_msm_drm_c1_set_bit(long __kf_p0, volatile unsigned long * __kf_p1) {
    (set_bit)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_drm_c1_spin_lock_irq(spinlock_t * __kf_p0) {
    (spin_lock_irq)(__kf_p0);
}

void __kabi_wrap_msm_drm_c1_spin_unlock_irq(spinlock_t * __kf_p0) {
    (spin_unlock_irq)(__kf_p0);
}

/* TU mi_disp_file | 10 static-inline wrappers | 0 asm helpers | tracepoints=false */
