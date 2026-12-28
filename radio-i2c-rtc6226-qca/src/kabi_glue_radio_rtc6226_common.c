/* Auto-generated per-TU Layer-2 Kernel ABI C glue: radio_i2c_rtc6226_qca::radio_rtc6226_common */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/delay.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/i2c.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/bt-kernel/rtc6226/radio-rtc6226.h"

unsigned int __kabi_wrap_radio_i2c_rtc6226_qca___kfifo_uint_must_check_helper(unsigned int __kf_p0) {
    return (__kfifo_uint_must_check_helper)(__kf_p0);
}

unsigned long __kabi_wrap_radio_i2c_rtc6226_qca_copy_to_user(void * __kf_p0, const void * __kf_p1, unsigned long __kf_p2) {
    return (copy_to_user)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_radio_i2c_rtc6226_qca_poll_wait(struct file * __kf_p0, wait_queue_head_t * __kf_p1, poll_table * __kf_p2) {
    (poll_wait)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_radio_i2c_rtc6226_qca_spin_unlock_irqrestore(spinlock_t * __kf_p0, unsigned long __kf_p1) {
    (spin_unlock_irqrestore)(__kf_p0, __kf_p1);
}

void * __kabi_wrap_radio_i2c_rtc6226_qca_video_get_drvdata(struct video_device * __kf_p0) {
    return (video_get_drvdata)(__kf_p0);
}

/* TU radio_rtc6226_common | 5 static-inline wrappers | 0 asm helpers | tracepoints=false */
