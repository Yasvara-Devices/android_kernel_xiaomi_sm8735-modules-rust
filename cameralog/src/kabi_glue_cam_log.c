/* Auto-generated per-TU Layer-2 Kernel ABI C glue: cameralog::cam_log */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/init.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/uapi/linux/ioctl.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/fs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/device.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/input.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/delay.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/fb.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/poll.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/kfifo.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_log/cam_log.h"

int __kabi_wrap_cameralog___kfifo_alloc(struct __kfifo * __kf_p0, unsigned int __kf_p1, size_t __kf_p2, gfp_t __kf_p3) {
    return (__kfifo_alloc)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

int __kabi_wrap_cameralog___kfifo_int_must_check_helper(int __kf_p0) {
    return (__kfifo_int_must_check_helper)(__kf_p0);
}

unsigned int __kabi_wrap_cameralog___kfifo_uint_must_check_helper(unsigned int __kf_p0) {
    return (__kfifo_uint_must_check_helper)(__kf_p0);
}

void __kabi_wrap_cameralog___mutex_init(struct mutex * __kf_p0, const char * __kf_p1, struct lock_class_key * __kf_p2) {
    (__mutex_init)(__kf_p0, __kf_p1, __kf_p2);
}

unsigned long __kabi_wrap_cameralog_copy_from_user(void * __kf_p0, const void * __kf_p1, unsigned long __kf_p2) {
    return (copy_from_user)(__kf_p0, __kf_p1, __kf_p2);
}

unsigned long __kabi_wrap_cameralog_copy_to_user(void * __kf_p0, const void * __kf_p1, unsigned long __kf_p2) {
    return (copy_to_user)(__kf_p0, __kf_p1, __kf_p2);
}

uid_t __kabi_wrap_cameralog_from_kuid(struct user_namespace * __kf_p0, kuid_t __kf_p1) {
    return (from_kuid)(__kf_p0, __kf_p1);
}

struct task_struct * __kabi_wrap_cameralog_get_current(void) {
    return (get_current)();
}

void __kabi_wrap_cameralog_poll_wait(struct file * __kf_p0, wait_queue_head_t * __kf_p1, poll_table * __kf_p2) {
    (poll_wait)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_cameralog_register_chrdev(unsigned int __kf_p0, const char * __kf_p1, const struct file_operations * __kf_p2) {
    return (register_chrdev)(__kf_p0, __kf_p1, __kf_p2);
}

pid_t __kabi_wrap_cameralog_task_pid_nr(struct task_struct * __kf_p0) {
    return (task_pid_nr)(__kf_p0);
}

void __kabi_wrap_cameralog_unregister_chrdev(unsigned int __kf_p0, const char * __kf_p1) {
    (unregister_chrdev)(__kf_p0, __kf_p1);
}

/* TU cam_log | 12 static-inline wrappers | 0 asm helpers | tracepoints=false */
